<script lang="ts">
  import {tick} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';
  import {blank,fromTemplate,exportDocx,type Report} from './lib/document';
  import type {Task} from './lib/api/tasks';
  import type {Profile} from './lib/capture';

  let {setup}:{setup:()=>void}=$props();
  let dialog:HTMLDialogElement;
  let editor=$state<HTMLTextAreaElement>()!;
  let picker=$state<HTMLInputElement>()!;
  let doc=$state<Report>(blank(''));
  let profile=$state<Profile|null>(null);
  let id='',title=$state(''),context=$state(''),instruction=$state('');
  let current=$state(1);
  let active=$derived(doc.fields[current]);
  let words=$derived(doc.fields.reduce((n,f)=>n+(f.text.match(/\S+/g)?.length??0),0));
  let suggestion=$state<string>();
  let selection=$state<{start:number;end:number}>();
  let text=$derived(selection?active.text.slice(selection.start,selection.end):active.text);
  let busy=$state(''),error=$state(''),notice=$state('');
  let ready=$state(false),dirty=$state(false),saved=$state(false);
  let reviewing=$state(false);
  let aiPanel=$state(false);
  let original=$state<string>();
  const send=<T,>(action:string,data:object={})=>invoke<T>('report_task',{id,request:{action,...data}});

  async function run(message:string,work:()=>Promise<void>){
    if(busy)return;
    busy=message;error=notice='';
    try {await work()}
    catch(e){error=typeof e==='string'?e:'Proses gagal. Periksa dokumen, lalu coba lagi.'}
    finally {busy=''}
    await tick();
    if(error)dialog.querySelector<HTMLElement>('[role=alert]')?.focus();
  }

  function setDoc(data:Report){
    current=0;
    doc=data;
    current=doc.source?Math.max(0,doc.fields.findIndex(f=>/^(isi|isi laporan)$/i.test(f.label))):Math.min(doc.fields.length-1,1);
    suggestion=undefined;original=selection=undefined;
    reviewing=aiPanel=false;
  }

  export function open(task:Task,course:string){
    if(!task.id)return;
    id=task.id;title=task.title;
    context=[title,course,task.requirements].filter(Boolean).join('\n');
    ready=dirty=saved=false;
    instruction='';profile=null;
    setDoc(blank(title));
    dialog.showModal();
    void run('Membuka laporan…',async()=>{
      const data=await send<Report|null>('load');
      if(data){setDoc(data);saved=true}
      ready=true;
      try{profile=await invoke<Profile|null>('ai_setup',{request:{action:'status'}})}
      catch{error='Profil AI tidak terbaca. Kamu tetap bisa menyunting dan mengekspor laporan.'}
    });
  }

  function close(){
    if(busy||((dirty||suggestion)&&!window.confirm('Tutup laporan dan buang perubahan yang belum disimpan?')))return;
    dialog.close();
    setDoc(blank(''));ready=false;context=instruction='';
  }

  function change(){
    dirty=true;notice=error='';selection=undefined;original=undefined;
  }

  function select(i:number){
    if(suggestion&&!window.confirm('Buang usulan AI untuk bagian ini?'))return;
    current=i;selection=undefined;original=undefined;suggestion=undefined;error=notice='';
    reviewing=false;
    void tick().then(()=>editor?.focus());
  }

  function read(file:File){
    void run('Membaca template…',async()=>{
      const data=await fromTemplate(file,title);
      if((dirty||saved||suggestion)&&!window.confirm('Ganti isi editor dengan template ini? Salinan tersimpan tetap ada sampai kamu menyimpan lagi.'))return;
      setDoc(data);change();
    });
  }

  async function persist(){
    await send('save',{draft:$state.snapshot(doc)});
    dirty=false;saved=true;
    notice='Laporan tersimpan di perangkat.';
  }

  function download(){
    if(!words){error='Isi laporan terlebih dahulu.';return}
    if(doc.fields.some(f=>!f.text.trim())&&!window.confirm('Beberapa bagian masih kosong. Ekspor apa adanya?'))return;
    void run('Menyiapkan DOCX…',async()=>{
      const data=await exportDocx(doc);
      if(dirty||!saved)await persist();
      const path=await send<string>('export',{data});
      notice='DOCX tersimpan di '+path;
    });
  }

  function clear(){
    if(!window.confirm('Hapus laporan, isian dan template untuk tugas ini? Tugas dan riwayat asisten tetap ada.'))return;
    void run('Menghapus laporan…',async()=>{
      await send('delete');
      setDoc(blank(title));dirty=saved=false;
      notice='Laporan dihapus.';
    });
  }

  function pickSelection(){
    if(editor.selectionEnd===editor.selectionStart){
      error='Blok teks di editor dulu, lalu pilih tombol ini.';return;
    }
    selection={start:editor.selectionStart,end:editor.selectionEnd};
    error=notice='';aiPanel=true;
  }

  function ask(){
    if(!profile||!instruction.trim())return;
    void run('AI sedang menyusun usulan…',async()=>{
      suggestion=await send<string>('suggest',{profile:$state.snapshot(profile),instruction,context,label:active.label,text});
      await tick();
      dialog.querySelector<HTMLTextAreaElement>('#proposal')?.focus();
    });
  }

  function apply(){
    if(!suggestion?.trim())return;
    const before=active.text;
    active.text=selection?before.slice(0,selection.start)+suggestion+before.slice(selection.end):suggestion;
    change();original=before;suggestion=undefined;aiPanel=false;reviewing=false;
    void tick().then(()=>editor?.focus());
    notice='Usulan masuk ke editor. Simpan jika sudah sesuai.';
  }
</script>
<dialog bind:this={dialog} aria-labelledby="report-title" oncancel={e=>{e.preventDefault();close()}}>
  <div class="row heading">
    <div><h2 id="report-title">Ruang laporan</h2><p>{title}</p></div>
    <button class="quiet" disabled={!!busy} onclick={close}>Kembali</button>
  </div>
  {#if ready}
    <div class="workspace">
      <fieldset disabled={!!busy} class="editor">
        <div class="row">
          <div class="tabs">
            <button class="quiet" aria-pressed={!reviewing} onclick={()=>reviewing=false}>Tulis</button>
            <button class="quiet" aria-pressed={reviewing} onclick={()=>reviewing=true}>Baca</button>
          </div>
          <span>{words.toLocaleString('id-ID')} kata</span>
        </div>
        {#if reviewing}
          <div class="paper">
            {#each doc.fields as field,i}
              <button class="jump" onclick={()=>select(i)}>{field.label}</button>
              <p>{field.text||'Belum diisi'}</p>
            {/each}
          </div>
        {:else}
          <div class="navigation">
            <label>Bagian {current+1} dari {doc.fields.length}
              <select value={current} onchange={e=>{const i=Number(e.currentTarget.value);e.currentTarget.value=String(current);select(i)}}>
                {#each doc.fields as field,i}
                  <option value={i}>{field.label}{field.label.startsWith('Paragraf ')?' · '+field.text.slice(0,45):''}</option>
                {/each}
              </select>
            </label>
            <button class="quiet" disabled={current===0} aria-label="Bagian sebelumnya" onclick={()=>select(current-1)}>←</button>
            <button class="quiet" disabled={current===doc.fields.length-1} aria-label="Bagian berikutnya" onclick={()=>select(current+1)}>→</button>
          </div>
          <textarea class="writing" bind:this={editor} aria-label="Teks bagian" placeholder="Mulai menulis di sini…" bind:value={active.text} readonly={suggestion!==undefined} oninput={change}></textarea>
          <div class="tools">
            {#if suggestion===undefined}
              <button class="quiet" onclick={pickSelection}>Gunakan teks terpilih</button>
              {#if original!==undefined}<button class="quiet" onclick={()=>{active.text=original??'';change()}}>Urungkan usulan</button>{/if}
            {:else}<p>Periksa usulan AI sebelum melanjutkan.</p>{/if}
          </div>
        {/if}
      </fieldset>
      <fieldset disabled={!!busy} class="sidebar">
        <div>
          <h3>Template</h3>
          <p>{doc.filename||'Laporan A4 · Times New Roman'}</p>
        </div>
        <input type="file" hidden accept=".pdf,.docx" bind:this={picker} onchange={e=>{const f=e.currentTarget.files?.[0];e.currentTarget.value='';if(f)read(f)}}/>
        <button class="quiet" onclick={()=>picker.click()}>{doc.filename?'Ganti template':'Pilih DOCX atau PDF'}</button>
        {#if doc.source}
          <p>Salinan DOCX ikut disimpan dan dicadangkan. Periksa hasil ekspor di Word.</p>
        {:else}
          <p>Gunakan penanda <code>{'{{judul}}'}</code> dan <code>{'{{isi}}'}</code> di Word, atau sunting tiap paragraf. PDF hanya menyertakan teks.</p>
        {/if}
        <div class="rule"></div>
        <h3>Bantuan AI</h3>
        {#if !profile}
          <p>Kamu bisa menulis dan mengekspor tanpa AI. Untuk terhubung, simpan laporan lalu buka pengaturan AI.</p>
          <button class="quiet" disabled={dirty} onclick={()=>{close();setup()}}>Atur AI</button>
        {:else if suggestion!==undefined}
          <label>Usulan untuk {active.label}
            <textarea id="proposal" rows="8" bind:value={suggestion}></textarea>
          </label>
          <div class="tools">
            <button class="quiet" onclick={()=>{suggestion=undefined;selection=undefined}}>Abaikan</button>
            <button disabled={!suggestion.trim()} onclick={apply}>Terapkan</button>
          </div>
        {:else}
          <p>{selection?'Cuplikan dari ':''}{active.label} · {profile.provider} · {profile.model}</p>
          <div class="tools">
            <button class="quiet" onclick={()=>instruction='Susun draf bagian ini berdasarkan ketentuan tugas. Tandai bagian yang memerlukan data dariku.'}>Susun draf</button>
            <button class="quiet" onclick={()=>instruction='Perbaiki susunan kalimat dan ejaan. Pertahankan isi dan gaya bahasaku.'}>Perbaiki teks</button>
          </div>
          <label>Instruksi<textarea rows="3" maxlength="2000" bind:value={instruction} placeholder="Contoh, jelaskan tujuan praktikum ini."></textarea></label>
          <details bind:open={aiPanel}>
            <summary>Periksa konteks dan teks</summary>
            <label>Konteks tugas<textarea rows="4" bind:value={context}></textarea></label>
            <p class="sample">{text||'Bagian ini masih kosong.'}</p>
            {#if selection}<button class="quiet" onclick={()=>selection=undefined}>Pakai seluruh bagian</button>{/if}
          </details>
          {#if context.length>8000||text.length>16000}
            <p class="error">Ringkas konteks hingga 8.000 karakter atau blok teks hingga 16.000 karakter.</p>
          {/if}
          <p>Model menerima instruksi, konteks, nama bagian, dan teks yang dipilih. {profile.port?'Server lokal bisa meneruskan data ke cloud.':'Biaya cloud bisa berlaku.'}</p>
          <button disabled={!instruction.trim()||context.length>8000||text.length>16000} onclick={ask}>Minta usulan</button>
        {/if}
        {#if saved||dirty}
          <button class="jump" onclick={clear}>Hapus laporan</button>
        {/if}
      </fieldset>
    </div>
  {/if}
  <footer>
    {#if error}<p class="error" role="alert" tabindex="-1">{error}</p>{/if}
    {#if busy||notice}<p role="status">{busy||notice}</p>{/if}
    {#if ready}
      <div class="row">
        <span>{dirty?'Belum disimpan':saved?'Tersimpan':'Laporan baru'}</span>
        <div class="tools">
          <button class="quiet" disabled={!!busy||suggestion!==undefined||(!dirty&&saved)} onclick={()=>run('Menyimpan…',persist)}>Simpan laporan</button>
          <button disabled={!!busy||suggestion!==undefined} onclick={download}>Ekspor DOCX</button>
        </div>
      </div>
    {/if}
  </footer>
</dialog>
<style>
  dialog {width:min(1020px,96vw);max-width:96vw;padding:0;overflow:hidden;overflow-wrap:anywhere}
  dialog[open] {display:flex;flex-direction:column}
  .row,.tools,.tabs,.navigation {display:flex;align-items:center;gap:10px}
  .tools {flex-wrap:wrap}
  .row {justify-content:space-between}
  .heading,footer {padding:16px 24px;flex:none}
  .heading {border-bottom:1px solid var(--line)}
  .heading div {min-width:0}
  .heading p {overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
  .workspace {display:grid;grid-template-columns:minmax(0,1fr) minmax(280px,34%);min-height:0;overflow:hidden}
  fieldset {display:flex;flex-direction:column;min-width:0;min-height:0;gap:13px;margin:0;padding:20px 24px;overflow:auto}
  fieldset>* {flex-shrink:0}
  .sidebar {border-left:1px solid var(--line);background:var(--panel)}
  .navigation {align-items:end}
  .navigation label {flex:1}
  .navigation button {font-size:1.25rem;min-height:46px;min-width:44px}
  .tabs {gap:4px}
  button.quiet {padding:7px 12px;min-height:42px;font-size:0.875rem}
  .tabs button {border-color:transparent}
  .tabs button[aria-pressed=true] {background:var(--hover);border-color:var(--line)}
  h3 {margin:0;font-size:1.0625rem;font-weight:600}
  h3+p {margin-top:5px}
  .rule {height:1px;background:var(--line);margin-block:4px}
  p,span,summary {font-size:0.875rem;line-height:1.5;color:var(--soft)}
  summary {cursor:pointer;padding-block:8px}
  .jump {color:var(--soft);background:none;border:none;text-decoration:underline;font-size:0.875rem;padding:6px 0;text-align:left}
  textarea {display:block;width:100%;min-width:0;padding:11px;resize:vertical;color:var(--ink);background:var(--bg);border-radius:8px;border:1px solid var(--border);font:400 1rem/1.5 "IBM Plex Sans",sans-serif}
  .writing,.paper {flex:1 1 auto;height:46vh;min-height:175px;resize:none;padding:22px}
  .writing,.paper p {font:1.125rem/1.7 Newsreader,Georgia,serif;color:var(--ink)}
  .paper {overflow:auto;border:1px solid var(--line);border-radius:10px}
  .paper p,.sample {white-space:pre-wrap;margin-bottom:16px}
  .sample {margin-top:12px;max-height:180px;overflow:auto}
  footer {border-top:1px solid var(--line)}
  footer p {margin-bottom:10px;color:var(--ink)}
  @media(max-width:750px){
    .workspace {display:block;overflow:auto}
    fieldset {overflow:visible;padding:14px}
    .sidebar {border-left:none;border-top:1px solid var(--line)}
    .heading,footer {padding:10px 14px}
    .writing,.paper {height:36vh;padding:14px}
    h2 {font-size:1.375rem}
    footer .row {align-items:flex-start;flex-direction:column;gap:4px}
    footer .tools {width:100%;gap:6px;flex-wrap:nowrap}
    footer button,footer button.quiet {padding:6px;flex:1;font-size:0.875rem;min-height:44px}
    .navigation {gap:4px}
  }
</style>
