<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { zones, type Semester } from './lib/api/semesters';
  import Workspace from './Workspace.svelte';
  import Study from './Study.svelte';
  import Campus from './lib/components/Campus.svelte';

  let {setup,capture,semester, navigate, courseId, openId}: {setup:()=>void;capture:()=>void;semester?: Semester; navigate: (page:'Semester'|'Mata kuliah')=>void; courseId:string; openId:string|null} = $props();
  import { states, levels, type Task, type TaskSummary, type Board } from './lib/api/tasks';
  type Change = {action:'save';data:Task}|{action:'delete';id:string};
  const blank = ():Task=>({id:null,title:'',course_id:null,status:'todo',priority:'normal',due_at:null,submitted_at:null,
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
  let filterText = $derived(query.trim().toLocaleLowerCase('id'));
  let matches = $derived(board?.tasks.filter(t=>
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
      if (change?.action==='save' && !change.data.id) resetFilters();
    } catch (e) {
      error=typeof e==='string'?e:'Data tugas belum bisa diproses. Coba lagi.';
      await tick();
      if (editing) modal.querySelector<HTMLElement>('[role=alert]')?.focus();
    } finally {busy=false;}
  }

  let search=$state<HTMLInputElement>()!;
  let addButton=$state<HTMLButtonElement>()!;
  export function shortcut(action:'new'|'search') {
    if(action==='new')void open();
    else if(board?.tasks.length){search.focus();search.select()}
    else addButton?.focus();
  }
  onMount(()=>{
    void request().then(()=>{
      if (!board || !mounted) return;
      if (courseId && courses.has(courseId)) void open(undefined,courseId);
      else if (openId==='new' || openId==='search') shortcut(openId);
      else if (openId) {
        const item=board.tasks.find(t=>t.id===openId);
        if (item) void open(item);
        else error='Tugas tidak tersedia di semester ini.';
      }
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

  async function open(item?:TaskSummary,selected='') {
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
    dirty=false;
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
    data.status=draft?'draft':form.status==='draft'?'todo':form.status;
    data.due_at=deadline?Date.parse(deadline+'Z')/1000-offset:null;
    if (data.checklist.some(i=>!i.label.trim())) {error='Isi atau hapus langkah yang masih kosong.';return;}
    void request({action:'save',data},draft?'Draf tersimpan.':'Tugas tersimpan.');
  }

  function remove() {
    if (form.id && window.confirm('Hapus “'+form.title+'” beserta laporan, langkah dan riwayat asistennya?')) {
      void request({action:'delete',id:form.id},'Tugas dihapus.');
    }
  }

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
  <section aria-labelledby="tasks-heading">
    <div class="top">
      <div>
        <p class="context">{semester?semester.label+' · '+zone:'Tersimpan di perangkat ini'}</p>
        <h1 id="tasks-heading">Tugas</h1>
      </div>
      <div class="capture-actions">
      <button class="quiet" onclick={capture}>Dibantu AI</button>
      <button class="add" bind:this={addButton} aria-keyshortcuts="Control+n" disabled={busy} onclick={()=>open()}>
        <svg aria-hidden="true" width="18" height="18" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.8"><path d="M10 2v16M2 10h16"/></svg>
        Catat tugas
      </button>
    </div>
    </div>
    <p class="feedback" role="status">{notice}</p>
    {#if error && !editing}<p role="alert" class="error">{error}</p>{/if}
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
      <div class={{filters:true,expanded}} oninput={()=>page=0}>
        <div class="search">
          <svg width="20" height="20" viewBox="0 0 24 24" stroke="currentColor" fill="none" stroke-width="1.8" aria-hidden="true"><circle cx="10" cy="10" r="7"/><path d="m15 15 6 6"/></svg>
          <input bind:this={search} aria-keyshortcuts="Control+k" type="search" aria-label="Cari judul tugas" placeholder="Cari judul tugas" bind:value={query}/>
        </div>
        <button class="quiet toggle" aria-expanded={expanded} onclick={()=>expanded=!expanded}>Filter{filterCount?' ('+filterCount+')':''}</button>
        <select aria-label="Filter mata kuliah" bind:value={course}>
          <option value="">Semua mata kuliah</option>
          {#each board.courses as [id,name]}<option value={id}>{name}</option>{/each}
        </select>
        <select aria-label="Filter status" bind:value={status}>
          <option value="">Semua status</option>
          <option value="late">Terlambat</option>
          {#each Object.entries(states) as [key,name]}<option value={key}>{name}</option>{/each}
        </select>
        <select aria-label="Filter prioritas" bind:value={priority}>
          <option value="">Semua prioritas</option>
          {#each Object.entries(levels) as [key,name]}<option value={key}>{name}</option>{/each}
        </select>
      </div>
      <div class="summary" bind:this={results} tabindex="-1">
        <span aria-live="polite">{matches.length} tugas</span>
        {#if lastPage}{@render pager()}{/if}
        {#if query || status || priority || course}<button class="link" onclick={resetFilters}>Hapus filter</button>{/if}
      </div>
      {#if !matches.length}<p class="intro">Tidak ada tugas yang cocok. Coba ubah pencarian atau filter.</p>{/if}
      <ul>
        {#each visible as task (task.id)}
          <li>
            <button class="row" onclick={()=>open(task)} disabled={busy} aria-label={'Buka '+task.title} aria-describedby={'meta-'+task.id+' progress-'+task.id+' due-'+task.id}>
              <span class="task">
                <strong>{task.title}</strong>
                <span id={'meta-'+task.id}>{courses.get(task.course_id??'')??'Tanpa mata kuliah'}{task.priority!=='normal'?' · Prioritas '+levels[task.priority].toLowerCase():''}</span>
              </span>
              <span class="progress" id={'progress-'+task.id}>
                <span>{states[task.status]}</span>
                {#if task.steps}
                  <span class="meter"><progress value={task.done} max={task.steps} aria-label="Progres langkah"></progress>{task.done}/{task.steps}</span>
                {/if}
              </span>
              <span class="due" id={'due-'+task.id}>
                {#if late(task)}<b>Terlambat</b>{/if}
                {task.due_at!==null?showTime(task.due_at):'Tanpa tenggat'}
              </span>
              <svg viewBox="0 0 20 20" width="18" height="18" stroke="currentColor" fill="none" stroke-width="1.6" aria-hidden="true"><path d="m7 4 6 6-6 6"/></svg>
            </button>
          </li>
        {/each}
      </ul>
      {#if lastPage}<div class="bottom">{@render pager()}</div>{/if}
      {#if !semester}<button class="quiet go" onclick={()=>navigate('Semester')}>Buat semester</button>
      {:else if !courses.size}<button class="quiet go" onclick={()=>navigate('Mata kuliah')}>Atur mata kuliah</button>{/if}
    {/if}
  </section>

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
  .top,.add,.summary,.step,.meter {display:flex;align-items:center;gap:10px}
  .top,.summary {justify-content:space-between}
  .top>div {min-width:0;overflow-wrap:anywhere}
  .context {font-size:15px;color:var(--soft);margin-bottom:9px}
  .add {flex-shrink:0}
  .welcome {margin-top:32px;border:1px solid var(--line);border-radius:16px;background:var(--panel);display:grid;grid-template-columns:1fr 46%;align-items:center;overflow:hidden}
  .welcome>div:first-child {padding:32px}
  .campus {align-self:end}
  .filters {display:grid;grid-template-columns:1.5fr 1fr 1fr .9fr;gap:12px;margin-top:30px}
  .search {position:relative;min-width:0}
  .search svg {position:absolute;left:13px;top:13px;color:var(--soft)}
  .search input {padding-left:41px}
  .pager {display:flex;align-items:center;gap:10px;font-variant-numeric:tabular-nums}
  .pager button {font-size:22px;width:44px;min-height:44px;padding:0}
  .bottom {display:flex;justify-content:center;margin:16px 0}
  .summary {flex-wrap:wrap;padding-block:8px;min-height:58px;color:var(--soft);font-size:15px}
  ul {border-top:1px solid var(--line)}
  li {padding:0}
  .row {width:100%;display:grid;grid-template-columns:minmax(0,1fr) minmax(180px,.63fr) minmax(210px,.65fr) 18px;gap:18px;align-items:center;text-align:left;line-height:1.45;background:none;border:0;border-radius:0;color:var(--soft);padding:20px 8px;font-weight:400;font-size:15px}
  button.row:hover {background:var(--panel)}
  .task,.progress,.due {display:grid;gap:5px;min-width:0;overflow-wrap:anywhere}
  .task strong {color:var(--ink);font-size:18px;font-weight:600}
  .progress {color:var(--ink)}
  .meter {color:var(--soft);font-size:14px}
  progress {height:6px;width:82px;appearance:none}
  progress::-webkit-progress-bar {background:var(--line);border-radius:4px}
  progress::-webkit-progress-value {background:var(--highlight);border-radius:4px}
  .due {text-align:right;font-variant-numeric:tabular-nums}
  .due b {color:var(--ink)}
  .toggle {display:none}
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
  dialog p {color:var(--soft);font-size:15px;line-height:1.5}
  dialog p.error {color:var(--ink)}
  .link {min-width:44px;background:none;color:var(--ink);padding:6px}
  .link:hover {text-decoration:underline;background:var(--hover)}
  .step {margin-top:8px}
  .step label {min-width:44px;min-height:44px;place-items:center;cursor:pointer}
  summary {cursor:pointer;color:var(--soft);padding:12px 0;min-height:44px;border-top:1px solid var(--line)}
  details label {margin:8px 0}
  input:disabled {opacity:.5;cursor:not-allowed}
  @media(max-width:940px){
    .filters {grid-template-columns:repeat(2,minmax(0,1fr))}
    .row {grid-template-columns:1fr 20px;gap:8px;padding-inline:2px}
    .row svg {grid-area:1/2}
    .progress {display:flex;gap:10px;flex-wrap:wrap;align-items:center;grid-column:1/-1}
    .due {grid-column:1/-1;text-align:left;display:flex;gap:8px;flex-wrap:wrap}
    .campus {display:none}
    .welcome {display:block}
  }
  @media(max-width:540px){
    .filters {grid-template-columns:minmax(0,1fr) auto;gap:8px;margin-top:20px}
    .toggle {display:block}
    .filters select {grid-column:1/-1}
    .filters:not(.expanded) select {display:none}
    .welcome>div:first-child {padding:20px}
    .add {padding:8px 12px}
    form>.top {padding:6px 14px;gap:6px;flex-wrap:wrap}
    form>.top:has(.report) .link {order:1}
    form>.top:has(.report) .assistant {order:2;margin-left:0;max-width:none;flex:1}
    form>.top .report {order:3;flex:1}
    form>.top:has(.report) h2 {width:calc(100% - 54px)}
    h2#edit-title {font-size:22px}
    .assistant {font-size:14px;max-width:104px}
    fieldset {padding:10px 14px 16px}
    .actions {padding:12px 14px;gap:8px;flex-wrap:nowrap}
    .actions button {min-width:0;padding:8px 4px;font-size:14px}
    .actions button.primary {min-width:0}
  }
</style>
