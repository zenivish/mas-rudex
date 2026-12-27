<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import campus from './lib/campus.webp';
  import Complete from './lib/components/Complete.svelte';
  import { ChevronLeft, ChevronRight, MapPin, ArrowRight } from '@lucide/svelte';
  import { dayMs,stamp,iso,mondayOf,semesterInfo,loadDashboard,exam } from './lib/agenda';
  import DashboardSettings from './lib/components/DashboardSettings.svelte';
  import EventEditor from './lib/components/EventEditor.svelte';
  import { academicData,kinds,type AcademicData,type AcademicEvent,type Meeting } from './lib/api/academics';
  import { states,type TaskSummary,type Board } from './lib/api/tasks';
  import { zones,type Semester } from './lib/api/semesters';

  let {capture,semester,calendar,navigate,openTask,openData,hasSemesters,guideHidden=$bindable(),selected=$bindable()}:{
    capture:()=>void;semester?:Semester;calendar:boolean;selected:string;
    navigate:(page:'Semester'|'Jadwal'|'Tugas'|'Mata kuliah'|'Kalender')=>void;
    openTask:(id:string)=>void;
    openData:()=>void;
    hasSemesters:boolean;guideHidden:boolean;
  }=$props();
  type AgendaBoard = Pick<Board,'tasks'|'offset_seconds'>;
  let board=$state.raw<AgendaBoard>();
  let data=$state.raw<AcademicData>();
  let error=$state('');
  let now=$state(Date.now());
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
  let courses=$derived(new Map(data?.courses.map(c=>[c.id,c.section===null?c.name:c.name+' · '+c.section])));
  let faculty=$derived(new Map(data?.courses.map(c=>[c.id,data?.lecturers.filter(l=>c.lecturer_ids.includes(l.id)).map(l=>l.name).join(', ')])));
  let rooms=$derived(new Map(data?.rooms.map(r=>[r.id,[r.name,r.building].filter(Boolean).join(' · ')])));
  let meetings=$derived(data?.meetings.filter(m=>!m.cancelled)??[]);
  let tasks=$derived(board?.tasks??[]);
  let timed=$derived(tasks.filter(t=>t.status!=='draft' && t.due_at!==null));
  const due=(t:TaskSummary)=>t.due_at!*1000+offset;
  const dueTime=(t:TaskSummary)=>new Date(due(t)).toISOString().slice(11,16);
  let visible=$state(loadDashboard());
  let info=$derived(semester?semesterInfo(day,semester):null);
  let editor=$state<EventEditor>()!;
  const filters={holiday:'Libur',UTS:'UTS',UAS:'UAS',lecture:'Kuliah',task:'Tugas',event:'Kegiatan'};
  type Filter=keyof typeof filters;
  let hidden=$state<Filter[]>([]);
  const show=(id:Filter)=>!calendar||!hidden.includes(id);
  const category=(e:AcademicEvent):Filter=>e.holiday?'holiday':exam(e.title)||'event';
  const meetingKind=(m:Meeting):Filter=>m.kind==='midterm'?'UTS':m.kind==='final'?'UAS':'lecture';
  let events=$derived((data?.events??[]).filter(e=>show(category(e))));
  let selectedEvents=$derived(events.filter(e=>e.starts_on<=day && day<=e.ends_on));
  let upcoming=$derived(events.filter(e=>e.ends_on>=day && stamp(e.starts_on)<=stamp(day)+7*dayMs));
  let exams=$derived([
    ...events.filter(e=>!e.holiday && exam(e.title)),
    ...meetings.filter(m=>m.kind==='midterm'||m.kind==='final').map(m=>({
      title:kinds[m.kind]+' · '+courses.get(m.course_id),starts_on:m.day,ends_on:m.day
    }))
  ].filter(e=>e.ends_on>=day).sort((a,b)=>a.starts_on.localeCompare(b.starts_on)));
  let marks=$derived.by(()=>{
    const map=new Map<string,Set<Filter>>();
    function mark(d:string,id:Filter){
      if(!show(id))return;
      if(!map.has(d))map.set(d,new Set());
      map.get(d)!.add(id);
    }
    for(const m of meetings)mark(m.day,meetingKind(m));
    for(const t of timed)mark(iso(due(t)),'task');
    for(const d of new Set([...dates,...week]))for(const event of events){
      if(d>=event.starts_on && d<=event.ends_on)mark(d,category(event));
    }
    return map;
  });
  const describe=(d:string)=>[heading.format(stamp(d)),...Array.from(marks.get(d)??[],id=>filters[id])].join(' · ');
  function go(date:string){
    selected=date===today?'':date;
    navigate('Kalender');
  }
  const valid=(date:string)=>date.length===10 && date>='0001-01-01';
  let monday=$derived(mondayOf(day));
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
  let sessions=$derived(meetings.filter(m=>m.day===day && show(meetingKind(m))));
  let next=$derived(day<today?undefined:meetings.find(m=>m.day>=day && (m.day>today || m.end>clock)));
  const minutes=(time:string)=>Math.ceil((Date.parse(today+'T'+time+':00Z')-now-offset)/60000);
  let active=$derived(timed.filter(t=>t.status!=='submitted'));
  let dueDay=$derived(timed.filter(t=>iso(due(t))===day));
  let late=$derived(active.filter(t=>t.due_at!*1000<now));
  let deadlines=$derived(active.filter(t=>t.due_at!*1000>=now));
  let drafts=$derived(tasks.filter(t=>t.status==='draft'));
  let step=$derived(!semester?1:!courses.size?2:!meetings.length?3:0);
  async function load() {
    error='';
    try {
      const {academic,...result}=await invoke<AgendaBoard & {academic:AcademicData|null}>('agenda_data',{semesterId:semester?.id??null});
      data=academic??undefined;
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

{#snippet dots(d:string)}
  <span class="markers" aria-hidden="true">
    {#each marks.get(d)??[] as tag}
      {#if tag!=='UTS' && tag!=='UAS'}<i class={tag}></i>{/if}
    {/each}
  </span>
{/snippet}

{#snippet weekStrip()}
      <div class="wide week" role="group" aria-label="Pilih hari">
        <button aria-label="Minggu sebelumnya" disabled={!valid(iso(stamp(day)-7*dayMs))} onclick={()=>selected=iso(stamp(day)-7*dayMs)}><ChevronLeft size={20}/></button>
        {#each week as d,i}
          <button class={{weekday:true,holiday:marks.get(d)?.has("holiday"),midterm:marks.get(d)?.has("UTS"),final:marks.get(d)?.has("UAS")}} disabled={!valid(d)} aria-label={valid(d)?describe(d):''} aria-pressed={d===day} aria-current={d===today?'date':undefined}
            tabindex={d===day?0:-1} onkeydown={e=>arrow(e,d)} onclick={()=>selected=d===today?'':d}>
            {weekdays[i]} <span>{valid(d)?Number(d.slice(-2)):''}</span>{@render dots(d)}
          </button>
        {/each}
        <button aria-label="Minggu berikutnya" disabled={!valid(iso(stamp(day)+7*dayMs))} onclick={()=>selected=iso(stamp(day)+7*dayMs)}><ChevronRight size={20}/></button>
      </div>
{/snippet}

{#snippet schedule()}
        <section>
          <div class="heading">
            <h2 aria-live="polite">{calendar?heading.format(stamp(day)):'Jadwal kuliah'}</h2>
            {#if zone}<span>{zone}</span>{/if}
          </div>
          {#if calendar && info}<p class="meta">{info.title}</p>{/if}
          {#each selectedEvents as event}
            {#if calendar}
              <div class="heading event">
                <div><strong>{event.title}</strong><small>{event.holiday?'Libur · ':''}{short.format(stamp(event.starts_on))}{event.starts_on!==event.ends_on?' – '+short.format(stamp(event.ends_on)):''}</small></div>
                {#if calendar}<button class="quiet" disabled={pending} onclick={()=>editor.open(day,event)}>Edit</button><button class="quiet" aria-label={'Hapus kegiatan '+event.title} disabled={pending} onclick={()=>removeEvent(event.title,event.starts_on)}>Hapus</button>{/if}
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

          {#if calendar && !semester}<button class="quiet" onclick={()=>navigate('Semester')}>Buat semester</button>{/if}
        </section>
{/snippet}

{#snippet taskList(name:string,items:TaskSummary[])}
              <section>
                <div class="heading"><h2>{name}</h2><button class="text" aria-label={'Semua tugas · '+name} title="Semua tugas" onclick={()=>navigate('Tugas')}><ArrowRight size={23}/></button></div>
                {#each (calendar?items:items.slice(0,5)) as t (t.id)}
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
                {#if !calendar && items.length>5}<p class="hint">Menampilkan 5 dari {items.length} tugas.</p>{/if}
              </section>
{/snippet}

{#if error}
  <p class="error" role="alert">{error}</p><button class="quiet go" onclick={load}>Coba lagi</button>
{:else if !board}
  <p role="status">Membuka agenda…</p>
{:else}
  {#if calendar}
    <div class="heading top"><h1>Kalender</h1>
      <button class="quiet" onclick={capture}>Impor kalender</button>
      {#if semester}
        <button onclick={()=>editor.open(day)}>Tambah kegiatan</button>
        <EventEditor bind:this={editor} {semester} saved={(result,date)=>{data=result;selected=date}}/>
      {/if}
    </div>
  {:else}
    <div class="mast">
      <img src={campus} alt=""/>
      <div>
        <div class="title"><h1>{day===today?'Hari ini':'Agenda'}</h1><DashboardSettings bind:visible/></div>
        <p aria-live="polite">{heading.format(stamp(day))}</p>
        {#if day!==today}<button class="text" onclick={()=>selected=''}>Ke hari ini</button>{/if}
      </div>
    </div>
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
  {#if calendar}
    <div class="layoutAgenda calendar">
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
            {const tags=$derived(marks.get(d))}
            {const band=$derived(tags?.has('UTS')?'UTS':tags?.has('UAS')?'UAS':null)}
            <button class={{day:true,holiday:tags?.has('holiday'),sunday:(i+first)%7===6,
              midterm:band==='UTS',final:band==='UAS',
              joinLeft:band && (i+first)%7 && marks.get(dates[i-1])?.has(band),
              joinRight:band && (i+first)%7!==6 && marks.get(dates[i+1])?.has(band)}} aria-label={describe(d)} title={describe(d)}
              aria-current={d===today?'date':undefined} aria-pressed={day===d} tabindex={day===d?0:-1} onkeydown={e=>arrow(e,d)} onclick={()=>selected=d===today?'':d}>
              <span>{i+1}</span>{@render dots(d)}
              {#if band && ((i+first)%7===0 || !marks.get(dates[i-1])?.has(band))}<small>{band}</small>{/if}
            </button>
          {/each}
        </div>
        <div class="jump">
          <button class="quiet" onclick={()=>selected=''}>Ke hari ini</button>
          <input type="date" aria-label="Pilih tanggal agenda" min="0001-01-01" max="9999-12-31" value={day}
            onchange={e=>{if(e.currentTarget.validity.valid)selected=e.currentTarget.value}}/>
        </div>
        <div class="filters" role="group" aria-label="Filter kalender">
          {#each Object.keys(filters) as key}
            {const id=$derived(key as Filter)}
            <button class="quiet" aria-pressed={show(id)} onclick={()=>hidden=show(id)?[...hidden,id]:hidden.filter(v=>v!==id)}>
              <i class={id}></i>{filters[id]}
            </button>
          {/each}
        </div>
      </section>
      <div class="agenda">
        {@render schedule()}
        {#if show('task')}{@render taskList('Tenggat',dueDay)}{/if}
      </div>
    </div>
  {:else}
    <div class="dashboard">
      {#each visible as id (id)}
        {#if id==='term' && info}
          <h2 class="wide term">{info.status}<span>· {semester?.label}</span></h2>
        {:else if id==='progress' && info}
          <div class="wide progress">
            <progress value={info.progress} max="100" aria-label="Progres semester"></progress>
            <span>{info.progress}% · {info.total} minggu</span>
          </div>
        {:else if id==='exam' && exams.length}
          {const e=$derived(exams[0])}
          {const days=$derived((stamp(e.starts_on)-stamp(day))/dayMs)}
          <button class={{wide:true,exam:true,final:exam(e.title)==='UAS'}} onclick={()=>go(days>0?e.starts_on:day)}>
            <strong>{e.title}</strong>
            <span>{days>0?days+' hari lagi':e.ends_on===day?'Hari ini':'Berlangsung sampai '+short.format(stamp(e.ends_on))}</span>
            <ChevronRight size={17}/>
          </button>
        {:else if id==='week'}
          {@render weekStrip()}
        {:else if id==='summary'}
          <div class="wide summary">
            <button class="quiet" onclick={()=>go(day)}>{sessions.length} kelas</button>
            <button class="quiet" onclick={()=>navigate('Tugas')}>{tasks.filter(t=>t.status!=='submitted' && t.status!=='draft').length} tugas aktif</button>
            {#if late.length}<button class="quiet" onclick={()=>navigate('Tugas')}>{late.length} terlambat</button>{/if}
          </div>
        {:else if id==='next' && semester}
          {const m=$derived(next)}
          {const running=$derived(m && m.day===today && m.start<=clock)}
          {#if m}
            <button class="wide next" onclick={()=>go(m.day)}>
              <span>{running?'Sedang berlangsung':'Kelas berikutnya'} · {m.day>today?short.format(stamp(m.day)):running?'Sisa '+minutes(m.end)+' menit':minutes(m.start)+' menit lagi'}</span>
              <strong>{courses.get(m.course_id)}</strong>
              <span>{m.start}–{m.end} {zone} · {rooms.get(m.room_id??'')??'Ruang belum ditentukan'}</span>
              <ChevronRight size={20}/>
            </button>
          {:else if day===today}
            <p class="wide nothing">{selectedEvents.find(e=>e.holiday)?.title??'Belum ada kelas berikutnya.'}</p>
          {/if}
        {:else if id==='classes' && semester}
          {@render schedule()}
        {:else if id==='events' && upcoming.length}
          <section>
            <div class="heading"><h2>Agenda akademik</h2></div>
            {#each upcoming as e}
              <button class="task" onclick={()=>go(e.starts_on<day?day:e.starts_on)}>
                <strong>{e.title}</strong>
                <span class="deadline">{short.format(stamp(e.starts_on))}{e.ends_on!==e.starts_on?' – '+short.format(stamp(e.ends_on)):''}</span>
              </button>
            {/each}
          </section>
        {:else if id==='deadlines' && (semester||tasks.length)}
          {@render taskList(day===today?'Tenggat terdekat':'Tenggat',day===today?deadlines:dueDay)}
        {:else if id==='late' && late.length && day===today}
          {@render taskList('Terlambat',late)}
        {:else if id==='draft' && drafts.length && day===today}
          {@render taskList('Draf',drafts)}
        {/if}
      {/each}
      <p class="empty">Tidak ada informasi untuk tanggal ini. Pilih tanggal lain atau ubah isi dasbor.</p>
    </div>
  {/if}
  <p class="feedback" role="status">{message}</p>
{/if}
<style>
  .heading.event {flex-wrap:wrap;padding:12px 0;border-bottom:1px solid var(--line);overflow-wrap:anywhere}
  .heading.event>div {margin-right:auto}
  .heading.event .quiet {padding:6px 10px;font-size:0.875rem;min-height:36px}
  .heading,.bar-month,.jump,.task {display:flex;align-items:center;gap:12px}
  .heading,.jump,.task {justify-content:space-between}
  .agenda,.month,section,.task>span {min-width:0;overflow-wrap:anywhere}

  .meta,.hint,.nothing,.session p,small,.heading>span,.next span {color:var(--soft);line-height:1.55;font-size:0.9375rem}

  .welcome {display:grid;border-radius:16px;background:var(--panel);overflow:hidden;align-items:center;margin-top:32px}
  .welcome>div:first-child {padding:28px}
  .guide-head {display:flex;align-items:center;justify-content:space-between;gap:8px;margin-top:-10px;flex-wrap:wrap}
  .guide-head .meta {font-size:0.875rem}
  .welcome h2 {margin-top:6px}
  .welcome .intro {margin:10px 0 16px}
  .welcome .hint {margin-top:14px;font-size:0.875rem}
  .welcome .controls {justify-content:flex-start}

  .layoutAgenda {margin-top:32px}
  .agenda,.calendar {display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:clamp(30px,5vw,72px);align-items:start}
  .calendar {grid-template-columns:minmax(0,1.15fr) minmax(0,1fr)}
  .calendar .agenda {grid-template-columns:1fr;gap:28px}
  .heading,.bar-month {min-height:46px}
  .heading h2,.bar-month h2 {font-size:clamp(1.5625rem,2.6vw,2.25rem)}
  .heading>span {font-variant-numeric:tabular-nums}
  .nothing {margin:18px 0}
  button.text,button.task,button.next,button.day {color:var(--ink);background:none;box-shadow:none;border:0;font-weight:400}
  button.text {padding:6px 0;font-size:0.9375rem;color:var(--highlight);flex-shrink:0}
  button.text:hover {text-decoration:underline}

  .session {display:grid;grid-template-columns:4rem minmax(0,1fr);gap:18px;padding-top:20px}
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
  .time {font-size:1.1875rem;line-height:1.25}
  small {display:block;margin-top:4px}
  strong {display:block;font-size:1.0625rem;font-weight:600;line-height:1.4}
  b {color:var(--highlight)}
  .session strong {font-size:1.1875rem;margin:0 0 3px}
  button.next {background:var(--panel);width:100%;text-align:left;display:grid;padding:18px;overflow-wrap:anywhere}
  button.task {width:100%;text-align:left;padding:14px 5px;min-width:0;border-radius:0}
  .deadline {font-size:0.9375rem;text-align:right;flex-shrink:0}
  button.task:hover,button.day:hover,button.next:hover {background:var(--hover)}
  .bar-month h2 {flex:1}
  .bar-month button {width:46px;padding:0;font-size:1.4375rem}
  .grid {display:grid;grid-template-columns:repeat(7,minmax(0,1fr));gap:6px 0;text-align:center}
  .grid>span {color:var(--soft);font-size:0.875rem;padding-top:15px;padding-bottom:6px}
  button.day {position:relative;font-variant-numeric:tabular-nums}
  .jump {margin-top:16px;border-top:1px solid var(--line);padding-top:16px}
  .jump input {width:auto;max-width:60%}
  .hint {margin-top:14px}
  @media(min-width:861px) and (max-height:800px){
    .layoutAgenda {margin-top:22px}
    .session,button.task {padding-block:14px}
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
      .jump {gap:6px;flex-wrap:wrap}
    .jump button {padding-inline:9px}
    .deadline {font-size:0.875rem}
    .session {gap:10px}
  }
  .mast {position:relative;margin-top:calc(-1 * clamp(26px,4vh,46px));min-height:clamp(126px,17vh,164px);display:flex;align-items:center;isolation:isolate;background:var(--bg);padding:20px 0}
  .title {display:flex;align-items:center;gap:8px}
  .mast img {position:absolute;right:0;top:8%;width:57%;height:84%;object-fit:cover;object-position:50% 60%;mix-blend-mode:screen;mask-image:linear-gradient(90deg,transparent,black 36%,black 90%,transparent);z-index:-1;opacity:.62;filter:sepia(.27)}
  :global([data-mode=light]) .mast img {filter:invert(1) sepia(.15);mix-blend-mode:multiply}
  :global([data-campus=off]) .mast img {display:none}
  :global([data-campus=off]) .mast {min-height:0}
  .mast h1 {font-size:clamp(2.75rem,4.6vw,3.875rem);font-weight:560;line-height:1.1}
  .mast p {font-size:1.0625rem;color:var(--soft);line-height:1.45}
  .week {display:grid;grid-template-columns:44px repeat(7,minmax(0,1fr)) 44px;align-items:center;padding:8px 0;border-block:1px solid var(--line)}
  .week button {background:none;color:var(--soft);border:none;padding:6px 0;display:flex;align-items:center;justify-content:center;gap:6px;font-weight:450;min-height:44px}
  .week button:hover {box-shadow:none;background:var(--hover)}
  .weekday {width:90%;max-width:100px;justify-self:center;font-variant-numeric:tabular-nums}
  @media(max-width:760px){
    .mast {min-height:112px;margin-top:-26px}
    .mast img {width:min(48%,100% - 9.5rem);mask-image:linear-gradient(90deg,transparent,black 48%,black 94%,transparent)}
    .mast h1 {font-size:clamp(2.125rem,9vw,3rem)}
    .mast p {font-size:0.875rem;max-width:51vw;text-wrap:balance}
    .week {grid-template-columns:min(8%,44px) repeat(7,minmax(0,1fr)) min(8%,44px)}
    .week button {flex-direction:column;gap:2px;font-size:min(4.2vw,0.8125rem)}
    .weekday span {font-size:1rem}
    .session {grid-template-columns:3.375rem minmax(0,1fr)}
    .slot {padding-left:18px}
    .layoutAgenda {margin-top:16px}
    .session strong {font-size:1.0625rem}
    .time {font-size:1rem}
  }
  .empty {display:none}
  .empty:only-child {display:block;grid-column:1/-1;color:var(--soft)}
  .top {flex-wrap:wrap}
  .top h1 {margin-right:auto}
  .dashboard {display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:16px 5%;align-items:start;margin-top:8px}
  .wide {grid-column:1/-1;min-width:0;overflow-wrap:anywhere}
  .term {font:600 1rem/1.45 "IBM Plex Sans",sans-serif;letter-spacing:normal}
  .term span {margin-left:.3em;color:var(--soft);font-weight:400}
  .progress,.summary,button.exam,.filters,.filters button {display:flex;align-items:center;gap:10px}
  .progress {font-size:0.875rem;color:var(--soft);white-space:nowrap}
  .term + .progress {margin-top:-12px}
  @media(min-width:1001px){
    .term span {display:none}
    .term:has(+ .progress) {grid-column:1}
    .term + .progress {grid-column:2;align-self:center;margin:0}
  }
  progress {appearance:none;flex:1;min-width:0;height:5px;border:0;overflow:hidden;border-radius:8px}
  progress::-webkit-progress-bar {background:var(--line)}
  progress::-webkit-progress-value {background:var(--highlight);border-radius:8px}
  .summary,.filters {flex-wrap:wrap}
  .filters {column-gap:5px}
  .summary button {flex:auto}
  button.exam {justify-content:space-between;border:none;background:color-mix(in srgb,currentColor 8%,var(--bg));color:var(--mid);padding:10px 16px;font-size:0.9375rem;text-align:left}
  button.exam.final {color:var(--end)}
  button.exam:hover {background:color-mix(in srgb,currentColor 14%,var(--bg));box-shadow:none}
  button.exam strong {min-width:min(4ch,35%)}
  button.exam span {margin-left:auto;font-weight:500;text-wrap:balance}
  button.exam :global(svg) {flex:none}
  button.next {position:relative;gap:4px;margin:0;padding:16px 40px 16px 20px;border-radius:14px}
  .next span:first-child {color:var(--highlight);font-size:0.875rem;font-weight:500}
  button.next :global(svg) {position:absolute;right:14px;top:calc(50% - 10px)}
  button.next strong {font-size:1.25rem}
  .dashboard .heading h2 {font-size:clamp(1.5rem,2.2vw,2rem)}
  .dashboard .nothing {margin:6px 0}
  .calendar,.dashboard {
    --red:#ff8d92;--mid:#ffb568;--end:#c4a1ff;--blue:#74b6ff;--yellow:#f3cf60;--green:#6ad6a3;
  }
  :global([data-mode=light]) .calendar,:global([data-mode=light]) .dashboard {
    --red:#b42132;--mid:#9b4800;--end:#7131ae;--blue:#236ec6;--yellow:#a47600;--green:#157558;
  }
  .markers {position:absolute;display:flex;justify-content:center;gap:3px;left:0;right:0;bottom:4px}
  i {display:block;width:6px;height:6px;border-radius:50%}
  i.lecture {background:var(--blue)}
  i.event {background:var(--green)}
  i.task {background:var(--yellow)}
  i.holiday {background:var(--red)}
  i.UTS,i.UAS {height:10px;width:14px;border-radius:3px;background:var(--mid)}
  i.UAS {background:var(--end)}
  .filters {gap:6px;margin-top:18px}
  .filters button {font-size:0.875rem;font-weight:500;padding:6px 8px;gap:5px;min-height:36px}
  .filters button[aria-pressed=false] {text-decoration:line-through;color:var(--soft);background:none}
  .filters button[aria-pressed=false] i {background:var(--border)}
  .week .weekday {position:relative;padding-bottom:11px}
  .markers i {flex:none}
  .day .markers {bottom:5px}
  button.day,.week .weekday {border-radius:9px}
  button.day {display:grid;place-items:center;padding:3px 0 9px;min-height:54px}
  button.day small {position:absolute;left:0;right:0;bottom:0;font-size:0.625rem;font-weight:700}
  button.day:has(small) {padding-bottom:15px}
  button.day:has(small) .markers {bottom:auto;top:6px;left:3px;right:auto;flex-direction:column}
  button.day.midterm {color:var(--mid);background:color-mix(in srgb,var(--mid) 18%,var(--bg))}
  button.day.final {color:var(--end);background:color-mix(in srgb,var(--end) 18%,var(--bg))}
  .week .midterm span:first-child {color:var(--mid)}
  .week .final span:first-child {color:var(--end)}
  button.day small {color:inherit}
  button.day.joinLeft {border-top-left-radius:0;border-bottom-left-radius:0}
  button.day.joinRight {border-top-right-radius:0;border-bottom-right-radius:0}
  button.day.sunday span:first-child {color:color-mix(in srgb,var(--red) 88%,var(--bg))}
  button.day.holiday span,.week .holiday span:first-child {color:var(--red);font-weight:700}
  button.day[aria-current] span:first-child {display:grid;place-items:center;border-radius:50%;width:30px;height:30px;background:var(--accent);color:var(--on-accent);font-weight:700}
  button.day[aria-pressed=true] {box-shadow:inset 0 0 0 2px var(--highlight);font-weight:700}
  .week .weekday[aria-pressed=true] {background:var(--hover);color:var(--ink);box-shadow:inset 0 0 0 1.5px var(--highlight);font-weight:700}
  .week .weekday[aria-current] {font-weight:700}
  button.day:hover,.week .weekday:hover {box-shadow:inset 0 0 0 1px var(--soft)}
  @media(max-width:760px){
    .dashboard {grid-template-columns:minmax(0,1fr);gap:16px}
    .top h1 {width:100%}
    button.exam {padding:10px;gap:6px}
    .top button {padding:8px;font-size:0.875rem}
    .progress {font-size:0.8125rem}
    .week .weekday {width:100%}
    .markers {gap:2px}
  }
</style>
