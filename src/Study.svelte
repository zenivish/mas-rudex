<script lang="ts">
  import {tick} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';
  import type {Task} from './lib/api/tasks';
  import type {Profile} from './lib/capture';
  import {templateText} from './lib/template';

  let {setup,addSteps}:{setup:()=>void;addSteps:(labels:string[])=>number}=$props();
  type Turn={question:string;answer:string;checklist:boolean;created_at:number};
  const presets=[
    ['Pahami tugas','Jelaskan apa yang diminta dosen, hasil yang harus dikumpulkan, dan hal yang perlu kutanyakan.'],
    ['Kerangka laporan','Susun kerangka laporan sesuai template. Beri petunjuk singkat untuk tiap bagian.'],
    ['Jelaskan materi','Ajari aku konsep dasarnya dengan satu contoh sederhana dan satu latihan.'],
    ['Buat checklist','Buat daftar langkah pengerjaan dari awal sampai siap dikumpulkan.']
  ];
  let dialog:HTMLDialogElement;
  let input=$state<HTMLTextAreaElement>()!;
  let picker=$state<HTMLInputElement>()!;
  let id='';
  let title=$state('');
  let profile=$state<Profile|null>(null);
  let turns=$state.raw<Turn[]>([]);
  let context=$state('');
  let template=$state('');
  let filename=$state('');
  let question=$state('');
  let checklist=$state(false);
  let follow=$state(false);
  let expanded=$state(false);
  let busy=$state('');
  let error=$state('');
  let notice=$state('');
  let last=$derived(turns[turns.length-1]);
  const excerpt=(text:string,limit:number)=>Array.from(text).slice(0,limit).join('');
  let previous=$derived(follow&&last?excerpt(last.question,300)+'\n'+excerpt(last.answer,1199):'');
  let size=$derived(context.trim().length+template.trim().length+question.trim().length+previous.length);
  const send=(request:object)=>invoke<Turn[]>('study_task',{id,request});
  const date=(seconds:number)=>new Date(seconds*1000).toLocaleString('id-ID',{day:'numeric',month:'short',hour:'2-digit',minute:'2-digit'});

  async function run(label:string,work:()=>Promise<void>){
    if(busy)return;
    busy=label;
    error=notice='';
    try {await work()}
    catch(e){error=typeof e==='string'?e:'Proses gagal. Periksa file atau buka ulang asisten.'}
    finally {busy=''}
    await tick();
    if(error)dialog.querySelector<HTMLElement>('[role=alert]')?.focus();
  }

  export function open(task:Task,course:string){
    if(!task.id)return;
    id=task.id;
    title=task.title;
    context=[task.title,course,task.requirements].filter(Boolean).join('\n');
    expanded=context.length>2000;
    template=filename=question='';
    turns=[];profile=null;
    checklist=follow=false;
    dialog.showModal();
    dialog.scrollTop=0;
    void run('Membuka riwayat…',async()=>{
      turns=await send({action:'history'});
      profile=await invoke<Profile|null>('ai_setup',{request:{action:'status'}});
      await tick();
      if(turns.length)showLast();
    });
  }

  function close(){
    if(busy)return;
    if((question.trim()||template.trim())&&!window.confirm('Tutup dan buang pertanyaan serta template yang belum dikirim?'))return;
    dialog.close();
    turns=[];template=question=context='';
  }

  function showLast(){
    dialog.querySelector('article:last-of-type')?.scrollIntoView({block:'start'});
  }

  function presetQuestion(i:number){
    if(question.trim()&&!presets.some(p=>p[1]===question)&&!window.confirm('Ganti pertanyaan yang sedang kamu tulis?'))return;
    question=presets[i][1];
    checklist=i===3;
    input.focus();
  }

  function read(file:File){
    void run('Membaca template di perangkat…',async()=>{
      const text=await templateText(file);
      template=text;
      filename=file.name;
      expanded=true;
      await tick();
      dialog.querySelector<HTMLTextAreaElement>('#template-text')?.focus();
    });
  }

  function ask(){
    if(!question.trim()||!profile||busy||context.length>2000||template.length>4000)return;
    void run('Menunggu jawaban AI, maksimal 3 menit…',async()=>{
      const result=await send({action:'ask',profile:$state.snapshot(profile),context,template,question,previous,checklist});
      turns=[...turns,...result];
      question=template=filename='';
      follow=checklist=expanded=false;
      await tick();
      showLast();
    });
  }

  function clear(){
    if(!window.confirm('Hapus riwayat asisten untuk tugas ini dari perangkat? Salinan di cadangan lama tetap ada.'))return;
    void run('Menghapus riwayat…',async()=>{
      turns=await send({action:'clear'});
      follow=false;
      notice='Riwayat tugas ini dihapus.';
    });
  }

  function apply(text:string){
    const labels=text.split('\n').map(s=>s.replace(/^\s*(?:[-*•]|\d+[.)])?\s*(?:\[[ xX]?\])?\s*/,'').trim()).filter(Boolean);
    error=notice='';
    if(!labels.length||labels.length>12||labels.some(s=>s.length>200)){
      error='Periksa usulan. Gunakan 1–12 langkah, maksimal 200 karakter per baris.';
      return;
    }
    const n=addSteps(labels);
    notice=n?n+' langkah masuk ke formulir. Simpan tugas atau draf untuk menyimpan perubahan.':'Semua langkah sudah ada di formulir.';
  }
</script>

<dialog bind:this={dialog} aria-labelledby="study-heading" oncancel={e=>{e.preventDefault();close()}}>
  <div class="bar">
    <div><h2 id="study-heading">Asisten belajar</h2><p>{title}</p></div>
    <button class="quiet" disabled={!!busy} onclick={close}>Kembali</button>
  </div>
  <div class="body">
    {#if turns.length}
      <div class="history">
        <strong>Riwayat tugas ini</strong>
        <button class="quiet" disabled={!!busy} onclick={clear}>Hapus riwayat</button>
      </div>
      {#each turns as turn}
        <article>
          <small>Kamu · {date(turn.created_at)}</small>
          <p class="question">{turn.question}</p>
          <strong>Asisten</strong> <small>· Periksa lagi sebelum digunakan</small>
          {#if turn.checklist}
            <form onsubmit={e=>{e.preventDefault();apply(String(new FormData(e.currentTarget).get('steps')))}}>
            <label>Usulan langkah · satu per baris<textarea name="steps" rows="5" value={turn.answer}></textarea></label>
            <button class="quiet" disabled={!!busy}>Tambahkan ke checklist</button>
            </form>
          {:else}
            <p class="answer">{turn.answer}</p>
          {/if}
        </article>
      {/each}
    {/if}
    {#if !profile}
      {#if !busy}
        <p>Hubungkan model lokal atau cloud untuk bertanya. Riwayat tetap bisa dibaca tanpa AI.</p>
        <button onclick={()=>{close();setup()}}>Atur AI</button>
      {/if}
    {:else}
      <fieldset disabled={!!busy}>
        <div class="presets">
          {#each presets as preset,i}
            <button class="quiet" onclick={()=>presetQuestion(i)}>{preset[0]}</button>
          {/each}
        </div>
        <label>Pertanyaan
          <textarea bind:this={input} rows="3" maxlength="1000" bind:value={question} placeholder="Misalnya, kenapa linked list perlu pointer?"></textarea>
        </label>
        <div class="options">
          <input type="file" hidden accept=".pdf,.docx" bind:this={picker} onchange={e=>{const f=e.currentTarget.files?.[0];e.currentTarget.value='';if(f)read(f)}}/>
          <button class="quiet" onclick={()=>picker.click()}>{filename?'Ganti template':'Template PDF / DOCX'}</button>
          <label class="toggle"><input type="checkbox" bind:checked={checklist}/>Jawab sebagai checklist</label>
        </div>
        {#if last}
          <label class="toggle"><input type="checkbox" bind:checked={follow}/>Sertakan tanya jawab terakhir · maks. 1.500 karakter</label>
        {/if}
        <details bind:open={expanded}>
          <summary>Periksa isi yang dikirim · {size.toLocaleString('id-ID')} karakter</summary>
          <label>Konteks tugas · {context.length}/2.000<textarea rows="4" bind:value={context}></textarea></label>
          {#if context.length>2000}<p class="error">Ringkas konteks hingga 2.000 karakter.</p>{/if}
          {#if previous}<p>Cuplikan tanya jawab terakhir</p><p class="source">{previous}</p>{/if}
          {#if filename}
            <label>{filename} · {template.length}/4.000<textarea id="template-text" rows="5" bind:value={template}></textarea></label>
            {#if template.length>4000}<p class="error">Sisakan bagian penting hingga 4.000 karakter.</p>{/if}
            <button class="quiet" onclick={()=>{filename=template=''}}>Lepas template</button>
          {/if}
        </details>
      </fieldset>
    {/if}
  </div>
  <footer>
    {#if error}<p role="alert" tabindex="-1" class="error">{error}</p>{/if}
    {#if notice||busy}<p role="status">{busy||notice}</p>{/if}
    {#if profile}
      <div class="send">
        <p>Ke <strong>{profile.provider} · {profile.model}</strong><br/>{profile.port?'Server lokal bisa meneruskan data ke cloud.':'Biaya cloud bisa berlaku.'} Template hanya untuk sekali kirim.</p>
        <button disabled={!!busy||!question.trim()||context.length>2000||template.length>4000} onclick={ask}>Kirim</button>
      </div>
    {/if}
  </footer>
</dialog>

<style>
  dialog {width:100vw;height:100dvh;max-width:none;max-height:none;border:0;border-radius:0;padding:env(safe-area-inset-top) 0 env(safe-area-inset-bottom);overflow:hidden;overflow-wrap:anywhere}
  dialog[open] {display:flex;flex-direction:column}
  .bar,.body,footer {padding:18px max(24px,calc((100% - 760px)/2))}
  .body {flex:1}
  .question {width:fit-content;max-width:90%;margin-left:auto!important;padding:12px 16px;border-radius:15px;background:var(--panel);color:var(--ink)}
  article>small:first-child {display:block;text-align:right}
  .bar,.history,.options,.send,.presets,.toggle {display:flex;align-items:center;gap:10px}
  .bar,.history,.send {justify-content:space-between}
  .bar,article {border-bottom:1px solid var(--line)}
  .bar p {display:-webkit-box;line-clamp:2;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
  .body {overflow:auto;min-height:0;scroll-padding:12px}
  .history,article,fieldset {margin:0 0 16px}
  article {padding-bottom:18px}
  p,small {color:var(--soft);font-size:0.875rem;line-height:1.5}
  .answer,.question,.source {white-space:pre-wrap;font-size:1rem;margin:6px 0 16px}
  .answer {color:var(--ink);margin-bottom:0}
  .options,.presets {flex-wrap:wrap}
  .toggle {cursor:pointer;min-height:40px}
  .toggle input {width:18px;min-height:18px;accent-color:var(--accent)}
  fieldset {gap:14px;margin:0;grid-template-columns:minmax(0,1fr)}
  button.quiet {padding:7px 11px;min-height:42px;font-size:0.875rem}
  textarea {width:100%;padding:10px;border-radius:9px;resize:vertical;border:1px solid var(--border);background:var(--panel);color:inherit;font:400 1rem/1.5 "IBM Plex Sans",sans-serif}
  summary {cursor:pointer;line-height:1.45;padding:10px 0;color:var(--soft)}
  article label,details label {margin-block:12px}
  footer {border-top:1px solid var(--line)}
  footer:empty {display:none}
  footer>p {margin-bottom:8px;color:var(--ink)}
  strong {color:var(--ink)}
  @media(max-width:540px),(max-height:620px){
    .bar,.body,footer {padding:10px 14px}
    h2 {font-size:1.375rem}
    .send p {font-size:0.8125rem}
    .presets {display:grid;grid-template-columns:repeat(2,minmax(0,1fr))}
  }
</style>
