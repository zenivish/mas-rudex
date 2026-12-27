<script lang="ts">
  import {tick,onMount} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';
  import {ArrowUpRight, ArrowUp, SquarePen, SlidersHorizontal, MessageCircle} from '@lucide/svelte';
  import {academicData, type AcademicData} from './lib/api/academics';
  import {duration, ranked, levels, states, type Board, type Proposal} from './lib/api/tasks';
  import {zones,type Semester} from './lib/api/semesters';
  import type {Profile} from './lib/capture';

  let {semester,setup,review,openTask,turns=$bindable()}:{
    turns:{question:string;answer:string}[];
    semester?:Semester;setup:()=>void;review:(p:Proposal)=>void;openTask:(id:string)=>void
  }=$props();
  let stream:HTMLDivElement;
  let input=$state<HTMLTextAreaElement>();
  let options=$state(false);
  let follow=$state(false);
  let mounted=true;
  onMount(()=>{
    void open();
    return ()=>{mounted=false}
  });
  async function scroll(){
    await tick();
    if(mounted)stream.scrollTop=stream.scrollHeight;
  }
  export async function refreshProfile(){
    try {profile=await invoke<Profile|null>('ai_setup',{request:{action:'status'}})}
    catch{profile=null;error='Profil tidak tersedia. Buka pengaturan AI.'}
  }
  function reset(){
    turns=[];question=error='';proposal=undefined;follow=options=false;
    input?.focus();
  }
  let board=$state.raw<Board>();
  let data=$state.raw<AcademicData>();
  let profile=$state<Profile|null>(null);
  let question=$state('');

  let error=$state('');
  let proposal=$state<Proposal>();
  let busy=$state('');
  let includeTasks=$state(true);
  let includeClasses=$state(true);
  let includeNames=$state(false);
  let now=$state(0);
  let tasks=$derived(board?ranked(board):[]);
  let courses=$derived(board?.courses??[]);
  const local=(ms:number)=>new Date(ms+(board?.offset_seconds??0)*1000).toISOString().slice(0,16);
  const when=(due:number|null)=>due===null?'Tanpa tenggat':local(due*1000).replace('T',' ');
  const display=new Intl.DateTimeFormat('id-ID',{day:'numeric',month:'short',hour:'2-digit',minute:'2-digit',timeZone:'UTC'});
  function dateText(date:string){
    const label=local(now).startsWith(date.slice(0,10))?'Hari ini, '+date.slice(11,16):display.format(new Date(date+'Z'));
    return label+' '+(semester?zones[semester.time_zone]:'');
  }
  const presets=['Besok ada apa saja?', 'Tugas mana yang harus kukerjakan dulu?', 'Susun rencana belajar 7 hari ke depan.'];
  let week=$derived(data?.meetings.filter(m=>!m.cancelled && m.day>=local(now).slice(0,10) && m.day<local(now+7*86400000).slice(0,10))??[]);
  let context=$derived.by(()=>{
    if(!board || !semester)return '';
    const names=new Map(data?.lecturers.map(l=>[l.id,l.name]));
    const rooms=new Map(data?.rooms.map(r=>[r.id,[r.name,r.building].filter(Boolean).join(', ')]));
    const ids=new Map(courses.map(([id],i)=>[id,i+1]));
    const lines=['Waktu kampus '+local(now)+' '+zones[semester.time_zone],
      'Semester '+semester.starts_on+' sampai '+semester.ends_on,
      'Mata kuliah'];
    for(const [id,name] of courses){
      const lecturers=includeNames?data?.courses.find(c=>c.id===id)?.lecturer_ids.map(l=>names.get(l)).join(', '):'';
      lines.push([ids.get(id),name,lecturers].filter(Boolean).join(' · '));
    }
    if(includeClasses){
      lines.push('Jadwal 7 hari termasuk hari ini');
      for(const m of week)lines.push([m.day,m.start+'–'+m.end,'matkul '+ids.get(m.course_id),m.kind,rooms.get(m.room_id??'')].filter(Boolean).join(' · '));
    }
    if(includeTasks){
      lines.push('Tugas aktif berurutan dari prioritas pertama');
      tasks.forEach((t,i)=>lines.push([i+1,t.title,'matkul '+ids.get(t.course_id??''),states[t.status],levels[t.priority],
        when(t.due_at),t.done+'/'+t.steps+' langkah',t.remaining_minutes===null?'estimasi kosong':'sisa '+t.remaining_minutes+' menit'].join(' · ')));
    }
    const last=turns[turns.length-1];
    if(last && follow)lines.push('Tanya jawab sebelumnya',last.question,last.answer.slice(0,1500));
    return lines.join('\n');
  });

  async function open(){
    profile=null;board=undefined;data=undefined;
    error=question='';
    proposal=undefined;
    includeTasks=includeClasses=true;
    includeNames=false;
    now=Date.now();
    if(!semester)return;
    busy='Membaca agenda…';
    try{
      board=await invoke<Board>('task_data',{semesterId:semester.id,change:null});
      const result=await academicData(semester.id);
      if('conflicts' in result)throw 'Jadwal belum bisa dibuka.';
      data=result;
      await refreshProfile();
    }catch(e){error=typeof e==='string'?e:'Agenda belum bisa dibuka.'}
    finally{busy='';void scroll()}
  }

  // Model hanya boleh mengisi formulir. ID lokal tidak pernah diambil dari teks jawaban.
  function preview(p:Record<string,unknown>):Proposal {
    const invalid='Usulan tidak lengkap. Sebutkan nama tugas, mata kuliah, tanggal dan jam secara spesifik.';
    const due=p.due??'';
    if(typeof due!=='string' || (due && (!/^\d{4}-\d\d-\d\dT\d\d:\d\d$/.test(due)
      || !Number.isFinite(Date.parse(due+'Z')) || new Date(due+'Z').toISOString().slice(0,16)!==due)))throw invalid;
    if(p.kind==='deadline' && includeTasks && due && typeof p.task==='number' && Number.isInteger(p.task)){
      const t=tasks[p.task-1];
      if(t?.course_id)return {id:t.id,course:t.course_id,title:t.title,due,minutes:t.estimate_minutes};
    }
    if(p.kind==='create' && typeof p.course==='number' && Number.isInteger(p.course)
      && typeof p.title==='string' && p.title.trim() && p.title.length<=200){
      const course=courses[p.course-1]?.[0];
      const minutes=p.minutes??null;
      if(minutes!==null && (typeof minutes!=='number'||!Number.isInteger(minutes)||minutes<1||minutes>60000))throw invalid;
      if(course)return {id:null,course,title:p.title.trim(),due,minutes};
    }
    throw invalid;
  }
  async function ask(){
    if(!question.trim()||!profile||busy)return;
    if(context.length>14000){options=true;return}
    const text=question.trim();
    const payload=context;
    busy='Menunggu jawaban…';question=error='';proposal=undefined;options=false;
    pending=text;void scroll();
    try{
      const raw=await invoke<string>('ai_setup',{request:{action:'agent',profile,question:text,context:payload}});
      const parsed=JSON.parse(raw.trim().replace(/^```(?:json)?\s*/i,'').replace(/\s*```$/,''));
      if(typeof parsed?.answer!=='string'||!parsed.answer.trim())throw 'Jawaban kosong. Coba tanyakan lagi.';
      if(!mounted)return;
      turns=[...turns.slice(-39),{question:text,answer:parsed.answer}];
      if(parsed.proposal)proposal=preview(parsed.proposal);
    }catch(e){question=text;error=typeof e==='string'?e:'Format jawaban tidak dikenali. Coba lagi dengan model chat yang mendukung JSON.'}
    finally{busy=pending='';void scroll()}
  }
  let pending=$state('');
</script>

<section class="chat" aria-label="Agen akademik">
  <div class="toolbar">
    <h1>Agen akademik</h1>
    {#if profile}<button class="flat model" onclick={setup} disabled={!!busy}>{profile.model}</button>{/if}
    <button class="flat fresh" aria-label="Percakapan baru" title="Hapus percakapan sesi ini" onclick={reset} disabled={!!busy||!turns.length}><SquarePen size={19}/><span>Percakapan baru</span></button>
  </div>
  <div class="stream" bind:this={stream}>
    <div class="thread">
      {#if !semester}
        <h2>Aktifkan semester dulu</h2><p>Pilih semester di menu Semester untuk membuka agenda di sini.</p>
      {:else if board && !turns.length && !pending}
        <div class="welcome">
          <MessageCircle size={32} strokeWidth={1.5}/>
          <h2>Apa yang mau kita bahas?</h2>
          {#if profile}
            {#each presets as preset}
              <button class="flat suggestion" onclick={()=>{question=preset;input?.focus()}}>{preset}<ArrowUpRight size={17}/></button>
            {/each}
          {:else if !busy}
            <p>Pilih model lokal atau cloud untuk mulai mengobrol. Prioritas tugas tetap tersedia tanpa AI.</p>
            <button onclick={setup}>Atur AI</button>
          {/if}
        </div>
        {#if tasks.length}
          <div class="priority">
            <small>Smart Priority · dihitung di perangkat</small>
            {#each tasks.slice(0,3) as t}
              <button class="flat suggestion" onclick={()=>openTask(t.id)}>{t.title}<small>{t.remaining_minutes!==null?duration(t.remaining_minutes):t.due_at!==null?dateText(local(t.due_at*1000)):'Tanpa tenggat'}</small></button>
            {/each}
          </div>
        {/if}
      {/if}
      {#each turns as turn}
        <p class="bubble">{turn.question}</p>
        <div class="author"><MessageCircle size={17}/>Mas Rudex</div>
        <p class="reply">{turn.answer}</p>
      {/each}
      {#if pending}<p class="bubble">{pending}</p>{/if}
      {#if busy}<p role="status">{busy}</p>{/if}
      {#if error}<p role="alert" class="error">{error}</p>{/if}
      {#if proposal}
        <div class="proposal">
          <strong>{proposal.id?'Usulan perubahan tenggat':'Usulan tugas baru'} · {proposal.title}</strong>
          <p>{new Map(courses).get(proposal.course)} · {proposal.due?dateText(proposal.due):'Tanpa tenggat'}</p>
          {#if !proposal.id && proposal.minutes}<p>Estimasi {duration(proposal.minutes)}</p>{/if}
          <p>Periksa isian sebelum menyimpan.</p>
          <div class="actions">
            <button class="quiet" onclick={()=>proposal=undefined}>Abaikan</button>
            <button onclick={()=>review(proposal!)}>Periksa isian</button>
          </div>
        </div>
      {/if}
      {#if !busy && !profile && turns.length}<button onclick={setup}>Atur AI</button>{/if}
    </div>
  </div>
  {#if profile && board}
    <form onsubmit={e=>{e.preventDefault();void ask()}}>
      {#if options}
        <div class="options">
          <p>Waktu kampus, tanggal semester dan nama mata kuliah selalu disertakan.</p>
          <label><input type="checkbox" bind:checked={includeTasks}/>Tugas aktif ({tasks.length})</label>
          <label><input type="checkbox" bind:checked={includeClasses}/>Jadwal dan ruang 7 hari ({week.length})</label>
          <label><input type="checkbox" bind:checked={includeNames}/>Nama dosen</label>
          {#if turns.length}<label><input type="checkbox" bind:checked={follow}/>Tanya jawab terakhir</label>{/if}
          <pre>{context}</pre>
          <p>{profile.port?'Server lokal dapat meneruskan pesan ke cloud.':'Biaya cloud bisa berlaku.'}</p>
        </div>
      {/if}
      {#if context.length>14000}<p>Kurangi pilihan di Data yang dikirim.</p>{/if}
      <div class="composer">
        <textarea bind:this={input} placeholder="Tanya Mas Rudex…" aria-label="Pertanyaan atau perintah" rows="2" maxlength="1000" bind:value={question} disabled={!!busy}
          onkeydown={e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing&&!matchMedia('(pointer: coarse)').matches){e.preventDefault();void ask()}}}></textarea>
        <div class="tools">
          <button type="button" class="flat" aria-expanded={options} disabled={!!busy} onclick={()=>options=!options}><SlidersHorizontal size={17}/>Data yang dikirim</button>
          <button aria-label="Kirim ke agen" disabled={!!busy||!question.trim()||context.length>14000}><ArrowUp size={22}/></button>
        </div>
      </div>
      <small>{profile.provider} · {profile.model} · {follow && turns.length?'Tanya jawab terakhir disertakan':'Hanya pesan ini dan data pilihanmu'}</small>
    </form>
  {/if}
</section>
<style>
  .chat {height:calc(100dvh - 74px);display:flex;flex-direction:column;overflow-wrap:anywhere}
  .flat,.toolbar,.tools,.author {display:flex;align-items:center;gap:9px}
  .toolbar {padding:12px 0;border-bottom:1px solid var(--line)}
  h1 {font-size:27px;letter-spacing:-.03em}
  .model {max-width:32%;overflow:hidden;font-size:14px}
  .flat {border:0;background:transparent;box-shadow:none;color:var(--soft);padding:8px 10px;font-weight:450}
  .flat:hover {background:var(--hover);color:var(--ink)}
  .flat :global(svg) {flex:none}
  .fresh {margin-left:auto;font-size:14px}
  .stream {flex:1;min-height:0;overflow:auto;overscroll-behavior:contain}
  .thread,form {width:min(740px,97%);margin:auto}
  .thread {padding:22px 3px}
  .welcome,.priority {max-width:520px;margin:clamp(10px,4vh,45px) auto 30px;text-align:center}
  .priority {text-align:left}
  h2 {font-size:clamp(30px,4vw,44px);margin:18px 0}
  .suggestion {width:100%;text-align:left;justify-content:space-between;border-bottom:1px solid var(--line);border-radius:0;color:var(--ink)}
  .suggestion small {text-align:right;min-width:72px}
  small,.options,p {color:var(--soft);line-height:1.55}
  p {margin:8px 0 18px}
  .bubble,.reply,pre {white-space:pre-wrap;color:var(--ink)}
  .bubble {width:fit-content;max-width:85%;margin:14px 0 30px auto;background:var(--hover);padding:12px 17px;border-radius:18px 18px 4px 18px}
  .author {font-weight:600}
  .reply {line-height:1.7;margin-bottom:28px}
  .proposal {border-left:2px solid var(--accent);padding-left:16px}
  .options {max-height:28dvh;overflow:auto;padding:10px;font-size:14px}
  .options label {display:flex;gap:10px;align-items:center;min-height:42px}
  pre {font:inherit}
  form {padding:8px 0 14px}
  form>small {display:block;text-align:center;margin-top:6px}
  .composer {border-radius:20px;border:1px solid var(--line);background:var(--panel);padding:9px}
  .composer:focus-within {border-color:var(--border)}
  textarea {resize:none;border:none;background:transparent;padding:8px;line-height:1.5;outline:none}
  .tools {justify-content:space-between}
  .tools .flat {font-size:14px}
  .tools button:last-child {display:grid;place-items:center;border-radius:50%;padding:0;width:44px;min-height:44px}
  @media(max-width:1000px){
    .chat {height:calc(100dvh - 140px - env(safe-area-inset-top) - env(safe-area-inset-bottom))}
    .toolbar {padding:5px 0}
    .model,.fresh span {display:none}
    form {padding:6px 0}
    form>small {font-size:12px}
    .thread {padding-block:4px}
    .suggestion {font-size:15px}
  }
  @media(max-height:520px){.toolbar,form>small{display:none}.composer{padding:4px}textarea{height:46px}.options{max-height:20dvh}}
</style>
