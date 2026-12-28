<script lang="ts">
  import {compilePlan,freeTime} from './lib/planner';
  import {android} from './lib/device';
  import {tick,onMount} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';
  import {ArrowUpRight, ArrowUp, SquarePen, SlidersHorizontal, MessageCircle,Plus,Paperclip} from '@lucide/svelte';
  import {academicData, type AcademicData} from './lib/api/academics';
  import {duration, ranked, levels, states, type Board, type Proposal} from './lib/api/tasks';
  import {zones,type Semester} from './lib/api/semesters';
  import type {Draft,Profile} from './lib/capture';
  import {emptyDraft} from './lib/campus';
  import {academicProposal,type Edit} from './lib/agent';

  let {semester,setup,review,openTask,attach,turns=$bindable()}:{
    attach:(seed?:Draft,file?:File,instruction?:string)=>void;
    turns:{question:string;answer:string}[];
    semester?:Semester;setup:()=>void;review:(p:Proposal)=>void;openTask:(id:string)=>void
  }=$props();
  let picker:HTMLInputElement;
  let attachment=$state<File>();
  let edit=$state<Edit>();
  let seed=$state<Draft>();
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
  let planning=$state(false);
  let plan=$state.raw<ReturnType<typeof compilePlan>>([]);
  let undo=$state('');
  let selected=$state<number[]>([]);
  const approved=$derived(plan.filter((_,i)=>selected.includes(i)));
  function discardPlan(){plan=[];selected=[]}
  function reset(){
    discardPlan();undo='';
    edit=seed=attachment=undefined;turns=[];question=error='';proposal=undefined;follow=options=false;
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
    if(!board || !semester)return 'Belum ada semester. Hari ini '+new Intl.DateTimeFormat('sv-SE').format(new Date());
    const q=question.toLowerCase();
    const onlyTasks=/tugas|deadline|tenggat/.test(q)&&!/jadwal|kelas|kuliah|ruang|dosen|belajar/.test(q);
    const onlyClasses=/jadwal|kelas|ruang|dosen|mata kuliah|libur|kalender/.test(q)&&!/tugas|deadline|tenggat|belajar/.test(q);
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
    if(includeNames&&/dosen|pengampu/.test(q))lines.push('Daftar dosen',...names.values());
    if(includeClasses&&(planning||!onlyTasks)){
      const matches=courses.filter(([,name])=>q.includes(name.toLowerCase())).map(([id])=>id);
      const requested=matches.length?data?.meetings.filter(m=>matches.includes(m.course_id)&&!m.cancelled):undefined;
      const upcoming=week.concat((data?.meetings??[]).filter(m=>!m.cancelled&&m.day>=local(now+7*86400000).slice(0,10)&&m.day<local(now+14*86400000).slice(0,10)));
      const selected=requested??(/minggu depan/.test(q)?upcoming:/besok/.test(q)?week.filter(m=>m.day===local(now+86400000).slice(0,10)):week);
      lines.push(requested?'Jadwal mata kuliah yang disebut':selected===week?'Jadwal 7 hari termasuk hari ini':selected===upcoming?'Jadwal 14 hari termasuk hari ini':'Jadwal besok');
      for(const m of selected)lines.push([m.day,m.start+'–'+m.end,'matkul '+ids.get(m.course_id),m.kind,rooms.get(m.room_id??'')].filter(Boolean).join(' · '));
      for(const e of data?.events??[]){
        if(/kalender|libur|ujian|uts|uas/.test(q)||(e.starts_on<=local(now+7*86400000).slice(0,10)&&e.ends_on>=local(now).slice(0,10)))lines.push(e.title+' '+e.starts_on+' – '+e.ends_on);
      }
    }
    if(includeTasks&&(planning||!onlyClasses)){
      lines.push('Tugas aktif berurutan dari prioritas pertama');
      tasks.forEach((t,i)=>lines.push([i+1,t.title,'matkul '+ids.get(t.course_id??''),states[t.status],levels[t.priority],
        when(t.due_at),t.done+'/'+t.steps+' langkah',t.remaining_minutes===null?'estimasi kosong':'sisa '+t.remaining_minutes+' menit'].join(' · ')));
    }
    if(planning&&includeClasses)lines.push('Alat free_time tersedia. Hanya periksa jadwal kelas dan kalender pukul 08.00–20.00.');
    const last=turns[turns.length-1];
    if(last?.question && follow)lines.push('Tanya jawab sebelumnya',last.question,last.answer.slice(0,1500));
    return lines.join('\n');
  });

  async function open(){
    profile=null;board=undefined;data=undefined;
    error=question='';
    proposal=undefined;
    includeTasks=includeClasses=true;
    includeNames=false;
    now=Date.now();
    if(!semester){await refreshProfile();void scroll();return}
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
    if(busy||plan.length)return;
    if(attachment){
      attach(undefined,attachment,question.trim());attachment=undefined;question='';return;
    }
    if(!question.trim()||!profile)return;
    now=Date.now();
    edit=seed=undefined;
    if(context.length>14000){options=true;return}
    const batch=planning&&!!board&&!!semester&&!android;
    if(batch&&!profile.port&&!window.confirm('Kirim pertanyaan dan konteks pilihanmu ke '+profile.provider+' untuk menyusun rencana?'))return;
    const text=question.trim();
    discardPlan();
    const payload=context;
    busy='Menunggu jawaban…';question=error='';proposal=undefined;options=false;
    pending=text;void scroll();
    try{
      const requestPlan=async(context:string)=>{
        const raw=await invoke<string>('ai_setup',{request:{action:'agent',planning:batch,profile,question:text,context}});
        return JSON.parse(raw.trim().replace(/^\x60{3}(?:json)?\s*/i,'').replace(/\s*\x60{3}$/,''));
      };
      let parsed=await requestPlan(payload);
      if(!mounted)return;
      if(batch&&parsed?.tool){
        if(!includeClasses||!data||!semester||parsed.steps?.length)throw 'Periksa izin jadwal di Data yang dikirim.';
        const slots=freeTime(parsed.tool,data,semester,local(now));
        const expanded=payload+'\nHASIL free_time (jam kampus, 08.00–20.00, hanya jadwal kuliah dan kegiatan): '+slots;
        if(expanded.length>14000)throw 'Kurangi konteks untuk memakai pencarian waktu kosong.';
        if(!profile.port&&!window.confirm('Kirim juga hasil pencarian waktu kosong ke '+profile.provider+'? Ini memakai satu permintaan tambahan.\n'+slots))throw 'Pengiriman waktu kosong dibatalkan.';
        busy='Memeriksa waktu kosong dan menyusun jawaban.';
        parsed=await requestPlan(expanded);
        if(parsed?.tool)throw 'Batas satu pemeriksaan jadwal tercapai. Persempit rentang tanggal.';
      }
      if(typeof parsed?.answer!=='string'||!parsed.answer.trim())throw 'Jawaban kosong. Coba tanyakan lagi.';
      if(!mounted)return;
      if(batch && board && semester){
        plan=compilePlan(parsed.steps,board,semester,includeTasks,includeClasses);
        selected=plan.map((_,i)=>i);
      }
      turns=[...turns.slice(-39),{question:text,answer:parsed.answer}];
      if(batch)return;
      if(parsed.proposal){
        const p=parsed.proposal;
        if(['deadline','create'].includes(p.kind))proposal=preview(p);
        else{
          const next=academicProposal(p,data,courses,includeNames,includeClasses);
          if('change' in next)edit=next;
          else seed=next;
        }
      }
    }catch(e){question=text;error=typeof e==='string'?e:'Format jawaban tidak dikenali. Coba lagi dengan model chat yang mendukung JSON.'}
    finally{busy=pending='';void scroll()}
  }
  async function commitPlan(reverse=false){
    if(!semester||!board||busy||(reverse?!undo:!approved.length))return;
    if(reverse&&!window.confirm('Batalkan rencana terakhir? Tugas dan kegiatan baru dari rencana itu akan dihapus.'))return;
    const count=approved.length;
    const request=reverse?{action:'undo',token:undo}:{action:'apply',steps:approved.map(item=>item.step),offset:board.offset_seconds};
    busy=reverse?'Membatalkan rencana.':'Memeriksa dan menyimpan rencana.';
    error='';
    try{
      const token=await invoke<string|null>('agent_plan',{semesterId:semester.id,request});
      undo=token??'';
      discardPlan();
      const answer=reverse?'Rencana terakhir dibatalkan.':count+' langkah tersimpan. Pengingat sudah disesuaikan.';
      turns=[...turns.slice(-39),{question:'',answer}];
      if(mounted)await open();
    }catch(e){error=typeof e==='string'?e:'Status belum diketahui. Periksa agenda sebelum mencoba lagi.'}
    finally{busy='';void scroll()}
  }
  async function applyEdit(){
    if(!edit||!semester||busy)return;
    busy='Menyimpan…';error='';
    try{
      const result=await academicData(semester.id,edit.change);
      if('conflicts' in result)throw 'Periksa jadwal yang bentrok.';
      edit=undefined;
      await open();
      turns=[...turns.slice(-39),{question:'Terapkan perubahan',answer:'Perubahan tersimpan.'}];
    }catch(e){error=typeof e==='string'?e:'Perubahan belum tersimpan.'}
    finally{busy='';void scroll()}
  }
  let pending=$state('');
</script>

<section class="chat" aria-label="Agen akademik">
  <div class="toolbar">
    <h1>Agen akademik</h1>
    {#if !android&&profile&&semester&&board}
      <button class="flat mode" aria-pressed={planning} disabled={!!busy||!!plan.length} onclick={()=>{planning=!planning;options=false;proposal=edit=seed=undefined;input?.focus()}}>Rencana</button>
    {/if}
    {#if profile}<button class="flat model" onclick={setup} disabled={!!busy}>{profile.model}</button>{/if}
    <button class="flat fresh" aria-label="Percakapan baru" title="Hapus percakapan sesi ini" onclick={reset} disabled={!!busy||!turns.length}><SquarePen size={19}/><span>Percakapan baru</span></button>
  </div>
  <div class="stream" bind:this={stream}>
    <div class="thread">
      {#if !turns.length && !pending}
        <div class="welcome">
          <MessageCircle size={32} strokeWidth={1.5}/>
          <h2>Apa yang mau kita bahas?</h2>
          <button class="flat suggestion" onclick={()=>picker.click()}><Paperclip size={17}/>Impor jadwal atau kalender<ArrowUpRight size={17}/></button>
          {#if !semester}
            <button class="flat suggestion" onclick={()=>attach(emptyDraft('Semester baru'))}>Buat semester<ArrowUpRight size={17}/></button>
          {/if}
          {#if profile}
            {#each semester?presets:['Bantu aku menyiapkan semester baru'] as preset}
              <button class="flat suggestion" onclick={()=>{question=preset;input?.focus()}}>{preset}<ArrowUpRight size={17}/></button>
            {/each}
          {:else if !busy}
            <p>Jadwal yang dikenali bisa diimpor langsung. Untuk mengobrol, pilih model di Atur AI.</p>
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
        {#if turn.question}<p class="bubble">{turn.question}</p>{/if}
        <div class="author"><MessageCircle size={17}/>Mas Rudex</div>
        <p class="reply">{turn.answer}</p>
      {/each}
      {#if pending}<p class="bubble">{pending}</p>{/if}
      {#if busy}<p role="status">{busy}</p>{/if}
      {#if error}<p role="alert" class="error">{error}</p>{/if}
      {#if plan.length && semester}
        <section class="proposal batch" aria-label="Pratinjau rencana">
          <strong>Periksa rencana · {zones[semester.time_zone]}</strong>
          <p>Belum disimpan. Pilih langkah yang ingin diterapkan.</p>
          {#each plan as item,i}
            <label><input type="checkbox" value={i} bind:group={selected} disabled={!!busy}/>
              <span>{item.label}<small>{item.detail}</small></span>
            </label>
          {/each}
          <div class="actions">
            <button class="quiet" disabled={!!busy} onclick={discardPlan}>Abaikan</button>
            <button class="primary" disabled={!!busy||!approved.length} onclick={()=>commitPlan()}>Terapkan {approved.length} langkah</button>
          </div>
        </section>
      {:else if undo}
        <button class="quiet" disabled={!!busy} onclick={()=>commitPlan(true)}>Batalkan rencana terakhir</button>
      {/if}
      {#if edit||seed}
        <div class="proposal">
          <strong>{edit?.summary??'Periksa data kuliah'}</strong>
          <div class="actions">
            <button class="quiet" disabled={!!busy} onclick={()=>edit=seed=undefined}>Abaikan</button>
            {#if edit}<button disabled={!!busy} onclick={applyEdit}>Terapkan perubahan</button>
            {:else}<button onclick={()=>{attach(seed);seed=undefined}}>Periksa isian</button>{/if}
          </div>
        </div>
      {/if}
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

    </div>
  </div>
  <input hidden type="file" bind:this={picker} accept=".pdf,.txt,.csv,.tsv,.png,.jpg,.jpeg,.webp" onchange={e=>{attachment=e.currentTarget.files?.[0];e.currentTarget.value='';input?.focus()}}/>
    <form onsubmit={e=>{e.preventDefault();void ask()}}>
      {#if attachment}
        <div class="file"><span>{attachment.name} · Dibaca di perangkat</span><button type="button" class="quiet" onclick={()=>attachment=undefined}>Lepas</button></div>
      {/if}
      {#if options&&profile&&!busy}
        <div class="options">
          <p>Periksa konteks yang akan dikirim bersama pertanyaanmu.</p>
          <label><input type="checkbox" bind:checked={includeTasks}/>Tugas aktif bila relevan</label>
          <label><input type="checkbox" bind:checked={includeClasses}/>Jadwal, ruang dan kalender terkait</label>
          <label><input type="checkbox" bind:checked={includeNames}/>Nama dosen</label>
          {#if turns[turns.length-1]?.question}<label><input type="checkbox" bind:checked={follow}/>Tanya jawab terakhir</label>{/if}
          <pre>{context}</pre>
          <p>{profile.port?'Server lokal dapat meneruskan pesan ke cloud.':'Biaya cloud bisa berlaku.'}</p>
        </div>
      {/if}
      {#if context.length>14000}<p>Kurangi pilihan di Data yang dikirim.</p>{/if}
      {#if planning&&!attachment}
        <small>Rencana · Buat tugas, ubah tenggat atau prioritas, dan tambah kegiatan. Maksimal 10 langkah.</small>
      {/if}
      <div class="composer">
        <textarea bind:this={input} placeholder={attachment?"Kelas atau catatan tambahan…":profile?"Tanya Mas Rudex…":"Lampirkan file atau atur AI…"} aria-label="Pertanyaan atau perintah" rows="2" maxlength="1000" bind:value={question} disabled={!!busy||!!plan.length}
          onkeydown={e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing&&!matchMedia('(pointer: coarse)').matches){e.preventDefault();void ask()}}}></textarea>
        <div class="tools">
          <button type="button" class="flat" disabled={!!busy||!!plan.length} onclick={()=>picker.click()} aria-label="Lampirkan file"><Plus size={20}/></button>
          {#if profile}<button type="button" class="flat" aria-expanded={options} disabled={!!busy||!!plan.length} onclick={()=>options=!options}><SlidersHorizontal size={17}/>Data yang dikirim</button>{:else}<button type="button" class="flat" onclick={setup}>Atur AI</button>{/if}
          <button aria-label="Kirim ke agen" disabled={!!busy||!!plan.length||(!attachment&&(!profile||!question.trim()||context.length>14000))}><ArrowUp size={22}/></button>
        </div>
      </div>
      {#if profile}<small>{profile.provider} · {profile.model} · {follow && turns[turns.length-1]?.question?'Tanya jawab terakhir disertakan':'Hanya pesan ini dan data pilihanmu'}</small>{:else}<small>Lampirkan jadwal atau kalender untuk mulai tanpa AI.</small>{/if}
    </form>
</section>
<style>
  .file {display:flex;gap:8px;align-items:center;justify-content:space-between;margin-bottom:8px}
  .tools button {min-width:44px;min-height:44px;justify-content:center}
  .chat {height:calc(100dvh - 74px);display:flex;flex-direction:column;overflow-wrap:anywhere}
  .flat,.toolbar,.tools,.author {display:flex;align-items:center;gap:9px}
  .toolbar {padding:12px 0;border-bottom:1px solid var(--line)}
  h1 {font-size:1.6875rem;letter-spacing:-.03em}
  .model {max-width:32%;overflow:hidden;font-size:0.875rem}
  .flat {border:0;background:transparent;box-shadow:none;color:var(--soft);padding:8px 10px;font-weight:450}
  .flat:hover {background:var(--hover);color:var(--ink)}
  .flat :global(svg) {flex:none}
  .fresh {margin-left:auto;font-size:0.875rem}
  .stream {flex:1;min-height:0;overflow:auto;overscroll-behavior:contain}
  .thread,form {width:min(740px,97%);margin:auto}
  .thread {padding:22px 3px}
  .welcome,.priority {max-width:520px;margin:clamp(10px,4vh,45px) auto 30px;text-align:center}
  .priority {text-align:left}
  h2 {font-size:clamp(1.875rem,4vw,2.75rem);margin:18px 0}
  .suggestion {width:100%;text-align:left;justify-content:space-between;border-bottom:1px solid var(--line);border-radius:0;color:var(--ink)}
  .suggestion small {text-align:right;min-width:72px}
  small,.options,p {color:var(--soft);line-height:1.55}
  p {margin:8px 0 18px}
  .bubble,.reply,pre {white-space:pre-wrap;color:var(--ink)}
  .bubble {width:fit-content;max-width:85%;margin:14px 0 30px auto;background:var(--hover);padding:12px 17px;border-radius:18px 18px 4px 18px}
  .author {font-weight:600}
  .reply {line-height:1.7;margin-bottom:28px}
  .mode[aria-pressed=true] {background:var(--accent);color:var(--on-accent)}
  .batch label {display:flex;align-items:center;gap:12px;padding:10px 0;border-top:1px solid var(--line);cursor:pointer}
  .batch small {display:block;color:var(--soft);font-weight:400;margin-top:4px}
  .batch input {flex:none;width:17px;height:17px;min-height:0;accent-color:var(--accent)}
  .batch .actions {margin-top:12px;justify-content:flex-end;flex-wrap:wrap}
  form>small:first-child {text-align:left;margin:0 0 8px}
  .proposal {border-left:2px solid var(--accent);padding-left:16px}
  .options {max-height:28dvh;overflow:auto;padding:10px;font-size:0.875rem}
  .options label {display:flex;gap:10px;align-items:center;min-height:42px}
  pre {font:inherit}
  form {padding:8px 0 14px}
  form>small {display:block;text-align:center;margin-top:6px}
  .composer {border-radius:20px;border:1px solid var(--line);background:var(--panel);padding:9px}
  .composer:focus-within {border-color:var(--border)}
  textarea {resize:none;border:none;background:transparent;padding:8px;line-height:1.5;outline:none}
  .tools {justify-content:space-between}
  .tools .flat {font-size:0.875rem}
  .tools button:last-child {display:grid;place-items:center;border-radius:50%;padding:0;width:44px;min-height:44px}
  @media(max-width:1000px){
    .chat {height:calc(100dvh - 140px - env(safe-area-inset-top) - env(safe-area-inset-bottom))}
    .toolbar {padding:5px 0}
    .model,.fresh span {display:none}
    form {padding:6px 0}
    form>small {font-size:0.75rem}
    .thread {padding-block:4px}
    .suggestion {font-size:0.9375rem}
  }
  @media(max-height:520px){.toolbar,form>small{display:none}.composer{padding:4px}textarea{height:46px}.options{max-height:20dvh}}
</style>
