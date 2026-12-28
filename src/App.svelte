<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { activate, desktop, fetchAll, save, zones, type Input, type Semester } from './lib/api/semesters';
  import Campus from './lib/components/Campus.svelte';

  import { invoke } from '@tauri-apps/api/core';
  import Capture from './Capture.svelte';
  import Agent from './Agent.svelte';
  import Remove from './Remove.svelte';
  import Ai from './Ai.svelte';
  import Data from './Data.svelte';
  import Agenda from './Agenda.svelte';
  import Pengingat from './Pengingat.svelte';
  import Tugas from './Tugas.svelte';
  import Tema from './Tema.svelte';
  import Kuliah from './Kuliah.svelte';
  import { MessageCircle, Calendar, SquareCheck, CalendarDays, CalendarClock, BookOpen, Users, DoorClosed, Layers, Search, ChevronsLeft, ChevronsRight, GraduationCap, ChevronDown, HardDrive, Settings, Menu, Plus, ScanText, X, Palette, Cpu } from '@lucide/svelte';
  import type { Board, Proposal } from './lib/api/tasks';
  import { pages, type Page } from './lib/api/academics';

  type Screen = Page | 'Semester' | 'Tugas' | 'Hari ini' | 'Kalender' | 'Agen akademik';
  let page = $state<Screen>('Hari ini');
  let guideHidden=$state(false);
  let calendarDay = $state('');
  let taskId = $state<string|null>(null);
  let inClass = $derived(pages.some(p=>p===page));
  let missed=$state(0);
  let messages=$state<string[]>([]);
  let panel=$state<Data>()!;
  let capture=$state<Capture>()!;
  let ai=$state<Ai>()!;
  let agent=$state<Agent>();
  let turns=$state<{question:string;answer:string}[]>([]);
  let removal=$state<Remove>()!;
  let proposal=$state<Proposal>();
  async function removed(){
    turns=[];
    calendarDay='';
    guideHidden=false;
    messages=[];
    missed=0;
    await load();
    notice='Semester dihapus.';
  }
  function review(plan:Proposal){
    if(page==='Tugas')tasks.review(plan);
    else if(navigate('Tugas'))proposal=plan;
  }
  let tasks=$state<Tugas>()!;
  async function restored(){
    turns=[];
    messages=[];
    missed=0;
    calendarDay='';
    guideHidden=false;
    navigate('Hari ini');
    await load();
  }
  function shortcut(event:KeyboardEvent) {
    if(!ready || busy || loading || event.defaultPrevented || !event.ctrlKey || event.altKey || event.metaKey ||
      event.isComposing || document.querySelector('dialog[open]')) return;
    const key=event.key.toLowerCase();
    if(event.shiftKey && key==='d') {
      event.preventDefault();
      if(!event.repeat)panel.open();
      return;
    }
    if(event.shiftKey || (key!=='k' && key!=='n'))return;
    event.preventDefault();
    if(event.repeat)return;
    if(key==='n') openTask('new');
    else show('Cari');
  }

  let courseForTask = $state('');
  function navigate(next: Screen) {
    if (page === next) return;
    if (page === 'Semester' && dirty && !window.confirm('Tinggalkan isian semester yang belum disimpan?')) return;
    if (dirty) { editing = null; values = empty(); }
    error = notice = '';
    courseForTask = '';
    taskId=null;
    proposal=undefined;
    if (next==='Semester') calendarDay='';
    page = next;
    return true;
  }

  const empty = (): Input => ({ label: '', starts_on: '', ends_on: '', time_zone: 'Asia/Jakarta' });
  const format = new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' });
  const dateText = (day: string) => format.format(new Date(day + 'T00:00:00Z'));
  const range = (item: Semester) => dateText(item.starts_on) + ' – ' + dateText(item.ends_on);
  let items = $state<Semester[]>([]);
  let active = $derived(items.find(item => item.state === 'active'));
  const primary = ['Hari ini','Tugas','Kalender','Agen akademik'] as const;
  const icons = {'Agen akademik':MessageCircle,'Hari ini':Calendar,Tugas:SquareCheck,Kalender:CalendarDays,Jadwal:CalendarClock,'Mata kuliah':BookOpen,Dosen:Users,Ruangan:DoorClosed,Semester:Layers};
  let academic = $derived<Screen[]>(active?[...pages,'Semester']:['Semester']);
  let collapsed = $state(false);
  let theme = $state<Tema>()!;
  let picker: HTMLDialogElement;
  let mode = $state<'Cari'|'Pengaturan'|'Menu'|'Catat'>('Cari');
  let query = $state('');
  let searchError = $state('');
  let index = $state(0);
  let found = $state.raw<Board>();
  function visit(item:Screen) {
    if(item==='Hari ini') calendarDay='';
    navigate(item);
    window.scrollTo(0,0);
  }
  function openTask(id:string){
    if(page==='Tugas') tasks?.jump(id);
    else if(navigate('Tugas')) taskId=id;
  }
  const settings=[
    {label:'Tema',icon:Palette,run:()=>theme.open()},
    {label:'Pengaturan AI',icon:Cpu,run:()=>ai.open()},
    {label:'Data dan cadangan',icon:HardDrive,run:()=>panel.open()}
  ];
  function assist(){
    if(page==='Agen akademik'||navigate('Agen akademik'))capture.open();
  }
  async function captured(answer:string){
    const before=active?.id;
    await load();
    if(before!==active?.id)turns=[];
    turns=[...turns.slice(-39),{question:'',answer}];
  }
  const create=[
    {label:'Catat tugas',icon:Plus,run:()=>openTask('new')},
    {label:'Dibantu AI',icon:ScanText,run:assist}
  ];
  type Action = {label:string;hint?:string;icon:typeof Search;run:()=>void};
  let commands=$derived.by(()=>{
    if(mode==='Pengaturan')return settings as Action[];
    if(mode==='Catat')return create as Action[];
    const routes=(mode==='Menu'?academic:[...primary,...academic]).map(item=>({label:item,icon:icons[item],run:()=>visit(item)}));
    if(mode==='Menu')return [{label:'Cari',icon:Search,run:()=>show('Cari')},...routes,...create,...settings] as Action[];
    const courses=new Map(found?.courses);
    const term=query.trim().toLowerCase();
    const list:Action[]=[...routes,...create,...settings];
    for(const task of found?.tasks??[]) list.push({label:task.title,hint:courses.get(task.course_id??'')??'Draf',icon:SquareCheck,run:()=>openTask(task.id)});
    return list.filter(x=>(x.label+' '+(x.hint??'')).toLowerCase().includes(term)).slice(0,50);
  });
  async function show(next:typeof mode){
    mode=next;
    index=0;
    query=searchError='';
    found=undefined;
    await tick();
    if(!picker.open)picker.showModal();
    picker.scrollTop=0;
    if(next!=='Cari')return;
    picker.querySelector('input')?.focus();
    try{found=await invoke<Board>('task_data',{semesterId:active?.id??null,change:null})}
    catch{searchError='Daftar tugas belum bisa dibuka.'}
  }
  function run(command:Action){
    picker.close();
    command.run();
  }
  function select(event:KeyboardEvent){
    if(event.isComposing||!commands.length)return;
    if(event.key==='Enter'){event.preventDefault();return run(commands[index])}
    if(!['ArrowDown','ArrowUp'].includes(event.key))return;
    event.preventDefault();
    index=(index+(event.key==='ArrowDown'?1:-1)+commands.length)%commands.length;
    document.getElementById('result-'+index)?.scrollIntoView({block:'nearest'});
  }
  let values = $state<Input>(empty());
  let editing = $state<string | null>(null);
  let loading = $state(true);
  let ready = $state(false);
  let busy = $state(false);
  let error = $state('');
  let notice = $state('');
  let nameField = $state<HTMLInputElement>();
  let endField = $state<HTMLInputElement>();
  let dirty = $derived(Boolean(values.label || values.starts_on || values.ends_on || values.time_zone !== 'Asia/Jakarta'));
  const message = (e: unknown) => typeof e === 'string' ? e : 'Data semester belum bisa diakses. Coba lagi.';

  async function load() {
    loading = true;
    error = '';
    try {
      if (!desktop) throw 'Buka aplikasi Mas Rudex untuk mengakses data lokal.';
      items = await fetchAll();

      ready = true;
    } catch (e) { error = message(e); }
    finally { loading = false; }
  }
  onMount(() => { void load(); });

  async function edit(item?: Semester) {
    if (item && dirty && !window.confirm('Ganti isian yang belum disimpan?')) return;
    editing = item?.id ?? null;
    values = item ? {
      label: item.label, starts_on: item.starts_on, ends_on: item.ends_on, time_zone: item.time_zone
    } : empty();
    error = notice = '';
    await tick();
    nameField?.focus();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy || !ready) return;
    error = notice = '';
    if (!values.label.trim()) {
      error = 'Isi nama semester terlebih dahulu.';
      nameField?.focus();
      return;
    }
    if (values.ends_on < values.starts_on) {
      error = 'Tanggal selesai tidak boleh sebelum tanggal mulai.';
      endField?.focus();
      return;
    }
    busy = true;
    try {
      items = await save(editing, $state.snapshot(values));
      notice = values.label.trim() + (editing ? ' berhasil diperbarui.' : ' tersimpan di perangkat ini.');
      editing = null;
      values = empty();
    } catch (e) { error = message(e); }
    finally { busy = false; }
  }

  async function archive(item:Semester) {
    if (busy) return;
    error=notice='';
    busy=true;
    try {
      const expected=await invoke<number>('unfinished',{id:item.id});
      if (!window.confirm('Arsipkan '+item.label+'? Ada '+expected+' tugas yang belum dikumpulkan. Agenda dan pengingat semester ini akan berhenti. Kamu bisa mengaktifkannya lagi.')) return;
      turns=[];
      items=await invoke<Semester[]>('archive_semester',{id:item.id,expected});
      notice=item.label+' masuk arsip.';
    } catch(e) {error=message(e);}
    finally {busy=false;}
  }

  async function choose(item: Semester) {
    if (busy) return;
    error = notice = '';
    busy = true;
    try {
      items = await activate(item.id);
      turns=[];
      notice = item.label + ' sekarang aktif.';
    } catch (e) { error = message(e); }
    finally { busy = false; }
  }
</script>
<svelte:window onkeydown={shortcut}/>

{#snippet logo()}
  <div class="brand"><span class="brandmark" aria-hidden="true"><i></i><i></i><i></i></span>Mas Rudex</div>
{/snippet}
{#snippet link(item:Screen,Icon:typeof Search)}
  <button disabled={busy} aria-current={page===item?'page':undefined} aria-label={item} title={item} onclick={()=>visit(item)}>
    <Icon size={21}/><span>{item==='Agen akademik'?'Agen AI':item}</span>
  </button>
{/snippet}

<div class={{shell:true,collapsed}}>
  <aside>
    <div class="identity">
      {@render logo()}
      <button class="plain" title={collapsed?'Buka navigasi':'Ringkas navigasi'} aria-label={collapsed?'Buka navigasi':'Ringkas navigasi'} onclick={()=>collapsed=!collapsed}>
        {#if collapsed}<ChevronsRight/>{:else}<ChevronsLeft/>{/if}
      </button>
    </div>
    {#if ready}
      <nav aria-label="Perkuliahan">
        <button class="find" title="Cari (Ctrl + K)" aria-label="Cari" aria-keyshortcuts="Control+k" onclick={()=>show('Cari')}><Search size={20}/><span>Cari</span><kbd>Ctrl K</kbd></button>
        {#each primary as item}{@render link(item,icons[item])}{/each}
        <small>Akademik</small>
        {#each academic as item}{@render link(item,icons[item])}{/each}
        <div class="spacer"></div>
        <button title="Pengaturan" aria-label="Pengaturan" onclick={()=>show('Pengaturan')}><Settings size={21}/><span>Pengaturan</span></button>
        <button title="Data dan cadangan" aria-label="Data dan cadangan" class="local" onclick={()=>panel.open()}><HardDrive size={19}/><span>Tersimpan lokal</span></button>
      </nav>
    {/if}
  </aside>
  <header class="wrap">
    {@render logo()}
    {#if ready}
      <button class="plain semester" disabled={busy} onclick={()=>visit('Semester')}><GraduationCap/><span>{active?.label??'Semester'}</span><ChevronDown size={17}/></button>
      <div class="tools">
        <button class="plain scan" onclick={assist} title="Catat dari teks, gambar, atau PDF"><ScanText size={19}/>Dibantu AI</button>
        <Pengingat bind:missed bind:messages/>
        <button class="add" aria-keyshortcuts="Control+n" disabled={busy} onclick={()=>openTask('new')} title="Catat tugas (Ctrl + N)"><Plus size={20}/>Catat tugas</button>
        <button class="mobile-add" disabled={busy} aria-label="Catat" onclick={()=>show('Catat')}><Plus/></button>
      </div>
    {/if}
  </header>
  {#if ready}
    <nav class="bottom" aria-label="Navigasi utama">
      {#each primary as item}{@render link(item,icons[item])}{/each}
      <button aria-current={academic.includes(page)?'page':undefined} onclick={()=>show('Menu')}><Menu size={21}/>Menu</button>
    </nav>
    <Remove bind:this={removal}/>
    <Ai bind:this={ai} changed={()=>agent?.refreshProfile()}/><Data bind:this={panel} disabled={busy||loading} {dirty} {restored}/>
  {/if}
  <Tema bind:this={theme}/>
  <dialog bind:this={picker} aria-label={mode}>
    <div class="tools">
      {#if mode==='Cari'}
        <input type="search" aria-label="Cari tugas atau menu" placeholder="Cari tugas, mata kuliah, atau menu" bind:value={query} oninput={()=>index=0} onkeydown={select}/>
      {:else}<h2>{mode}</h2>{/if}
      <button class="plain" aria-label="Tutup" onclick={()=>picker.close()}><X size={19}/></button>
    </div>
    {#if searchError}<p role="alert">{searchError}</p>{/if}
    {#each commands as command,i}
      <button class={{plain:true,result:true,current:mode==='Cari'&&index===i}} id={'result-'+i} onclick={()=>run(command)}>
        <command.icon size={19}/>{command.label}{#if command.hint}<span>{command.hint}</span>{/if}
      </button>
    {:else}<p role="status">Tidak ada hasil untuk “{query}”.</p>{/each}
  </dialog>

<Capture bind:this={capture} {active} setup={()=>ai.open()} refresh={captured}/>
<main class="wrap">
  {#if messages.length}
    <div class="missed" role="status">
      <div>{#each messages as msg}<p>{msg}</p>{/each}</div>
      <button class="quiet" onclick={()=>messages=[]}>Tutup</button>
    </div>
  {/if}
  {#if loading}
    <p role="status">Membuka semester dari perangkat ini…</p>
  {:else if !ready}
    <section class="failure"><h1>Data belum terbuka</h1><p role="alert">{error}</p>
      {#if desktop}<button onclick={load}>Coba lagi</button>{/if}
    </section>
  {:else if page==='Hari ini' || page==='Kalender'}
    {#if missed && page==='Hari ini'}
      <div class="missed" role="status"><span>{missed} pengingat terjadwal saat aplikasi tidak aktif.</span><button class="quiet" onclick={()=>missed=0}>Tutup</button></div>
    {/if}
    <Agenda capture={assist} hasSemesters={items.length>0} bind:guideHidden openData={()=>panel.open()} bind:selected={calendarDay} semester={active} calendar={page==='Kalender'} {navigate} {openTask}/>
  {:else if page==='Agen akademik'}
    <Agent attach={(seed,file,instruction)=>capture.open(seed,file,instruction)} bind:this={agent} bind:turns semester={active} setup={()=>ai.open()} {review} {openTask}/>
  {:else if page==='Tugas'}
    <Tugas setup={()=>ai.open()} bind:this={tasks} semester={active} {navigate} courseId={courseForTask} openId={taskId} {proposal}/>
  {:else if active && page !== 'Semester'}
    <Kuliah semester={active} {page} {navigate} addTask={id=>{navigate('Tugas');courseForTask=id}}/>
  {:else}
    <div class="layout">
      <section class="summary">
        <h1>{active ? 'Semester aktif' : 'Semester pertama'}</h1>
        <p class="intro">{active ? 'Pilih semester yang sedang kamu jalani dari daftar di bawah.' : 'Mulai dengan nama semester dan rentang tanggal perkuliahan di kampusmu.'}</p>
        <div class="scene">
          <Campus/>
          {#if active}
            <div class="caption">
              <h2>{active.label}</h2>
              <p>{range(active)} · {zones[active.time_zone]}</p>
            </div>
          {/if}
        </div>
        {#if active}<button class="quiet go" disabled={busy} onclick={() => navigate('Jadwal')}>Buka jadwal</button>{/if}
      </section>
      <form onsubmit={submit}>
        <h2>{editing ? 'Edit semester' : active ? 'Tambah semester' : 'Buat semester'}</h2>
        <fieldset disabled={busy}>
          <label>Nama semester
            <input bind:this={nameField} bind:value={values.label} placeholder="Contoh: Semester 2 Genap 2026/2027" maxlength="80" required/>
          </label>
          <div class="dates">
            <label>Tanggal mulai<input type="date" max="9999-12-31" bind:value={values.starts_on} required /></label>
            <label>Tanggal selesai<input type="date" max="9999-12-31" bind:this={endField} bind:value={values.ends_on} required /></label>
          </div>
          <label>Zona waktu kampus
            <select bind:value={values.time_zone}>
              <option value="Asia/Jakarta">WIB · Jakarta (UTC+7)</option>
              <option value="Asia/Makassar">WITA · Makassar (UTC+8)</option>
              <option value="Asia/Jayapura">WIT · Jayapura (UTC+9)</option>
            </select>
          </label>
          <div class="actions">
            {#if editing}<button class="quiet" type="button" onclick={() => edit()}>Batal</button>{/if}
            <button class="primary" type="submit">{busy ? 'Menyimpan…' : editing ? 'Simpan perubahan' : 'Simpan semester'}</button>
          </div>
        </fieldset>
        {#if error}<p class="feedback error" role="alert">{error}</p>{/if}
        <p class="feedback" role="status">{notice}</p>
      </form>
    </div>
    {#if items.length}
      <section class="history">
        <h2>Daftar semester</h2>
        <ul>
          {#each items as item (item.id)}
            <li>
              <div class="detail"><strong>{item.label}</strong><span>{range(item)} · {zones[item.time_zone]}</span></div>
              <div class="controls">
                {#if item.state === 'active'}<span class="active">Aktif</span>
                {:else if item.state === 'planned'}<button class="quiet" disabled={busy} onclick={() => choose(item)} aria-label={'Aktifkan ' + item.label}>Aktifkan</button>
                {:else}<span>Arsip</span><button class="quiet" disabled={busy} onclick={()=>choose(item)} aria-label={'Aktifkan kembali '+item.label}>Aktifkan kembali</button>{/if}
                {#if item.state!=='archived'}<button class="quiet" disabled={busy||editing===item.id} onclick={()=>archive(item)} aria-label={'Arsipkan '+item.label}>Arsipkan</button>{/if}
                {#if item.state !== 'archived'}<button class="quiet" disabled={busy || editing === item.id} onclick={() => edit(item)} aria-label={'Edit ' + item.label}>{editing === item.id ? 'Sedang diedit' : 'Edit'}</button>{/if}
                <button class="quiet" disabled={busy||dirty||editing===item.id} title={dirty?'Simpan atau batalkan edit semester dulu':undefined} aria-label={'Hapus '+item.label} onclick={()=>removal.open(item.id,null,removed)}>Hapus</button>
              </div>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}
</main>
</div>
<style>
  .shell:has(:global(.chat)) main.wrap {padding-block:0}
  .shell {--rail:clamp(14.5rem,20vw,17rem);padding-left:var(--rail)}
  .collapsed {--rail:74px}
  aside {position:fixed;inset:0 auto 0 0;width:var(--rail);background:color-mix(in srgb,var(--ink) 2%,var(--bg));border-right:1px solid var(--line);padding:0 13px 12px;overflow:auto;display:flex;flex-direction:column}
  .identity,header,.tools,button,.missed {display:flex;align-items:center;gap:10px}
  .identity,header {justify-content:space-between;min-height:74px}
  .identity {padding-left:6px;gap:0}
  .brand {font-size:clamp(1.25rem,1.8vw,1.625rem);font-weight:600;letter-spacing:-.04em;white-space:nowrap}
  .brandmark i:last-child {transform:rotate(-12deg)}
  .brandmark i:first-child {transform:none}
  button {justify-content:center;min-height:42px;border-radius:7px}
  button :global(svg) {flex-shrink:0;stroke-width:1.7}
  .plain {color:var(--ink);background:transparent;border:none;font-weight:500;padding:8px;min-width:42px}
  .plain:hover,.current {background:var(--hover);box-shadow:none}
  aside nav {flex:1;flex-wrap:nowrap;display:flex;flex-flow:column;justify-content:start;gap:3px;padding-top:12px}
  aside nav button {gap:12px;justify-content:start;padding:8px 13px;min-height:46px;font-size:0.9375rem}
  aside nav button[aria-current] {background:color-mix(in srgb,var(--highlight) 10%,transparent)}
  small,.local,.find,.scan {color:var(--soft)}
  .find {margin:0 0 16px;border:1px solid var(--line);background:var(--bg)}
  kbd {margin-left:auto;font:inherit;font-size:0.75rem;border:1px solid var(--line);border-radius:5px;padding:2px 5px;background:var(--hover)}
  small {margin:20px 14px 5px;font-size:0.8125rem;font-weight:500}
  .spacer {flex:1;min-height:26px;border-bottom:1px solid var(--line);margin:0 6px 6px}
  .local {font-size:0.875rem}
  .collapsed aside span,.collapsed aside kbd,.collapsed aside .brand,.collapsed aside small,header .brand,.bottom,.mobile-add {display:none}
  .collapsed aside button,.collapsed .identity {justify-content:center;padding:0}
  .collapsed .find {margin-inline:0}
  .collapsed aside nav button:nth-child(5) {margin-top:18px}
  @media(max-height:745px) {
    aside nav button {min-height:44px}
    small {margin-top:14px}
    .find {margin-bottom:10px}
  }
  .semester {font-size:1.0625rem;min-width:0}
  .semester span {white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .tools {flex-shrink:0}
  .tools :global(.bell) {border:none}
  .scan {font-size:0.875rem}
  .history li {flex-wrap:wrap}
  .history .controls {margin-left:auto}
  .add {padding:8px 14px;gap:7px}
  .missed {overflow-wrap:anywhere;line-height:1.55;justify-content:space-between;background:var(--panel);padding:12px 16px;margin-bottom:20px;border-radius:10px}
  dialog {overflow-wrap:anywhere;padding:14px}
  dialog .tools {position:sticky;top:-14px;background:var(--bg);justify-content:space-between;padding:12px 4px;margin-top:-10px;z-index:1}
  .result {scroll-margin-top:80px;width:100%;justify-content:start;text-align:left;padding:10px}
  .result span {margin-left:auto;color:var(--soft);font-size:0.875rem}
  @media(max-width:1000px){
    .shell {padding-left:0;padding-bottom:calc(74px + env(safe-area-inset-bottom))}
    aside,.semester,.scan,.add {display:none}
    header .brand,.mobile-add {display:flex}
    .mobile-add {padding:0;width:44px;min-height:44px}
    header {min-height:66px;padding-top:env(safe-area-inset-top)}
    nav.bottom {position:fixed;display:grid;grid-template-columns:repeat(5,minmax(0,1fr));bottom:0;left:0;background:var(--bg);z-index:5;border-top:1px solid var(--line);padding:6px 0 calc(6px + env(safe-area-inset-bottom));gap:2px}
    nav.bottom button {font-size:min(4vw,clamp(0.75rem,3.1vw,0.8125rem));overflow-wrap:anywhere;min-width:0;flex-direction:column;gap:4px;padding:5px 0;background:none}
    .bottom button[aria-current] {color:var(--highlight);background:var(--panel)}
  }
</style>
