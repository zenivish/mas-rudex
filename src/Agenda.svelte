<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Campus from './lib/components/Campus.svelte';
  import { academicData,kinds,type AcademicData } from './lib/api/academics';
  import { states,type TaskSummary,type Board } from './lib/api/tasks';
  import { zones,type Semester } from './lib/api/semesters';

  let {capture,semester,calendar,navigate,openTask,openData,hasSemesters,guideHidden=$bindable(),selected=$bindable()}:{
    capture:()=>void;semester?:Semester;calendar:boolean;selected:string;
    navigate:(page:'Semester'|'Jadwal'|'Tugas'|'Mata kuliah'|'Kalender')=>void;
    openTask:(id:string)=>void;
    openData:()=>void;
    hasSemesters:boolean;guideHidden:boolean;
  }=$props();
  let board=$state.raw<Board>();
  let data=$state.raw<AcademicData>();
  let error=$state('');
  let now=$state(Date.now());
  const dayMs=86400000;
  const iso=(ms:number)=>new Date(ms).toISOString().slice(0,10);
  const stamp=(date:string)=>Date.parse(date+'T00:00:00Z');
  const fmt=(options:Intl.DateTimeFormatOptions)=>new Intl.DateTimeFormat('id-ID',{...options,timeZone:'UTC'});
  const heading=fmt({weekday:'long',day:'numeric',month:'long',year:'numeric'});
  const monthName=fmt({month:'long',year:'numeric'});
  const short=fmt({day:'numeric',month:'short'});
  const weekdays=['Sen','Sel','Rab','Kam','Jum','Sab','Min'];
  const pad=(n:number)=>String(n).padStart(2,'0');
  let offset=$derived((board?.offset_seconds??0)*1000);
  let zone=$derived(semester?zones[semester.time_zone]:'');
  let today=$derived(semester?iso(now+offset):iso(now-new Date(now).getTimezoneOffset()*60000));
  let clock=$derived(new Date(now+offset).toISOString().slice(11,16));
  let day=$derived(selected||today);
  let month=$derived(day.slice(0,7)+'-01');
  const shiftMonth=(n:number)=>{
    const date=new Date(stamp(month));
    date.setUTCMonth(date.getUTCMonth()+n);
    if(date.getUTCFullYear()>=1 && date.getUTCFullYear()<=9999) selected=iso(date.getTime());
  };
  async function arrow(event:KeyboardEvent,date:string) {
    const move:Record<string,number>={ArrowUp:-7,ArrowDown:7,ArrowLeft:-1,ArrowRight:1};
    const n=move[event.key];
    if(!n || event.altKey || event.ctrlKey || event.metaKey)return;
    event.preventDefault();
    const dest=iso(stamp(date)+n*dayMs);
    if (dest.length!==10 || dest<'0001-01-01') return;
    selected=dest;
    await tick();
    document.querySelector<HTMLButtonElement>('.day[aria-pressed=true]')?.focus();
  }
  let first=$derived((new Date(stamp(month)).getUTCDay()+6)%7);
  let total=$derived.by(()=>{
    const last=new Date(stamp(month));
    last.setUTCMonth(last.getUTCMonth()+1,0);
    return last.getUTCDate();
  });
  let dates=$derived(Array.from({length:total},(_,i)=>month.slice(0,8)+pad(i+1)));
  let courses=$derived(new Map(board?.courses));
  let faculty=$derived(new Map(data?.courses.map(c=>[c.id,data?.lecturers.filter(l=>c.lecturer_ids.includes(l.id)).map(l=>l.name).join(', ')])));
  let rooms=$derived(new Map(data?.rooms.map(r=>[r.id,[r.name,r.building].filter(Boolean).join(' · ')])));
  let meetings=$derived(data?.meetings.filter(m=>!m.cancelled)??[]);
  let tasks=$derived(board?.tasks??[]);
  let timed=$derived(tasks.filter(t=>t.status!=='draft' && t.due_at!==null));
  const due=(t:TaskSummary)=>t.due_at!*1000+offset;
  const dueTime=(t:TaskSummary)=>new Date(due(t)).toISOString().slice(11,16);
  let counts=$derived.by(()=>{
    const map=new Map<string,number>();
    const add=(key:string)=>map.set(key,(map.get(key)||0)+1);
    for (const m of meetings) add(m.day);
    for (const t of timed) add(iso(due(t)));
    return map;
  });
  let visibleDay=$derived(calendar?day:today);
  let sessions=$derived(meetings.filter(m=>m.day===visibleDay));
  let next=$derived(meetings.find(m=>m.day>today || (m.day===today && m.start>clock)));
  let active=$derived(timed.filter(t=>t.status!=='submitted'));
  // ponytail: batasi pratinjau per bagian, daftar lengkap tetap tersedia di Tugas.
  let groups=$derived(calendar
    ? [{name:'Tenggat',items:timed.filter(t=>iso(due(t))===day)}]
    : [
      {name:'Terlambat',items:active.filter(t=>t.due_at!*1000<now)},
      {name:'Tenggat 7 hari ke depan',items:active.filter(t=>t.due_at!*1000>=now && t.due_at!*1000<=now+7*dayMs)},
      {name:'Draf',items:tasks.filter(t=>t.status==='draft')}
    ]);
  let step=$derived(!semester?1:!courses.size?2:!meetings.length?3:0);
  async function load() {
    error='';
    try {
      const result=await invoke<Board>('task_data',{semesterId:semester?.id??null,change:null});
      if(semester) {
        const classes=await academicData(semester.id);
        if ('conflicts' in classes) throw 'Jadwal belum bisa dibuka.';
        data=classes;
      }
      board=result;
    } catch(e){error=typeof e==='string'?e:'Agenda belum bisa dibuka.';}
  }
  onMount(()=>{
    void load();
    const refresh=()=>{if(!document.hidden)now=Date.now()};
    const timer=setInterval(refresh,15000);
    document.addEventListener('visibilitychange',refresh);
    return ()=>{clearInterval(timer);document.removeEventListener('visibilitychange',refresh)};
  });
</script>

{#if error}
  <p class="error" role="alert">{error}</p><button class="quiet go" onclick={load}>Coba lagi</button>
{:else if !board}
  <p role="status">Membuka agenda…</p>
{:else}
  <div class="head">
    <div>
      <p class="meta">{calendar ? (semester?.label??'Agenda kuliah') : heading.format(stamp(today))}{zone?' · '+zone:''}</p>
      <h1>{calendar?'Kalender':'Hari ini'}</h1>
    </div>
    <div class="capture-actions">
      <button class="quiet" onclick={capture}>Dibantu AI</button>
      <button class="add" aria-keyshortcuts="Control+n" title="Catat tugas (Ctrl + N)" onclick={()=>openTask('new')}>
      <svg width="18" height="18" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M10 2v16M2 10h16"/></svg>Catat tugas
    </button>
    </div>
  </div>

  {#if !calendar && !semester && hasSemesters}
    <p class="intro">Belum ada semester aktif. Aktifkan semester dari daftar atau buat semester baru.</p>
    <button class="quiet go" onclick={()=>navigate('Semester')}>Pilih semester</button>
  {:else if !calendar && step && guideHidden}
    <button class="text go" onclick={()=>guideHidden=false}>Tampilkan panduan awal →</button>
  {:else if !calendar && step}
    <section class="welcome" aria-labelledby="guide">
      <div>
        <div class="guide-head">
          <p class="meta">Panduan awal · Langkah {step} dari 3</p>
          <button class="text" aria-label="Sembunyikan panduan" onclick={()=>guideHidden=true}>Lewati</button>
        </div>
        <h2 id="guide">{step===1?'Mulai dari jadwal kuliah':step===2?'Tambahkan mata kuliah':'Jadwalkan pertemuan pertama'}</h2>
        {#if step===1}
          <p class="intro">Pilih tanggal semester dan zona waktu kampus. Setelah itu, tambahkan mata kuliah dan jadwal pertama.</p>
          <div class="controls">
            <button class="quiet" onclick={()=>navigate('Semester')}>Buat semester</button>
            <button class="text" onclick={openData}>Punya cadangan?</button>
          </div>
        {:else if step===2}
          <p class="intro">Isi nama kelas yang kamu ambil semester ini. Nama dosen dan ruangan bisa menyusul.</p>
          <button class="quiet" onclick={()=>navigate('Mata kuliah')}>Buka mata kuliah</button>
        {:else}
          <p class="intro">Pilih kelas, tanggal, dan jam kuliah. Kalau jadwalnya rutin, centang “Ulangi setiap minggu”.</p>
          <button class="quiet" onclick={()=>navigate('Jadwal')}>Buka jadwal</button>
        {/if}
        <p class="hint">Tekan Ctrl + N untuk mencatat tugas.</p>
      </div>
      <div class="campus"><Campus/></div>
    </section>
  {/if}
  <div class={{layoutAgenda:true,calendar}}>
    {#if calendar}
      <section class="month" aria-label="Pilih tanggal">
        <div class="bar-month">
          <h2 aria-live="polite">{monthName.format(stamp(month))}</h2>
          <button class="quiet" aria-label="Bulan sebelumnya" onclick={()=>shiftMonth(-1)}>‹</button>
          <button class="quiet" aria-label="Bulan berikutnya" onclick={()=>shiftMonth(1)}>›</button>
        </div>
        <div class="grid">
          {#each weekdays as w}<span>{w}</span>{/each}
          {#each Array(first) as _}<span aria-hidden="true"></span>{/each}
          {#each dates as d,i}
            <button class="day" aria-label={heading.format(stamp(d))+' · '+(counts.get(d)??0)+' agenda'}
              aria-current={d===today?'date':undefined} aria-pressed={day===d} tabindex={day===d?0:-1} onkeydown={e=>arrow(e,d)} onclick={()=>selected=d}>
              {i+1}{#if counts.has(d)}<i></i>{/if}
            </button>
          {/each}
        </div>
        <div class="jump">
          <button class="quiet" onclick={()=>selected=''}>Ke hari ini</button>
          <input type="date" aria-label="Pilih tanggal agenda" min="0001-01-01" max="9999-12-31" value={day}
            onchange={e=>{if(e.currentTarget.validity.valid)selected=e.currentTarget.value}}/>
        </div>
        <p class="hint">Titik menandai hari dengan kelas atau tenggat.</p>
      </section>
    {/if}
    <div class="agenda">
      {#if calendar || semester}
        <section>
          <div class="heading">
            <h2 aria-live="polite">{calendar?heading.format(stamp(day)):'Jadwal kuliah'}</h2>
            {#if !calendar}<button class="text" onclick={()=>{selected='';navigate('Kalender')}}>Kalender <span aria-hidden="true">→</span></button>{/if}
          </div>
          {#each sessions as m}
            <div class="session">
              <div class="time">{m.start}<small>{m.end}</small></div>
              <div>
                <div class="meta">{kinds[m.kind]}{#if m.day===today && m.start<=clock && clock<m.end}<b>&nbsp;· Berlangsung</b>{:else if next===m}<b>&nbsp;· Berikutnya</b>{/if}</div>
                <strong>{courses.get(m.course_id)}</strong>
                <p>{rooms.get(m.room_id??'')??'Ruang belum ditentukan'}</p>
                {#if faculty.get(m.course_id)}<p>{faculty.get(m.course_id)}</p>{/if}
              </div>
            </div>
          {:else}
            <p class="nothing">{calendar?'Tidak ada kelas pada tanggal ini.':'Tidak ada kelas hari ini.'}</p>
          {/each}
          {#if !calendar && next && next.day>today}
            <button class="next" onclick={()=>{selected=next!.day;navigate('Kalender')}}>
              <span>Kelas berikutnya · {short.format(stamp(next.day))}, {next.start}</span>
              <strong>{courses.get(next.course_id)}</strong>
              <span>{[rooms.get(next.room_id??'')??'Ruang belum ditentukan',faculty.get(next.course_id)].filter(Boolean).join(' · ')}</span>
            </button>
          {:else if !calendar && !next && !sessions.length}
            <button class="quiet" onclick={()=>navigate(courses.size?'Jadwal':'Mata kuliah')}>{courses.size?'Atur jadwal':'Atur mata kuliah'}</button>
          {/if}
          {#if calendar && !semester}<button class="quiet" onclick={()=>navigate('Semester')}>Buat semester</button>{/if}
        </section>
      {/if}
      {#if semester || tasks.length || calendar}
        <div class="task-groups">
          {#each groups as group}
            {#if group.items.length || calendar || group.name.startsWith('Tenggat')}
              <section>
                <div class="heading"><h2>{group.name}</h2><span>{group.items.length}</span></div>
                {#each (calendar?group.items:group.items.slice(0,5)) as t (t.id)}
                  <button class="task" onclick={()=>openTask(t.id)}>
                    <span><strong>{t.title}</strong><small>{[courses.get(t.course_id??''),states[t.status]].filter(Boolean).join(' · ')}</small></span>
                    {#if t.due_at!==null}
                      <span class="deadline">{!calendar?short.format(due(t))+' · ':''}{dueTime(t)}
                        {#if calendar && t.status!=='submitted' && t.due_at*1000<now}<small>Terlambat</small>{/if}
                      </span>
                    {/if}
                  </button>
                {:else}
                  <p class="nothing">{calendar?'Tidak ada tenggat pada tanggal ini.':'Belum ada tugas yang jatuh tempo dalam tujuh hari.'}</p>
                {/each}
                {#if !calendar && group.items.length>5}<p class="hint">Menampilkan 5 dari {group.items.length} tugas.</p>{/if}
              </section>
            {/if}
          {/each}
          <button class="text" onclick={()=>navigate('Tugas')}>Semua tugas <span aria-hidden="true">→</span></button>
        </div>
      {/if}
    </div>
  </div>
{/if}
<style>
  .head,.heading,.add,.bar-month,.jump,.task {display:flex;align-items:center;gap:12px}
  .head,.heading,.jump,.task {justify-content:space-between}
  .head>div,.agenda,.task-groups,.month,section,.task>span {min-width:0;overflow-wrap:anywhere}
  .add {flex-shrink:0;gap:8px}
  .meta,.hint,.nothing,.session p,small,.heading>span,.next span {color:var(--soft);line-height:1.55;font-size:15px}
  .head .meta {margin-bottom:8px}
  .welcome {display:grid;grid-template-columns:1fr 45%;border-radius:16px;background:var(--panel);overflow:hidden;align-items:center;margin-top:32px}
  .welcome>div:first-child {padding:28px}
  .guide-head {display:flex;align-items:center;justify-content:space-between;gap:8px;margin-top:-10px;flex-wrap:wrap}
  .guide-head .meta {font-size:14px}
  .welcome h2 {margin-top:6px}
  .welcome .intro {margin:10px 0 16px}
  .welcome .hint {margin-top:14px;font-size:14px}
  .welcome .controls {justify-content:flex-start}
  .campus {align-self:end}
  .layoutAgenda {margin-top:32px}
  .agenda,.calendar {display:grid;grid-template-columns:minmax(0,.9fr) minmax(0,1.1fr);gap:clamp(30px,5vw,72px);align-items:start}
  .calendar {grid-template-columns:minmax(0,1.15fr) minmax(0,1fr)}
  .calendar .agenda {grid-template-columns:1fr;gap:28px}
  .heading,.bar-month {min-height:52px;border-bottom:1px solid var(--line);padding-bottom:10px}
  .heading h2,.bar-month h2 {font-size:clamp(23px,2.3vw,29px)}
  .heading>span {font-variant-numeric:tabular-nums}
  .nothing {margin:18px 0}
  button.text,button.task,button.next,button.day {color:var(--ink);background:none;box-shadow:none;border:0;font-weight:400}
  button.text {padding:6px 0;font-size:15px;color:var(--highlight);flex-shrink:0}
  button.text:hover {text-decoration:underline}
  .task-groups .text {margin-top:10px}
  .session {display:grid;grid-template-columns:66px minmax(0,1fr);gap:18px;border-bottom:1px solid var(--line);padding:22px 0}
  .time,.deadline {font-variant-numeric:tabular-nums}
  .time {font-size:19px;line-height:1.25}
  small {display:block;margin-top:4px}
  strong {display:block;font-size:17px;font-weight:600;line-height:1.4}
  b {color:var(--highlight)}
  .session strong {font-size:20px;margin:4px 0}
  button.next {background:var(--panel);width:100%;text-align:left;display:grid;gap:6px;padding:18px;margin-top:18px;overflow-wrap:anywhere}
  .task-groups section+section {margin-top:30px}
  button.task {width:100%;text-align:left;padding:18px 0;border-bottom:1px solid var(--line);border-radius:0}
  .deadline {font-size:15px;text-align:right;flex-shrink:0}
  button.task:hover,button.day:hover,button.next:hover {background:var(--hover)}
  .bar-month h2 {flex:1}
  .bar-month button {width:46px;padding:0;font-size:23px}
  .grid {display:grid;grid-template-columns:repeat(7,minmax(0,1fr));gap:6px 4px;text-align:center}
  .grid>span {color:var(--soft);font-size:14px;padding-top:15px;padding-bottom:6px}
  button.day {position:relative;min-height:48px;padding:6px 0 10px;font-variant-numeric:tabular-nums}
  button.day[aria-current] {box-shadow:inset 0 0 0 1px var(--highlight)}
  button.day[aria-pressed=true] {background:var(--accent);color:var(--on-accent);font-weight:700}
  i {position:absolute;width:5px;height:5px;bottom:6px;left:calc(50% - 2.5px);border-radius:50%;background:currentColor}
  .jump {margin-top:16px;border-top:1px solid var(--line);padding-top:16px}
  .jump input {width:auto;max-width:60%}
  .hint {margin-top:14px}
  @media(min-width:861px) and (max-height:800px){
    .layoutAgenda {margin-top:22px}
    .session,button.task {padding-block:14px}
    .task-groups section+section {margin-top:18px}
    .grid {row-gap:2px}
    button.day {min-height:44px}
  }
  @media(max-width:860px){
    .agenda,.calendar {grid-template-columns:minmax(0,1fr);gap:30px}
    .campus {display:none}
    .welcome {display:block}
  }
  @media(max-width:540px) {
    .head {align-items:start;flex-direction:column}
    .layoutAgenda {margin-top:22px}
    .welcome>div:first-child {padding:20px}
    .grid {column-gap:1px}
    .jump {gap:6px;flex-wrap:wrap}
    .jump button {padding-inline:9px}
    .deadline {font-size:14px}
    .session {gap:10px}
  }
</style>
