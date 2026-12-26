<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { activate, desktop, fetchAll, save, zones, type Input, type Semester } from './lib/api/semesters';
  import Campus from './lib/components/Campus.svelte';

  import { invoke } from '@tauri-apps/api/core';
  import Capture from './Capture.svelte';
  import Ai from './Ai.svelte';
  import Data from './Data.svelte';
  import Agenda from './Agenda.svelte';
  import Pengingat from './Pengingat.svelte';
  import Tugas from './Tugas.svelte';
  import Tema from './Tema.svelte';
  import Kuliah from './Kuliah.svelte';
  import { pages, type Page } from './lib/api/academics';

  type Screen = Page | 'Semester' | 'Tugas' | 'Hari ini' | 'Kalender';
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
  let tasks=$state<Tugas>()!;
  async function restored(){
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
    const action=key==='n'?'new':'search';
    if(page==='Tugas')tasks.shortcut(action);
    else if(navigate('Tugas'))taskId=action;
  }

  let courseForTask = $state('');
  function navigate(next: Screen) {
    if (page === next) return;
    if (page === 'Semester' && dirty && !window.confirm('Tinggalkan isian semester yang belum disimpan?')) return;
    if (dirty) { editing = null; values = empty(); }
    error = notice = '';
    courseForTask = '';
    taskId=null;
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
  let links = $derived<Screen[]>(['Hari ini','Tugas','Kalender',...(active?['Jadwal' as const]:[]),'Semester']);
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
      if (!desktop) throw 'Buka aplikasi Mas Rudex di Windows untuk mengakses data lokal.';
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
      notice = item.label + ' sekarang aktif.';
    } catch (e) { error = message(e); }
    finally { busy = false; }
  }
</script>
<svelte:window onkeydown={shortcut}/>

<header><div class="bar wrap">
  <div class="brand"><span class="brandmark" aria-hidden="true"><i></i><i></i><i></i></span>Mas Rudex</div>
  {#if ready}
    <nav aria-label="Perkuliahan">
      {#each links as item}
        <button disabled={busy} aria-current={page===item || (item==='Jadwal'&&inClass)?'page':undefined}
          onclick={()=>navigate(item)}>{item==='Jadwal'?'Kuliah':item}</button>
      {/each}
    </nav>
  {/if}
  <div class="tools">{#if ready}<Ai bind:this={ai}/><Data bind:this={panel} disabled={busy||loading} {dirty} {restored}/><Pengingat bind:missed bind:messages/>{/if}<Tema/></div>
</div></header>

<Capture bind:this={capture} {active} setup={()=>ai.open()} refresh={restored}/>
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
      <div class="missed" role="status"><span>{missed} pengingat terlewat saat aplikasi tidak aktif.</span><button class="quiet" onclick={()=>missed=0}>Tutup</button></div>
    {/if}
    <Agenda capture={()=>capture.open()} hasSemesters={items.length>0} bind:guideHidden openData={()=>panel.open()} bind:selected={calendarDay} semester={active} calendar={page==='Kalender'} {navigate} openTask={id=>{navigate('Tugas');taskId=id}}/>
  {:else if page==='Tugas'}
    <Tugas setup={()=>ai.open()} capture={()=>capture.open()} bind:this={tasks} semester={active} {navigate} courseId={courseForTask} openId={taskId}/>
  {:else if active && page !== 'Semester'}
    <nav class="academic-nav" aria-label="Data kuliah">
      {#each pages as item}<button aria-current={page===item?'page':undefined} onclick={()=>navigate(item)}>{item}</button>{/each}
    </nav>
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
              </div>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}
</main>
<style>
  @media(min-width:861px) and (max-height:800px){
    main.wrap {padding-top:28px;padding-bottom:24px}
    .bar {min-height:68px;padding-block:10px}
    .academic-nav {margin-bottom:14px}
  }
  .tools,.missed {display:flex;align-items:center;gap:10px}
  .missed {overflow-wrap:anywhere;line-height:1.55;justify-content:space-between;background:var(--panel);padding:12px 16px;margin-bottom:20px;border-radius:10px}
  .academic-nav {margin-bottom:26px}
  @media(max-width:660px) {
    .academic-nav {grid-template-columns:repeat(2,minmax(0,1fr))}
    .tools {gap:6px}
    .brand {font-size:19px;gap:6px}
    .brandmark {width:26px;height:26px}
    .bar nav {display:flex;justify-content:space-between;gap:2px}
    .bar nav button {font-size:clamp(12px,3.6vw,15px);padding-inline:3px}
  }
  @media(max-width:410px) {
    .brandmark {display:none}
    .brand {font-size:17px}
    .tools {gap:5px}
  }
</style>
