<script lang="ts">
  import {android} from "./lib/device";
  import {Trash2} from "@lucide/svelte";
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { zones, type Semester } from './lib/api/semesters';
  import Workspace from './Workspace.svelte';
  import Study from './Study.svelte';
  import Campus from './lib/components/Campus.svelte';

  import Complete from './lib/components/Complete.svelte';
  import { SlidersHorizontal, X, BookOpen, Clock, FileText, MessageCircle, Pencil, Plus } from '@lucide/svelte';
  let {setup,semester, navigate, courseId, openId, proposal}: {setup:()=>void;semester?: Semester; navigate: (page:'Semester'|'Mata kuliah')=>void; courseId:string; openId:string|null;proposal?:Proposal} = $props();
  import { duration, ranked, type Proposal, states, levels, type Task, type TaskSummary, type Board } from './lib/api/tasks';
  type Change = {action:'save';data:Task}|{action:'delete';id:string}
    |{action:'set_submitted';id:string;submitted:boolean}|{action:'set_step';id:string;step:string;done:boolean};
  const blank = ():Task=>({id:null,title:'',course_id:null,status:'todo',priority:'normal',estimate_minutes:null,due_at:null,submitted_at:null,
    requirements:'',description:'',work_type:null,submission_url:'',checklist:[]});

  let board = $state.raw<Board>();
  let busy = $state(false);
  let error = $state('');
  let notice = $state('');
  let query = $state('');
  let expanded = $state(false);
  let course = $state('');
  let status = $state('');
  let priority = $state('');
  let filterCount = $derived([course,status,priority].filter(Boolean).length);
  const pageSize = 30;
  let page = $state(0);
  let mounted=true;
  let results=$state<HTMLDivElement>();
  let now = $state(Date.now());
  let workspace=$state<Workspace>()!;
  let study=$state<Study>()!;
  let modal=$state<HTMLDialogElement>()!;
  let titleInput=$state<HTMLInputElement>()!;
  let form = $state<Task>(blank());
  let smart=$state(false);
  let reviewing=$state(false);
  let deadline = $state('');
  let dirty=false;
  let extras = $state(false);
  let editing = $state(false);
  const formatter = new Intl.DateTimeFormat('id-ID',{day:'numeric',month:'short',year:'numeric',hour:'2-digit',minute:'2-digit',timeZone:'UTC'});
  let courses = $derived(new Map(board?.courses));
  let zone = $derived(semester ? zones[semester.time_zone] : '');
  const localDate = (seconds:number)=>new Date((seconds + (board?.offset_seconds ?? 0))*1000);
  const showTime = (seconds:number)=>formatter.format(localDate(seconds))+' '+zone;
  const late = (t:TaskSummary)=>t.status!=='draft' && t.status!=='submitted' && t.due_at!==null && t.due_at*1000<now;
  let finished=$state(false);
  let detail=$state.raw<Task>();
  let focused=$derived(board?.tasks.find(t=>t.id===detail?.id));
  let pane=$state<HTMLElement>();
  const groupDate=new Intl.DateTimeFormat('id-ID',{weekday:'long',day:'numeric',month:'long',year:'numeric',timeZone:'UTC'});
  function group(t:TaskSummary){
    if(t.due_at===null)return 'Tanpa tenggat';
    const date=localDate(t.due_at);
    const delta=Math.floor(date.getTime()/86400000)-Math.floor((now+offset*1000)/86400000);
    return delta===0?'Hari ini':delta===1?'Besok':groupDate.format(date);
  }
  let filterText = $derived(query.trim().toLocaleLowerCase('id'));
  let sorted=$derived(board && smart && !finished?[...ranked(board), ...board.tasks.filter(t=>t.status==='draft')]:board?.tasks);
  let matches = $derived(sorted?.filter(t=>
    (t.status==='submitted')===finished &&
    (!filterText || t.title.toLocaleLowerCase('id').includes(filterText)) &&
    (!course || t.course_id===course) && (!priority || t.priority===priority) &&
    (!status || (status==='late'?late(t):t.status===status))
  ) ?? []);
  let lastPage = $derived(Math.max(0,Math.ceil(matches.length/pageSize)-1));
  let current = $derived(Math.min(page,lastPage));
  let visible = $derived(matches.slice(current*pageSize,(current+1)*pageSize));
  function turn(n:number) {
    page=current+n;
    results?.focus();
    results?.scrollIntoView({block:'nearest'});
  }
  let offset = $derived(board?.offset_seconds ?? 0);

  function sortTasks(){
    smart=!smart;
    page=0;
    detail=undefined;
    if(smart)void request();
  }

  function resetFilters() {
    query=course=status=priority='';
    page=0;
  }

  async function request(change:Change|null=null, message='') {
    if (busy) return;
    busy=true;
    error=notice='';
    try {
      board=await invoke<Board>('task_data',{semesterId:semester?.id??null,change});
      if (editing) dismiss();
      notice=message;
      now=Date.now();
      if(change?.action==='save'){
        finished=change.data.status==='submitted';
        resetFilters();
        detail=undefined;
      } else if(change?.action==='set_step'){
        if(detail) detail={...detail,checklist:detail.checklist.map(item=>item.id===change.step?{...item,is_done:change.done}:item)};
      } else if(change && detail?.id===change.id) detail=undefined;
    } catch (e) {
      error=typeof e==='string'?e:'Data tugas belum bisa diproses. Coba lagi.';
      await tick();
      if (editing) modal.querySelector<HTMLElement>('[role=alert]')?.focus();
    } finally {busy=false;}
  }

  const complete=(id:string,submitted:boolean)=>request({action:'set_submitted',id,submitted},
    submitted?'Tugas ditandai sudah dikumpulkan.':'Tugas kembali ke daftar aktif.');
  async function inspect(task:TaskSummary) {
    if(busy)return;
    busy=true;
    error=notice='';
    try {
      detail=await invoke<Task>('task_detail',{semesterId:semester?.id??null,id:task.id});
      await tick();
      pane?.focus({preventScroll:true});
      pane?.scrollTo(0,0);
      pane?.scrollIntoView({block:'start'});
    } catch(e){error=typeof e==='string'?e:'Detail belum bisa dibuka.'}
    finally{busy=false}
  }
  async function back(){
    const id=detail?.id;
    detail=undefined;
    await tick();
    document.getElementById('task-'+id)?.focus();
  }
  export function review(plan:Proposal) {
    const item=board?.tasks.find(t=>t.id===plan.id);
    if(!courses.has(plan.course) || (plan.id && (!item || item.course_id!==plan.course || item.status==='submitted' || item.status==='draft'))){
      error='Tugas atau mata kuliah sudah berubah. Buka kembali agen.';
      return;
    }
    void open(item,plan.course,plan);
  }
  export function jump(id:string) {
    if(id==='new')return void open();
    const item=board?.tasks.find(t=>t.id===id);
    if(!item){error='Tugas tidak tersedia di semester ini.';return}
    resetFilters();
    finished=item.status==='submitted';
    page=Math.floor(matches.indexOf(item)/pageSize);
    void inspect(item);
  }
  async function editDetail(item:TaskSummary,action?:'step'|'study'){
    await open(item);
    if(!editing)return;
    if(action==='step')void addStep();
    if(action==='study')study.open(form,courses.get(form.course_id??'')??'');
  }
  onMount(()=>{
    void request().then(()=>{
      if (!board || !mounted) return;
      if(proposal)review(proposal);
      else if (courseId && courses.has(courseId)) void open(undefined,courseId);
      else if(openId) jump(openId);
    });
    const refresh=()=>{if(!document.hidden)now=Date.now()};
    const timer=setInterval(refresh,15000);
    document.addEventListener('visibilitychange',refresh);
    return ()=>{mounted=false;clearInterval(timer);document.removeEventListener('visibilitychange',refresh)};
  });

  function dismiss(){
    modal.close();
    editing=false;
    dirty=false;
    form=blank();
    deadline='';
    error='';
  }

  async function open(item?:TaskSummary,selected='',plan?:Proposal) {
    if(busy || !mounted)return;
    if (item) {
      busy=true;
      try {
        const detail=await invoke<Task>('task_detail',{semesterId:semester?.id??null,id:item.id});
        if(!mounted)return;
        form=detail;
      } catch(e) {
        error=typeof e==='string'?e:'Tugas belum bisa dibuka. Coba lagi.';
        return;
      } finally {busy=false;}
    } else form=blank();
    if (form.status==='draft') form.status='todo';
    if (!item) form.course_id=selected||course||null;
    deadline=form.due_at===null?'':localDate(form.due_at).toISOString().slice(0,16);
    extras=Boolean(form.description || form.submission_url || form.work_type || form.priority!=='normal');
    reviewing=!!plan;
    if(plan){
      deadline=plan.due;
      if(!item){
        form.title=plan.title;
        form.estimate_minutes=plan.minutes;
      }
    }
    dirty=reviewing;
    error=notice='';
    editing=true;
    await tick();
    if(!mounted)return;
    modal.showModal();
    modal.querySelector('.fields')!.scrollTop=0;
    titleInput.focus();
  }

  function close() {
    if (busy || (dirty && !window.confirm('Buang perubahan yang belum disimpan?'))) return;
    dismiss();
  }

  function submit(event:SubmitEvent) {
    event.preventDefault();
    const draft = event.submitter?.getAttribute('value')==='draft';
    if (!form.title.trim()) {error='Isi judul tugas dulu.';titleInput.focus();return;}
    if (!draft && !form.course_id) {error='Pilih mata kuliah atau simpan sebagai draf.';return;}
    const data:Task = $state.snapshot(form);
    data.estimate_minutes??=null;
    data.status=draft?'draft':form.status==='draft'?'todo':form.status;
    data.due_at=deadline?Date.parse(deadline+'Z')/1000-offset:null;
    if (data.checklist.some(i=>!i.label.trim())) {error='Isi atau hapus langkah yang masih kosong.';return;}
    void request({action:'save',data},draft?'Draf tersimpan.':'Tugas tersimpan.');
  }

  function discard(id:string,title:string){
    if(window.confirm(android?'Hapus “'+title+'” beserta laporan, langkah dan riwayat asistennya?':'Pindahkan “'+title+'” ke Sampah? Kamu bisa memulihkannya di Data dan cadangan.')){
      void request({action:'delete',id},android?'Tugas dihapus.':'Tugas dipindahkan ke Sampah.');
    }
  }
  function remove(){if(form.id)discard(form.id,form.title)}

  function addSteps(labels:string[]){
    const seen=new Set(form.checklist.map(i=>i.label.trim().toLowerCase()));
    let count=0;
    for(const label of labels){
      const key=label.toLowerCase();
      if(seen.has(key))continue;
      seen.add(key);
      form.checklist.push({id:null,label,is_done:false});
      count++;
    }
    if(count)dirty=true;
    return count;
  }

  async function addStep() {
    dirty=true;
    form.checklist.push({id:null,label:'',is_done:false});
    await tick();
    modal.querySelectorAll<HTMLInputElement>('.step input[type=text]')[form.checklist.length-1]?.focus();
  }
</script>
<svelte:window onkeydown={e=>{if(e.key==='Escape' && detail && !document.querySelector('dialog[open]')) void back()}}/>

{#snippet pager()}
  <div class="pager">
    <button aria-label="Halaman sebelumnya" class="quiet" disabled={current===0} onclick={()=>turn(-1)}>‹</button>
    <span aria-live="polite">{current+1} / {lastPage+1}</span>
    <button aria-label="Halaman berikutnya" class="quiet" disabled={current===lastPage} onclick={()=>turn(1)}>›</button>
  </div>
{/snippet}

{#if !board}
  {#if error}<p role="alert">{error}</p><button onclick={()=>request()}>Coba lagi</button>
  {:else}<p role="status">Membuka tugas…</p>{/if}
{:else}
  <p class="feedback" role="status">{notice}</p>
  {#if error && !editing}<p role="alert" class="error">{error}</p>{/if}
  <div class={{split:true,opened:!!detail}}>
  <section aria-labelledby="tasks-heading">
    <h1 id="tasks-heading">Tugas</h1>
    {#if !board.tasks.length}
      <div class="welcome">
        <div>
          <h2>Belum ada tugas</h2>
          <p class="intro">Baru dapat instruksi dari dosen? Tulis judulnya dulu dan simpan sebagai draf. Tenggat bisa menyusul.</p>
          {#if !semester}<button class="quiet" onclick={()=>navigate('Semester')}>Buat semester</button>
          {:else if !courses.size}<button class="quiet" onclick={()=>navigate('Mata kuliah')}>Atur mata kuliah</button>{/if}
        </div>
        <div class="campus"><Campus/></div>
      </div>
    {:else}
      <div class="switch">
        {#each [false,true] as done}
          <button class="link" aria-pressed={finished===done} onclick={()=>{finished=done;status='';detail=undefined;page=0}}>{done?'Selesai':'Aktif'}</button>
        {/each}
        <button class="link toggle" aria-expanded={expanded} onclick={()=>expanded=!expanded}><SlidersHorizontal size={18}/>Filter{filterCount||query?' ('+(filterCount+Number(!!query))+')':''}</button>
      </div>
      {#if !finished}
        <div class="order">
          <button class="link" aria-pressed={smart} disabled={busy} onclick={sortTasks}>
            {smart?'✓ ':''}Smart Priority
          </button>
          <span>{smart?'Urutan saran':'Urutan tenggat'}</span>
        </div>
        {#if smart}<p class="reason">Tugas terlambat didahulukan. Urutan berikutnya memperhitungkan tenggat, waktu kelas, prioritas, dan sisa pekerjaan. Draf ada di akhir.</p>{/if}
      {/if}
      {#if expanded}
      <div class="filters" oninput={()=>{page=0;detail=undefined}}>
        <div class="search">
          <svg width="20" height="20" viewBox="0 0 24 24" stroke="currentColor" fill="none" stroke-width="1.8" aria-hidden="true"><circle cx="10" cy="10" r="7"/><path d="m15 15 6 6"/></svg>
          <input type="search" aria-label="Cari judul tugas" placeholder="Cari judul tugas" bind:value={query}/>
        </div>
        <select aria-label="Filter mata kuliah" bind:value={course}>
          <option value="">Semua mata kuliah</option>
          {#each board.courses as [id,name]}<option value={id}>{name}</option>{/each}
        </select>
        {#if !finished}
        <select aria-label="Filter status" bind:value={status}>
          <option value="">Semua status</option>
          <option value="late">Terlambat</option>
          {#each Object.entries(states).filter(([key])=>key!=='submitted') as [key,name]}<option value={key}>{name}</option>{/each}
        </select>
        {/if}
        <select aria-label="Filter prioritas" bind:value={priority}>
          <option value="">Semua prioritas</option>
          {#each Object.entries(levels) as [key,name]}<option value={key}>{name}</option>{/each}
        </select>
      </div>
      {/if}
      <div class={{summary:true,compact:!lastPage&&!query&&!filterCount}} bind:this={results} tabindex="-1">
        <span aria-live="polite">{matches.length} tugas</span>
        {#if lastPage}{@render pager()}{/if}
        {#if query || status || priority || course}<button class="link" onclick={resetFilters}>Hapus filter</button>{/if}
      </div>
      {#if !matches.length}<p class="intro">{query||filterCount?'Tidak ada tugas yang cocok. Coba ubah pencarian atau filter.':finished?'Belum ada tugas yang dikumpulkan.':'Semua tugas sudah dikumpulkan.'}</p>{/if}
      {#each visible as task,i (task.id)}
        {#if smart && !finished}
          {#if !i && task.status!=='draft'}<h3 class="when">Urutan pengerjaan</h3>{/if}
          {#if task.status==='draft' && (!i || visible[i-1].status!=='draft')}<h3 class="when">Draf</h3>{/if}
        {:else if !i || group(visible[i-1])!==group(task)}<h3 class="when">{group(task)}</h3>{/if}
        <div class={{entry:true,chosen:task.id===detail?.id}}>
          <Complete {task} disabled={busy} change={complete}/>
          <button class="row" id={'task-'+task.id} onclick={()=>inspect(task)} disabled={busy} aria-label={'Buka '+task.title} aria-describedby={'meta-'+task.id+' due-'+task.id}>
            <span class="task">
              <strong>{task.title}</strong>
              <span id={'meta-'+task.id}>{courses.get(task.course_id??'')??'Tanpa mata kuliah'}{task.priority!=='normal'?' · Prioritas '+levels[task.priority].toLowerCase():''}
                {#if task.status!=='todo'&&!finished} · {states[task.status]}{/if}
                {#if task.steps} · {task.done}/{task.steps}{/if}
                {#if task.remaining_minutes!==null && !finished} · {task.remaining_minutes?'Sisa '+duration(task.remaining_minutes):'Langkah selesai'}{/if}
              </span>
            </span>
            <span class="due" id={'due-'+task.id}>
              {#if smart && !finished}<span>{group(task)}</span>{/if}
              {#if late(task)}<b>Terlambat</b>{/if}
              {task.due_at!==null?localDate(task.due_at).toISOString().slice(11,16):''}
            </span>
          </button>
          {#if !android}
            <button class="link trash" disabled={busy} aria-label={'Hapus '+task.title} title="Pindahkan ke Sampah" onclick={()=>discard(task.id,task.title)}><Trash2 size={16}/></button>
          {/if}
        </div>
      {/each}
      {#if lastPage}<div class="bottom">{@render pager()}</div>{/if}
      {#if !semester}<button class="quiet go" onclick={()=>navigate('Semester')}>Buat semester</button>
      {:else if !courses.size}<button class="quiet go" onclick={()=>navigate('Mata kuliah')}>Atur mata kuliah</button>{/if}
    {/if}
  </section>

  {#snippet inspectPanel(item:TaskSummary,data:Task)}
    <article bind:this={pane} tabindex="-1" aria-label="Detail tugas">
      <div class="top">
        <span>Detail tugas</span>
        <button class="link" disabled={busy} title="Edit tugas" aria-label="Edit tugas" onclick={()=>editDetail(item)}><Pencil size={18}/></button>
        <button class="link" aria-label="Tutup detail" onclick={back}><X size={21}/></button>
      </div>
      <h2>{data.title}</h2>
      <dl>
        <dt><BookOpen size={18}/>Mata kuliah</dt><dd>{courses.get(data.course_id??'')??'Belum dipilih'}</dd>
        <dt><Clock size={18}/>Tenggat</dt><dd>{data.due_at===null?'Belum ditentukan':showTime(data.due_at)}</dd>
        {#if data.estimate_minutes}
          <dt><Clock size={18}/>Estimasi</dt><dd>{duration(data.estimate_minutes)}{#if item.steps && !finished} · Sisa {duration(item.remaining_minutes!)}{/if}</dd>
        {/if}
      </dl>
      {#if item.slack_minutes!==null && data.estimate_minutes && !late(item) && item.slack_minutes<0}
        <p role="status">Waktu di luar jam kelas kurang sekitar {duration(-item.slack_minutes)} untuk menyelesaikan tugas ini.</p>
      {/if}
      {#if data.requirements}<h3>Ketentuan</h3><p>{data.requirements}</p>{/if}
      {#if data.description}<h3>Catatan</h3><p>{data.description}</p>{/if}
      <h3>Langkah pengerjaan <small>{item.done} dari {item.steps}</small></h3>
      {#each data.checklist as step (step.id)}
        <button class="link check" role="checkbox" aria-checked={step.is_done} disabled={busy}
          onclick={()=>request({action:'set_step',id:item.id,step:step.id!,done:!step.is_done})}>
          <span aria-hidden="true">{step.is_done?'✓':''}</span>{step.label}
        </button>
      {/each}
      <button class="link more" disabled={busy} onclick={()=>editDetail(item,'step')}><Plus size={18}/>Tambah langkah</button>
      <div class="access">
        <button class="quiet" disabled={busy} onclick={()=>workspace.open(data,courses.get(data.course_id??'')??'')}><FileText size={18}/>Buka laporan</button>
        <button class="quiet" disabled={busy} onclick={()=>editDetail(item,'study')}><MessageCircle size={18}/>Asisten belajar</button>
      </div>
    </article>
  {/snippet}
  {#if detail && focused}{@render inspectPanel(focused,detail)}{/if}
  </div>
  <Workspace bind:this={workspace} {setup}/>
  <Study bind:this={study} {addSteps} {setup}/>
  <dialog bind:this={modal} aria-labelledby="edit-title" oncancel={e=>{e.preventDefault();close()}}>
    <form onsubmit={submit} oninput={()=>{dirty=true;error=''}}>
      <div class="top">
        <h2 id="edit-title">{form.id?'Detail tugas':'Catat tugas'}</h2>
        {#if form.id}
          <button type="button" class="quiet assistant" disabled={busy} onclick={()=>study.open(form,courses.get(form.course_id??'')??'')}>Asisten belajar</button>
          <button type="button" class="quiet report" disabled={busy} onclick={()=>workspace.open(form,courses.get(form.course_id??'')??'')}>Laporan</button>
        {/if}
        <button type="button" class="link" onclick={close} aria-label="Tutup" disabled={busy}>
          <svg width="20" height="20" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M4 4l12 12M16 4 4 16"/></svg>
        </button>
      </div>
      <div class="fields">
      <fieldset disabled={busy}>
        {#if reviewing}<p class="plan">Usulan agen belum disimpan. Periksa judul, mata kuliah dan tenggat sebelum menyimpan.</p>{/if}
        <label>Judul tugas<input bind:this={titleInput} bind:value={form.title} required maxlength="200" placeholder="Contoh: Laporan linked list"/></label>
        {#if courses.size}
          <div class="dates">
            <label>Mata kuliah
              <select bind:value={form.course_id}>
                <option value={null} disabled={!!deadline}>Belum dipilih</option>
                {#each board.courses as [id,name]}<option value={id}>{name}</option>{/each}
              </select>
            </label>
            <label>Tenggat ({zone})
              <input type="datetime-local" min="0001-01-02T00:00" max="9999-12-31T23:59" disabled={!form.course_id} bind:value={deadline}/>
            </label>
          </div>
          {#if form.course_id}
            <label>Status tugas
              <select bind:value={form.status}>
                {#each Object.entries(states) as [key,name]}
                  {#if key!=='draft'}<option value={key}>{name}</option>{/if}
                {/each}
              </select>
            </label>
            {#if form.submitted_at!==null && form.status==='submitted'}<p>Ditandai terkumpul pada {showTime(form.submitted_at)}.</p>{/if}
          {:else}
            <p>Pilih mata kuliah untuk menambahkan tenggat. Kamu juga bisa menyimpan judul saja sebagai draf.</p>
          {/if}
        {:else}
          <p>Simpan sebagai draf dulu. Setelah {semester?'menambah mata kuliah':'membuat semester dan mata kuliah'}, buka draf ini untuk mengisi tenggat.</p>
        {/if}
        <label>Estimasi total (menit)
          <input type="number" min="1" max="60000" step="1" placeholder="Contoh: 90" bind:value={form.estimate_minutes}/>
        </label>
        <p>{form.estimate_minutes?duration(form.estimate_minutes)+'. ':''}Opsional. Sisa waktu dihitung dengan membagi estimasi rata ke setiap langkah.</p>
        <label>Ketentuan<textarea rows="2" bind:value={form.requirements} placeholder="Format file, batas halaman, atau instruksi dosen"></textarea></label>
        <div class="checklist">
          <div class="top"><strong>Checklist</strong><button class="link" type="button" onclick={addStep}>Tambah langkah</button></div>
          {#each form.checklist as item,i (item)}
            <div class="step">
              <label><input type="checkbox" bind:checked={item.is_done} aria-label={'Selesai langkah '+(i+1)}/></label>
              <input type="text" maxlength="200" required aria-label={'Langkah '+(i+1)} bind:value={item.label} placeholder={'Langkah '+(i+1)}/>
              <button class="link" type="button" onclick={()=>{dirty=true;form.checklist.splice(i,1)}} aria-label={'Hapus langkah '+(i+1)}>Hapus</button>
            </div>
          {/each}
        </div>
        <details bind:open={extras}>
          <summary>Prioritas, jenis, tautan dan catatan</summary>
          <div class="dates">
            <label>Prioritas
              <select bind:value={form.priority}>
              {#each Object.entries(levels) as [key,name]}<option value={key}>{name}</option>{/each}
              </select>
            </label>
            <label>Jenis tugas<select bind:value={form.work_type}>
              <option value={null}>Belum ditentukan</option><option value="individual">Individu</option><option value="group">Kelompok</option>
            </select></label>
          </div>
          <label>Tautan pengumpulan<input type="url" placeholder="https://" bind:value={form.submission_url}/></label>
          <label>Catatan<textarea rows="2" bind:value={form.description}></textarea></label>
        </details>
        {#if error}<p class="error" role="alert" tabindex="-1">{error}</p>{/if}
        {#if form.id}<button type="button" class="link delete" onclick={remove}>Hapus tugas</button>{/if}
      </fieldset>
      </div>
        <div class="actions">
          {#if form.course_id}
            <button type="submit" disabled={busy} class="primary">{busy?'Menyimpan…':'Simpan tugas'}</button>
          {/if}
          <button type="submit" disabled={busy} value="draft" class={form.course_id?'quiet':'primary'}>{busy?'Menyimpan…':'Simpan draf'}</button>
        </div>
    </form>
  </dialog>
{/if}

<style>
  .top,.summary,.step {display:flex;align-items:center;gap:10px}
  .top,.summary {justify-content:space-between}
  .welcome {margin-top:32px;border:1px solid var(--line);border-radius:16px;background:var(--panel);display:grid;grid-template-columns:1fr 46%;align-items:center;overflow:hidden}
  .welcome>div:first-child {padding:32px}
  .campus {align-self:end}
  .filters {display:grid;grid-template-columns:repeat(auto-fit,minmax(min(175px,100%),1fr));gap:10px;margin-top:16px}
  .search {position:relative;min-width:0}
  .search svg {position:absolute;left:13px;top:13px;color:var(--soft)}
  .search input {padding-left:41px}
  .pager {display:flex;align-items:center;gap:10px;font-variant-numeric:tabular-nums}
  .pager button {font-size:1.375rem;width:44px;min-height:44px;padding:0}
  .bottom {display:flex;justify-content:center;margin:16px 0}
  .summary {flex-wrap:wrap;padding-block:8px;min-height:58px;color:var(--soft);font-size:0.9375rem}
  .split.opened {display:grid;grid-template-columns:1fr 1fr;gap:3%;align-items:start}
  .split>* {min-width:0}
  article .link {overflow-wrap:anywhere}
  .split section>h1 {font-size:clamp(2.75rem,5vw,4.25rem)}
  .switch,.entry,.row,.toggle,article button,dt,h3,.access {display:flex;align-items:center;gap:10px}
  .switch {border-bottom:1px solid var(--line);margin-top:14px}
  .switch .link {padding-inline:12px;border-radius:0;color:var(--soft);border-bottom:2px solid transparent}
  .switch [aria-pressed=true] {color:var(--highlight);border-bottom-color:currentColor}
  .switch .toggle {margin-left:auto}
  .order {display:flex;align-items:center;justify-content:space-between;gap:6px;color:var(--soft);font-size:0.875rem;padding-top:6px}
  .order .link[aria-pressed=true] {background:var(--hover);color:var(--highlight)}
  .reason, .plan {color:var(--soft);line-height:1.45;font-size:0.875rem;margin:8px 0}
  .due {max-width:40%;overflow-wrap:anywhere}
  .order button {padding-inline:10px}
  .plan {border-left:2px solid var(--highlight);padding-left:12px}
  .compact {position:absolute;width:1px;height:1px;overflow:hidden;padding:0;min-height:0;clip-path:inset(50%)}
  .when {color:var(--soft);font-size:1.0625rem;margin:14px 0 6px;font-weight:550}
  .entry+.when {border-top:1px solid var(--line);padding-top:15px}
  .trash {flex:none;width:34px;min-height:34px;color:var(--soft)}
  .entry {gap:0;border-radius:7px}
  .chosen {background:var(--hover)}
  .entry:hover {background:var(--panel)}
  .row {flex:1;min-width:0;justify-content:space-between;text-align:left;line-height:1.4;background:none;border:0;color:var(--soft);padding:11px 10px 11px 5px;font-weight:400;font-size:0.9375rem}
  .task {display:grid;gap:3px;min-width:0;overflow-wrap:anywhere}
  .task strong {color:var(--ink);font-size:1.125rem;font-weight:600}
  .due {display:grid;text-align:right;font-variant-numeric:tabular-nums;color:var(--ink)}
  .due b {font-size:0.8125rem}
  article {position:sticky;top:0;max-height:100dvh;overflow:auto;overflow-wrap:anywhere;margin-top:-20px;border-left:1px solid var(--line);padding:10px clamp(16px,2.5vw,40px) 26px;background:color-mix(in srgb,var(--ink) 2%,var(--bg))}
  article:focus {outline:none}
  article .top {color:var(--soft);gap:0}
  article .top span {margin-right:auto}
  article h2 {font-size:clamp(1.875rem,3vw,2.75rem);margin-top:14px}
  dl {display:grid;grid-template-columns:auto minmax(0,1fr);gap:14px 20px;margin:22px 0}
  dt {color:var(--soft)}
  dd {margin:0;font-weight:600}
  article h3,.access {border-top:1px solid var(--line);margin:20px 0 8px;padding-top:18px;justify-content:space-between;flex-wrap:wrap}
  article small {font-weight:400;color:var(--soft)}
  article p {white-space:pre-wrap;line-height:1.55}
  article .check,article .more {font-weight:400;width:100%;text-align:left}
  .check span {width:18px;height:18px;border:1.5px solid;border-radius:3px;flex:none;display:grid;place-content:center}
  .check[aria-checked=true],.more {color:var(--soft)}
  .check[aria-checked=true] {text-decoration:line-through}
  .access button {flex:1;justify-content:center;white-space:nowrap;padding-inline:10px}
  dialog {width:min(610px,94vw);padding:0;overflow:hidden}
  form {max-height:calc(92dvh - 2px);display:flex;flex-direction:column}
  form>.top {padding:14px 24px 10px}
  .fields {min-height:0;overflow:auto;scroll-padding:12px}
  fieldset {margin:0;padding:10px 24px 18px;gap:15px}
  .delete {justify-self:start;color:var(--soft);text-decoration:underline}
  .actions {margin:0;border-top:1px solid var(--line);padding:16px 24px}
  .actions .primary {flex:1}
  .actions .quiet {flex:1}
  .actions button {min-height:46px}
  .assistant {margin-left:auto}
  .assistant,.report {padding:6px 11px;line-height:1.2}
  .actions,.top {flex-shrink:0}
  dialog p {color:var(--soft);font-size:0.9375rem;line-height:1.5}
  dialog p.error {color:var(--ink)}
  .link {min-width:44px;background:none;color:var(--ink);padding:6px}
  .link:hover {text-decoration:underline;background:var(--hover)}
  .step {margin-top:8px}
  .step label {min-width:44px;min-height:44px;place-items:center;cursor:pointer}
  summary {cursor:pointer;color:var(--soft);padding:12px 0;min-height:44px;border-top:1px solid var(--line)}
  details label {margin:8px 0}
  input:disabled {opacity:.5;cursor:not-allowed}
  @media(max-width:940px){
    .split.opened {display:block}
    .opened>section {display:none}
    article {scroll-margin-top:86px;position:static;max-height:none;border:none;background:none;padding-inline:0}
    .campus {display:none}
    .welcome {display:block}
  }
  @media(max-width:540px){
    .welcome>div:first-child {padding:20px}
    .switch .link {padding-inline:6px}
    dl {gap:12px;font-size:0.875rem}
    form>.top {padding:6px 14px;gap:6px;flex-wrap:wrap}
    form>.top:has(.report) .link {order:1}
    form>.top:has(.report) .assistant {order:2;margin-left:0;max-width:none;flex:1}
    form>.top .report {order:3;flex:1}
    form>.top:has(.report) h2 {width:calc(100% - 54px)}
    h2#edit-title {font-size:1.375rem}
    .assistant {font-size:0.875rem;max-width:104px}
    fieldset {padding:10px 14px 16px}
    .actions {padding:12px 14px;gap:8px;flex-wrap:nowrap}
    .actions button {min-width:0;padding:8px 4px;font-size:0.875rem}
    .actions button.primary {min-width:0}
  }
</style>
