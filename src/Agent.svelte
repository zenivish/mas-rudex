<script lang="ts">
  import {tick} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';
  import {ArrowUpRight, X} from '@lucide/svelte';
  import {academicData, type AcademicData} from './lib/api/academics';
  import {duration, ranked, levels, states, type Board, type Proposal} from './lib/api/tasks';
  import {zones,type Semester} from './lib/api/semesters';
  import type {Profile} from './lib/capture';

  let {semester,setup,review,openTask}:{
    semester?:Semester;setup:()=>void;review:(p:Proposal)=>void;openTask:(id:string)=>void
  }=$props();
  let dialog:HTMLDialogElement;
  let output=$state<HTMLElement>();
  let board=$state.raw<Board>();
  let data=$state.raw<AcademicData>();
  let profile=$state<Profile|null>(null);
  let question=$state('');
  let answer=$state('');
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
    return lines.join('\n');
  });

  export async function open(){
    profile=null;board=undefined;data=undefined;
    answer=error=question='';
    proposal=undefined;
    includeTasks=includeClasses=true;
    includeNames=false;
    now=Date.now();
    dialog.showModal();
    dialog.scrollTop=0;
    if(!semester)return;
    busy='Membaca agenda…';
    try{
      board=await invoke<Board>('task_data',{semesterId:semester.id,change:null});
      const result=await academicData(semester.id);
      if('conflicts' in result)throw 'Jadwal belum bisa dibuka.';
      data=result;
      profile=await invoke<Profile|null>('ai_setup',{request:{action:'status'}});
    }catch(e){error=typeof e==='string'?e:'Agenda belum bisa dibuka.'}
    finally{busy=''}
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
  async function ask(event:SubmitEvent){
    event.preventDefault();
    if(!question.trim()||!profile||busy)return;
    busy='Menunggu jawaban…';answer=error='';proposal=undefined;
    try{
      const raw=await invoke<string>('ai_setup',{request:{action:'agent',profile,question:question.trim(),context}});
      const parsed=JSON.parse(raw.trim().replace(/^```(?:json)?\s*/i,'').replace(/\s*```$/,''));
      if(typeof parsed?.answer!=='string'||!parsed.answer.trim())throw 'Jawaban kosong. Coba tanyakan lagi.';
      answer=parsed.answer;
      if(parsed.proposal)proposal=preview(parsed.proposal);
    }catch(e){error=typeof e==='string'?e:'Format jawaban tidak dikenali. Coba lagi dengan model chat yang mendukung JSON.'}
    finally{busy='';await tick();output?.scrollIntoView({block:'nearest'})}
  }
</script>

<dialog bind:this={dialog} aria-labelledby="agent-title" oncancel={e=>{if(busy)e.preventDefault()}}>
  <div class="head">
    <h2 id="agent-title">Agen akademik</h2>
    <button class="plain" disabled={!!busy} aria-label="Tutup agen" onclick={()=>dialog.close()}><X size={20}/></button>
  </div>
  {#if !semester}
    <p>Aktifkan semester di menu Semester untuk memakai agen.</p>
  {:else if board}
    <div class="head"><strong>Smart Priority</strong><small>Dihitung di perangkat</small></div>
    {#each tasks.slice(0,3) as task,i}
      <button class="plain pick" disabled={!!busy} onclick={()=>{dialog.close();openTask(task.id)}}>
        <span>{i+1}. {task.title}<small>{task.due_at===null?'Tanpa tenggat':dateText(local(task.due_at*1000))}{task.remaining_minutes!==null?' · Sisa '+duration(task.remaining_minutes):''}</small></span>
        <ArrowUpRight size={18}/>
      </button>
    {:else}<p>Belum ada tugas aktif.</p>{/each}
    {#if profile}
      <form onsubmit={ask}>
        <fieldset disabled={!!busy}>
          <label>Pertanyaan atau perintah
            <textarea maxlength="1000" rows="3" placeholder="Contoh: Ubah tenggat laporan linked list ke Jumat pukul 18.00" bind:value={question} required></textarea>
          </label>
          <div class="examples">
            {#each presets as preset}<button class="plain" type="button" onclick={()=>question=preset}>{preset}</button>{/each}
          </div>
          <details>
            <summary>Data yang dikirim</summary>
            <p>Tanggal semester, waktu kampus dan nama mata kuliah disertakan.</p>
            <label><input type="checkbox" bind:checked={includeTasks}/>Tugas aktif ({tasks.length})</label>
            <label><input type="checkbox" bind:checked={includeClasses}/>Jadwal dan ruang 7 hari ({week.length})</label>
            <label><input type="checkbox" bind:checked={includeNames}/>Nama dosen</label>
            <pre>{context}</pre>
          </details>
          <p>Dikirim ke <strong>{profile.provider} · {profile.model}</strong>. {profile.port?'Server lokal bisa meneruskan data ke cloud.':'Biaya cloud bisa berlaku.'} Setiap pertanyaan dikirim terpisah.</p>
          {#if context.length>14000}<p>Kurangi pilihan di Data yang dikirim agar muat.</p>{/if}
          <button type="submit" disabled={!question.trim()||context.length>14000}>Kirim ke agen</button>
        </fieldset>
      </form>
    {:else if !busy}
      <p>Hubungkan penyedia AI untuk bertanya tentang kuliah atau mengusulkan perubahan tugas. Smart Priority tetap bisa dipakai tanpa AI.</p>
      <button onclick={()=>{dialog.close();setup()}}>Atur AI</button>
    {/if}
  {/if}
  <div bind:this={output} aria-live="polite">
    {#if busy}<p>{busy}</p>{/if}
    {#if answer}<p class="answer">{answer}</p>{/if}
    {#if error}<p role="alert" class="error">{error}</p>{/if}
    {#if proposal}
      <strong>{proposal.id?'Usulan perubahan tenggat':'Usulan tugas baru'} · {proposal.title}</strong>
      <p>{new Map(courses).get(proposal.course)} · {proposal.due?dateText(proposal.due):'Tanpa tenggat'}</p>
      {#if !proposal.id && proposal.minutes}<p>Estimasi {duration(proposal.minutes)}</p>{/if}
      <p>Belum disimpan. Periksa isian sebelum menyetujui.</p>
      <div class="actions">
        <button class="quiet" onclick={()=>proposal=undefined}>Abaikan</button>
        <button onclick={()=>{dialog.close();review(proposal!)}}>Periksa isian</button>
      </div>
    {/if}
  </div>
</dialog>
<style>
  dialog {width:min(620px,95vw);overflow-wrap:anywhere}
  .head,.pick,.plain,.examples,details label {display:flex;align-items:center;gap:8px}
  .head,.pick {justify-content:space-between}
  .head:first-child {margin-bottom:14px}
  .plain {background:none;color:var(--ink);border:0;box-shadow:none;text-align:left;padding:7px 10px;min-width:44px}
  .plain:hover {background:var(--hover)}
  .pick {width:100%;border-bottom:1px solid var(--line);border-radius:0}
  .pick :global(svg) {flex:none}
  small {display:block;color:var(--soft);font-size:14px;font-weight:400}
  fieldset {gap:10px}
  .examples {flex-wrap:wrap;gap:0}
  .examples button {font-size:14px;font-weight:450;text-decoration:underline;text-underline-offset:4px;color:var(--soft);min-height:38px}
  summary,details label {cursor:pointer;line-height:2.6}
  pre {font-size:14px;line-height:1.5;font-family:inherit;max-height:180px;overflow:auto;white-space:pre-wrap;padding:12px;background:var(--panel)}
  p {font-size:15px;color:var(--soft);line-height:1.55;margin:10px 0}
  .answer {white-space:pre-wrap;color:var(--ink);font-size:16px;padding:14px 0;border-top:1px solid var(--line)}
</style>
