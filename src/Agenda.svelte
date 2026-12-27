<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import campus from './lib/campus.webp';
  import Complete from './lib/components/Complete.svelte';
  import { ChevronLeft, ChevronRight, MapPin, ArrowRight } from '@lucide/svelte';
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
    if(!valid(dest))return;
    selected=dest===today?'':dest;
    await tick();
    document.querySelector<HTMLButtonElement>('.day[aria-pressed=true],.weekday[aria-pressed=true]')?.focus();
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
    for (const d of new Set([...dates,...week]))for(const event of data?.events??[]){
      if(d>=event.starts_on&&d<=event.ends_on)add(d);
    }
    for (const t of timed) add(iso(due(t)));
    return map;
  });
  const valid=(date:string)=>date.length===10 && date>='0001-01-01';
  let monday=$derived(stamp(day)-((new Date(stamp(day)).getUTCDay()+6)%7)*dayMs);
  let week=$derived(weekdays.map((_,i)=>iso(monday+i*dayMs)));
  let pending=$state(false);
  let message=$state('');
  async function removeEvent(title:string,starts_on:string){
    if(!semester||pending||!window.confirm('Hapus '+title+' dari kalender? Jadwal kuliah tidak berubah.'))return;
    pending=true;
    try{
      const result=await academicData(semester.id,{action:'remove_event',title,starts_on});
      if('courses' in result)data=result;
    }catch(e){error=typeof e==='string'?e:'Kegiatan belum bisa dihapus.'}
    finally{pending=false}
  }
  async function complete(id:string,submitted:boolean){
    if(pending)return;
    pending=true;
    try{
      board=await invoke<Board>('task_data',{semesterId:semester?.id??null,change:{action:'set_submitted',id,submitted}});
      message=submitted?'Tugas ditandai sudah dikumpulkan.':'Tugas kembali ke daftar aktif.';
    } catch(e){message=typeof e==='string'?e:'Status belum bisa disimpan.'}
    finally{pending=false}
  }
  let sessions=$derived(meetings.filter(m=>m.day===day));
  let next=$derived(meetings.find(m=>m.day>today || (m.day===today && m.start>clock)));
  let active=$derived(timed.filter(t=>t.status!=='submitted'));
  // ponytail: batasi pratinjau per bagian, daftar lengkap tetap tersedia di Tugas.
  let groups=$derived(calendar || day!==today
    ? [{name:'Tenggat',items:timed.filter(t=>iso(due(t))===day)}]
    : [
      {name:'Terlambat',items:active.filter(t=>t.due_at!*1000<now)},
      {name:'Tenggat terdekat',items:active.filter(t=>t.due_at!*1000>=now)},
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
  {#if calendar}
    <div class="heading"><h1>Kalender</h1><button class="quiet" onclick={capture}>Impor kalender</button></div>
  {:else}
    <div class="mast">
      <img src={campus} alt=""/>
      <div>
        <h1>{day===today?'Hari ini':'Agenda'}</h1>
        <p aria-live="polite">{heading.format(stamp(day))}</p>
        {#if day!==today}<button class="text" onclick={()=>selected=''}>Ke hari ini</button>{/if}
      </div>
    </div>
    {#if semester || tasks.length}
      <div class="week" role="group" aria-label="Pilih hari">
        <button aria-label="Minggu sebelumnya" disabled={!valid(iso(stamp(day)-7*dayMs))} onclick={()=>selected=iso(stamp(day)-7*dayMs)}><ChevronLeft size={20}/></button>
        {#each week as d,i}
          <button class="weekday" disabled={!valid(d)} aria-label={heading.format(stamp(d))} aria-pressed={d===day} aria-current={d===today?'date':undefined}
            tabindex={d===day?0:-1} onkeydown={e=>arrow(e,d)} onclick={()=>selected=d===today?'':d}>
            {weekdays[i]} <span>{valid(d)?Number(d.slice(-2)):''}</span>
          </button>
        {/each}
        <button aria-label="Minggu berikutnya" disabled={!valid(iso(stamp(day)+7*dayMs))} onclick={()=>selected=iso(stamp(day)+7*dayMs)}><ChevronRight size={20}/></button>
      </div>
    {/if}
  {/if}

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
            <button class="quiet" onclick={capture}>Dibantu AI</button>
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
              aria-current={d===today?'date':undefined} aria-pressed={day===d} tabindex={day===d?0:-1} onkeydown={e=>arrow(e,d)} onclick={()=>selected=d===today?'':d}>
              {i+1}{#if counts.has(d)}<i></i>{/if}
            </button>
          {/each}
        </div>
        <div class="jump">
          <button class="quiet" onclick={()=>selected=''}>Ke hari ini</button>
          <input type="date" aria-label="Pilih tanggal agenda" min="0001-01-01" max="9999-12-31" value={day}
            onchange={e=>{if(e.currentTarget.validity.valid)selected=e.currentTarget.value}}/>
        </div>
        <p class="hint">Titik menandai kelas, kegiatan atau tenggat.</p>
      </section>
    {/if}
    <div class="agenda">
      {#if calendar || semester}
        <section>
          <div class="heading">
            <h2 aria-live="polite">{calendar?heading.format(stamp(day)):'Jadwal kuliah'}</h2>
            {#if zone}<span>{zone}</span>{/if}
          </div>
          {#each data?.events??[] as event}
            {#if event.starts_on<=day&&day<=event.ends_on}
              <div class="heading event">
                <div><strong>{event.title}</strong><small>{event.holiday?'Libur · ':''}{event.starts_on} – {event.ends_on}</small></div>
                {#if calendar}<button class="quiet" disabled={pending} onclick={()=>removeEvent(event.title,event.starts_on)}>Hapus kegiatan</button>{/if}
              </div>
            {/if}
          {/each}
          {#each sessions as m,i}
            <div class={{session:true,first:i===0,last:i===sessions.length-1}}>
              <div class="time" title={zone}>{m.start}<small>{m.end}</small></div>
              <div class="slot">
                <strong>{courses.get(m.course_id)}</strong>
                {#if m.kind!=='lecture'}<p>{kinds[m.kind]}</p>{/if}
                {#if m.day===today && m.start<=clock && clock<m.end}<b>Berlangsung</b>{/if}
                {#if faculty.get(m.course_id)}<p>{faculty.get(m.course_id)}</p>{/if}
                <p class="room"><MapPin size={15}/>{rooms.get(m.room_id??'')??'Ruang belum ditentukan'}</p>
              </div>
            </div>
          {:else}
            <p class="nothing">{calendar||day!==today?'Tidak ada kelas pada tanggal ini.':'Tidak ada kelas hari ini.'}</p>
          {/each}
          {#if !calendar && day===today && next && next.day>today}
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
                <div class="heading"><h2>{group.name}</h2><button class="text" aria-label={'Semua tugas · '+group.name} title="Semua tugas" onclick={()=>navigate('Tugas')}><ArrowRight size={23}/></button></div>
                {#each (calendar?group.items:group.items.slice(0,5)) as t (t.id)}
                  <div class="taskrow">
                  <Complete task={t} disabled={pending} change={complete}/>
                  <button class="task" onclick={()=>openTask(t.id)}>
                    <span><strong>{t.title}</strong><small>{courses.get(t.course_id??'')??states[t.status]}</small></span>
                    {#if t.due_at!==null}
                      <span class="deadline">{iso(due(t))===today?'Hari ini':iso(due(t))===iso(stamp(today)+dayMs)?'Besok':short.format(due(t))}<small>{dueTime(t)}</small>
                        {#if calendar && t.status!=='submitted' && t.due_at*1000<now}<small>Terlambat</small>{/if}
                      </span>
                    {/if}
                  </button>
                  </div>
                {:else}
                  <p class="nothing">{calendar||day!==today?'Tidak ada tenggat pada tanggal ini.':'Belum ada tenggat berikutnya.'}</p>
                {/each}
                {#if !calendar && group.items.length>5}<p class="hint">Menampilkan 5 dari {group.items.length} tugas.</p>{/if}
              </section>
            {/if}
          {/each}
          <p class="feedback" role="status">{message}</p>
        </div>
      {/if}
    </div>
  </div>
{/if}
<style>
  .event {flex-wrap:wrap;padding:12px 0;border-bottom:1px solid var(--line);overflow-wrap:anywhere}
  .event small {display:block}
  .heading,.bar-month,.jump,.task {display:flex;align-items:center;gap:12px}
  .heading,.jump,.task {justify-content:space-between}
  .agenda,.task-groups,.month,section,.task>span {min-width:0;overflow-wrap:anywhere}

  .meta,.hint,.nothing,.session p,small,.heading>span,.next span {color:var(--soft);line-height:1.55;font-size:15px}

  .welcome {display:grid;border-radius:16px;background:var(--panel);overflow:hidden;align-items:center;margin-top:32px}
  .welcome>div:first-child {padding:28px}
  .guide-head {display:flex;align-items:center;justify-content:space-between;gap:8px;margin-top:-10px;flex-wrap:wrap}
  .guide-head .meta {font-size:14px}
  .welcome h2 {margin-top:6px}
  .welcome .intro {margin:10px 0 16px}
  .welcome .hint {margin-top:14px;font-size:14px}
  .welcome .controls {justify-content:flex-start}

  .layoutAgenda {margin-top:32px}
  .agenda,.calendar {display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:clamp(30px,5vw,72px);align-items:start}
  .calendar {grid-template-columns:minmax(0,1.15fr) minmax(0,1fr)}
  .calendar .agenda {grid-template-columns:1fr;gap:28px}
  .heading,.bar-month {min-height:46px}
  .heading h2,.bar-month h2 {font-size:clamp(25px,2.6vw,36px)}
  .heading>span {font-variant-numeric:tabular-nums}
  .nothing {margin:18px 0}
  button.text,button.task,button.next,button.day {color:var(--ink);background:none;box-shadow:none;border:0;font-weight:400}
  button.text {padding:6px 0;font-size:15px;color:var(--highlight);flex-shrink:0}
  button.text:hover {text-decoration:underline}

  .session {display:grid;grid-template-columns:64px minmax(0,1fr);gap:18px;padding-top:20px}
  .slot {position:relative;padding-left:24px;min-width:0}
  .slot::before,.slot::after {content:'';position:absolute;left:0;top:8px}
  .slot::before {bottom:-30px;width:1px;background:var(--border)}
  .last .slot::before {bottom:0}
  .slot::after {left:-6px;width:10px;height:10px;border-radius:50%;border:1.5px solid var(--ink);background:var(--bg)}
  .first .slot::after {background:var(--ink)}
  .room {display:flex;gap:6px;align-items:center}
  .room :global(svg) {flex:none}
  .time {font-weight:600;padding-top:2px}
  small {font-weight:400}
  .taskrow {display:flex;align-items:center;border-bottom:1px solid var(--line);margin-left:-10px}
  .heading .text {width:44px;display:grid;place-items:center}
  .heading .text:hover {background:var(--hover)}
  .time,.deadline {font-variant-numeric:tabular-nums}
  .time {font-size:19px;line-height:1.25}
  small {display:block;margin-top:4px}
  strong {display:block;font-size:17px;font-weight:600;line-height:1.4}
  b {color:var(--highlight)}
  .session strong {font-size:19px;margin:0 0 3px}
  button.next {background:var(--panel);width:100%;text-align:left;display:grid;gap:6px;padding:18px;margin-top:18px;overflow-wrap:anywhere}
  .task-groups section+section {margin-top:30px}
  button.task {width:100%;text-align:left;padding:14px 5px;min-width:0;border-radius:0}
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
  @media(max-width:760px){
    .agenda,.calendar {grid-template-columns:minmax(0,1fr);gap:30px}

    .welcome {display:block}
  }
  @media(max-width:540px) {

    .layoutAgenda {margin-top:22px}
    .welcome>div:first-child {padding:20px}
    .grid {column-gap:1px}
    .jump {gap:6px;flex-wrap:wrap}
    .jump button {padding-inline:9px}
    .deadline {font-size:14px}
    .session {gap:10px}
  }
  .mast {position:relative;margin-top:calc(-1 * clamp(26px,4vh,46px));min-height:clamp(178px,min(21vw,31vh),296px);display:flex;align-items:center;isolation:isolate;background:var(--bg);padding:16px 0}
  .mast img {position:absolute;right:0;top:5%;width:69%;height:90%;object-fit:cover;object-position:50% 60%;mix-blend-mode:screen;mask-image:linear-gradient(90deg,transparent,black 16%,black 94%,transparent);z-index:-1;opacity:.85;filter:sepia(.27)}
  :global([data-mode=light]) .mast img {filter:invert(1) sepia(.15);mix-blend-mode:multiply}
  :global([data-campus=off]) .mast img {display:none}
  :global([data-campus=off]) .mast {min-height:148px}
  .mast h1 {font-size:clamp(52px,6.55vw,98px);font-weight:580;line-height:1}
  .mast p {font-size:clamp(17px,1.75vw,24px);color:var(--soft)}
  .week {display:grid;grid-template-columns:40px repeat(7,minmax(0,1fr)) 40px;align-items:center;padding:9px 0;border-block:1px solid var(--line)}
  .week button {background:none;color:var(--soft);border:none;padding:6px 0;display:flex;align-items:center;justify-content:center;gap:5px;font-weight:450;min-height:42px}
  .week button:hover {box-shadow:none;background:var(--hover)}
  .weekday {width:90%;max-width:100px;justify-self:center;font-variant-numeric:tabular-nums}
  .week [aria-pressed=true] {background:var(--accent);color:var(--on-accent);font-weight:650}
  @media(max-width:760px){
    .mast {min-height:148px}
    .mast img {width:57%;mask-image:linear-gradient(90deg,transparent,black 34%,black 96%,transparent)}
    .mast h1 {font-size:clamp(42px,10vw,56px)}
    .mast p {font-size:14px;max-width:44vw}
    .week {grid-template-columns:24px repeat(7,minmax(0,1fr)) 24px}
    .week button {flex-direction:column;gap:2px;font-size:13px}
    .weekday span {font-size:16px}
    .session {grid-template-columns:54px minmax(0,1fr)}
    .slot {padding-left:18px}
    .layoutAgenda {margin-top:16px}
    .session strong {font-size:17px}
    .time {font-size:16px}
  }
  @media(max-width:380px){.mast img {width:50%}.mast p {max-width:19ch}.weekday {width:100%}}
</style>
