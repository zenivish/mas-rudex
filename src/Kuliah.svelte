<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Remove from './Remove.svelte';
  let removal:Remove;
  import Campus from './lib/components/Campus.svelte';
  import { academicData, kinds, type AcademicData, type Page, type Meeting, type Course, type Room, type Lecturer } from './lib/api/academics';
  import { zones, type Semester } from './lib/api/semesters';

  let {semester, page, navigate, addTask}: {semester: Semester; page: Page; navigate: (page: Page) => void; addTask:(id:string)=>void} = $props();
  const fmt = new Intl.DateTimeFormat('id-ID',{weekday:'long',day:'numeric',month:'short',year:'numeric',timeZone:'UTC'});
  const formatDay=(s:string)=>new Date(stamp(s)).toLocaleDateString('id-ID',{day:'numeric',month:'short',year:'numeric',timeZone:'UTC'});
  const stamp = (s:string) => Date.parse(s+'T00:00:00Z');
  const shift = (s:string,n:number) => new Date(stamp(s)+n*86400000).toISOString().slice(0,10);
  const monday = (s:string) => shift(s,-((new Date(stamp(s)).getUTCDay()+6)%7));
  const pretty = (s:string) => fmt.format(stamp(s));
  const today = $derived(new Intl.DateTimeFormat('sv-SE',{timeZone:semester.time_zone}).format(new Date()));
  const campusDay = $derived(today < semester.starts_on ? semester.starts_on : today > semester.ends_on ? semester.ends_on : today);
  let picked = $state('');
  let selectedDay = $derived(picked || campusDay);
  let week = $derived(monday(selectedDay));
  let days = $derived(week ? Array.from({length:7},(_,i)=>shift(week,i)) : []);
  let info = $state.raw<AcademicData>();
  let visible = $derived(info?.meetings.filter(m=>days.includes(m.day)) ?? []);
  let groups = $derived(days.map(date=>({
    date, group:visible.filter(m=>m.day===date).map(m=>({
      m, c:info!.courses.find(c=>c.id===m.course_id)!, r:info!.rooms.find(r=>r.id===m.room_id)
    }))
  })));
  let entries = $derived(!info ? [] : page==='Mata kuliah'?info.courses:page==='Dosen'?info.lecturers:info.rooms);
  let busy = $state(false);
  let error = $state('');
  let notice = $state('');
  let feedbackPage = $state<Page>();
  let modal = $state<HTMLDialogElement>()!;
  let conflicts = $state<string[]>([]);
  const titles = {course:'mata kuliah',lecturer:'dosen',room:'ruangan',meeting:'pertemuan'};
  type Form = keyof typeof titles;
  let mode = $state<Form>('course');
  let id = $state<string|null>(null);
  let name = $state('');
  let building = $state('');
  let phone = $state('');
  let email = $state('');
  let notes = $state('');
  let credits = $state<number|undefined>();
  let code = $state('');
  let section = $state('');
  let teachers = $state<string[]>([]);
  let subject = $state('');
  let room = $state('');
  let kind = $state<Meeting['kind']>('lecture');
  let day = $state('');
  let start = $state('');
  let end = $state('');
  let repeat = $state(false);
  let until = $state('');
  let restoring = $state(false);
  let count = $derived(repeat && day && until >= day ? Math.floor((stamp(until)-stamp(day))/604800000)+1 : 1);

  const courseName = (c: Course) => c.name + (c.section ? ' · '+c.section : '');
  const roomName = (r: Room) => [r.name,r.building].filter(Boolean).join(' · ');
  const teachersOf = (c: Course) => info?.lecturers.filter(l=>c.lecturer_ids.includes(l.id)).map(l=>l.name).join(', ');

  async function request(change:object|null=null, success='') {
    if (busy) return;
    busy = true;
    feedbackPage = page;
    error = notice = '';
    conflicts = [];
    const editing = modal?.open;
    try {
      const result = await academicData(semester.id, change);
      if ('conflicts' in result) {
        conflicts = result.conflicts;
        await tick();
        modal.querySelector<HTMLElement>('[role=alert]')?.focus();
        return;
      }
      info = result;
      if (editing) {
        if(mode==='meeting') picked=day;
        modal.close();
      }
      notice = success;
    } catch (e) {
      error = typeof e === 'string' ? e : 'Data gagal diproses. Silakan coba kembali.';
    } finally { busy = false; }
  }

  onMount(() => { void request(); });
  function open(type:Form, item?:Course|Lecturer|Room|Meeting) {
    if (!info || busy) return;
    mode = type;
    id = item?.id ?? null;
    error = notice = '';
    conflicts = [];
    name = item && 'name' in item ? item.name : '';
    if (type==='course') {
      const c = item as Course|undefined;
      code = c?.code ?? ''; credits = c?.credits ?? undefined; section = c?.section ?? '';
      teachers = [...(c?.lecturer_ids ?? [])];
    } else if (type==='lecturer') {
      const l = item as Lecturer|undefined;
      email=l?.email ?? '';phone=l?.phone ?? '';notes=l?.notes ?? '';
    } else if (type==='room') {
      building=(item as Room|undefined)?.building ?? '';
    } else {
      const m=item as Meeting|undefined;
      subject=m?.course_id ?? info.courses[0]?.id ?? '';
      room=m?.room_id ?? ''; kind=m?.kind ?? 'lecture';
      day=m?.day ?? selectedDay; start=m?.start ?? '08:00'; end=m?.end ?? '09:40';
      repeat=false; until=semester.ends_on; restoring=m?.cancelled ?? false;
    }
    void tick().then(()=>modal.showModal());
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (mode==='meeting') {
      if (end<=start) {error='Jam selesai harus setelah jam mulai.'; return;}
      const data={id,course_id:subject,room_id:room || null,day,start,end,kind,repeat_until:repeat?until:null};
      void request({action:mode, data, confirmed:conflicts.length>0}, restoring?'Pertemuan dipulihkan.':id?'Pertemuan diperbarui.':count+' pertemuan tersimpan.');
      return;
    }
    const data = mode==='course' ? {id,name,credits:credits??null,code,section,lecturer_ids:teachers}
      : mode==='lecturer' ? {id,name,email,phone,notes} : {id,name,building};
    void request({action:mode,data},name.trim()+' tersimpan.');
  }
  function remove(action:string,itemId:string,label:string) {
    const cancel=action==='cancel';
    if (window.confirm(cancel?'Batalkan '+label+'? Pertemuan lain tetap berjalan.':'Hapus '+label+'? Tindakan ini tidak bisa dibatalkan.')) {
      void request({action,id:itemId},cancel?'Pertemuan dibatalkan.':label+' dihapus.');
    }
  }
  function jump(date:string) {
    if (!date || date < semester.starts_on || date > semester.ends_on) return;
    picked = date;
    notice = error = '';
  }
  let nextMeeting = $derived(info?.meetings.find(m=>!m.cancelled && m.day>days[6]));
  let previousMeeting = $derived(info?.meetings.slice().reverse().find(m=> !m.cancelled && m.day<week));
  let showSchedule = $derived(page==='Jadwal');
  let type = $derived<Form>(page==='Mata kuliah'?'course':page==='Dosen'?'lecturer':page==='Ruangan'?'room':'meeting');
</script>
<Remove bind:this={removal}/>

{#if !info}
  {#if error}<p role="alert">{error}</p><button onclick={()=>request()}>Coba lagi</button>
  {:else}<p role="status">Membuka data kuliah…</p>{/if}
{:else}
  <section class="academic">
    <div class="heading">
      <div>
        <p class="context">{semester.label} · {zones[semester.time_zone]}</p>
        <h1>{showSchedule ? 'Jadwal kuliah' : page}</h1>
      </div>
      {#if !showSchedule || info.courses.length}
        <button disabled={busy} onclick={()=>open(type)}>Tambah {titles[type]}</button>
      {/if}
    </div>
    {#if notice && feedbackPage===page}<p class="feedback" role="status">{notice}</p>{/if}
    {#if error && feedbackPage===page && !modal?.open}<p class="feedback error" role="alert">{error}</p>{/if}
    {#if showSchedule}
      {#if !info.courses.length}
        <div class="guide">
          <div>
            <h2>Mulai dari mata kuliah</h2>
            <p>Tambahkan mata kuliah pertamamu. Setelah itu, tentukan jadwal mingguan atau satu tanggal ujian.</p>
            <button disabled={busy} onclick={()=>open('course')}>Tambah mata kuliah</button>
          </div>
          <div class="illustration"><Campus/></div>
        </div>
      {:else}
        <div class="weekbar">
          <div class="steps">
            <button class="quiet" aria-label="Minggu sebelumnya" disabled={week<=semester.starts_on} onclick={()=>jump(shift(week,-1))}>‹</button>
            <button class="quiet" aria-label="Minggu berikutnya" disabled={days[6]>=semester.ends_on} onclick={()=>jump(shift(week,7))}>›</button>
            <h2>{formatDay(week)} – {formatDay(days[6])}</h2>
          </div>
          <div class="steps">
            {#if campusDay===today}<button class="quiet" onclick={()=>jump(today)}>Hari ini</button>{/if}
            <input aria-label="Lompat ke tanggal" type="date" min={semester.starts_on} max={semester.ends_on}
              value={selectedDay} onchange={e=>jump(e.currentTarget.value)}/>
          </div>
        </div>
        {#if !visible.length}
          <p class="intro">Belum ada pertemuan pada minggu ini.</p>
          {#if nextMeeting}<button class="quiet" onclick={()=>jump(nextMeeting!.day)}>Lihat {pretty(nextMeeting.day)}</button>
          {:else if previousMeeting}<button class="quiet" onclick={()=>jump(previousMeeting!.day)}>Lihat {pretty(previousMeeting.day)}</button>{/if}
        {/if}
        {#each groups as {date,group}}
          {#if group.length}
            <h3>{pretty(date)}{date===today ? ' · Hari ini' : ''}</h3>
            <ul>
            {#each group as {m,c,r} (m.id)}
              <li class={{cancelled:m.cancelled}}>
                <div class="lesson">
                  <div class="times">{m.start} – {m.end}<span>{kinds[m.kind]}</span></div>
                  <div class="detail">
                    <strong>{courseName(c)}</strong>
                    <span>{r ? roomName(r) : 'Ruang belum ditentukan'}{teachersOf(c) ? ' / '+teachersOf(c) : ''}</span>
                    {#if m.cancelled}<span class="flag">Dibatalkan</span>
                    {:else if m.day!==m.slot_date}<span class="flag">Pindahan dari {pretty(m.slot_date)}</span>
                    {:else if m.weekly}<span>Mingguan</span>{/if}
                  </div>
                </div>
                <div class="controls">
                  {#if !m.cancelled}<button class="link" disabled={busy} onclick={()=>remove('cancel',m.id,c.name+' pada '+pretty(m.day)+' '+m.start)}>Batalkan</button>{/if}
                  <button class="quiet" disabled={busy} onclick={()=>open('meeting',m)}>{m.cancelled?'Pulihkan':'Edit'}</button>
                </div>
              </li>
            {/each}
            </ul>
          {/if}
        {/each}
      {/if}
    {:else}
      {#if !entries.length}
        <p class="intro">{page==='Dosen'?'Belum ada dosen. Tambahkan pengajar untuk dipilih saat mengatur mata kuliah.':page==='Ruangan'?'Belum ada ruangan. Tambahkan gedung dan ruang untuk dipakai di jadwal.':'Belum ada mata kuliah di semester ini. Tambahkan kelas dari KRS kamu.'}</p>
      {:else}
        <ul class="directory">
          {#each entries as item (item.id)}
            <li>
              <div class="detail">
                <strong>{'section' in item ? courseName(item) : item.name}</strong>
                {#if 'section' in item}
                  <span>{[item.code,item.credits ? item.credits+' SKS' : '',teachersOf(item)||'Dosen belum dipilih'].filter(Boolean).join(' · ')}</span>
                {:else if 'building' in item}
                  {#if item.building}<span>{item.building}</span>{/if}
                {:else}
                  <span>{[item.email,item.phone].filter(Boolean).join(' · ')}</span>
                  {#if item.notes}<span>{item.notes}</span>{/if}
                {/if}
              </div>
              <div class="controls">
                {#if page==='Mata kuliah'}<button class="link" disabled={busy} onclick={()=>addTask(item.id)}>Catat tugas</button>{/if}
                <button class="link" disabled={busy} onclick={()=>type==='course'?removal.open(semester.id,item.id,()=>request(null,item.name+' dihapus.')):remove('remove_'+type,item.id,item.name)}>Hapus</button>
                <button class="quiet" disabled={busy} onclick={()=>open(type,item)}>Edit</button>
              </div>
            </li>
          {/each}
        </ul>
        {#if page==='Mata kuliah'}<button class="quiet go" onclick={()=>navigate('Jadwal')}>Buka jadwal</button>{/if}
      {/if}
    {/if}
  </section>

  <dialog bind:this={modal} aria-labelledby="form-title" oncancel={e=>{if (busy) e.preventDefault(); else error='';}}>
    <form onsubmit={submit} oninput={()=>{error='';conflicts=[]}}>
      <h2 id="form-title">{mode==='meeting' && restoring ? 'Pulihkan' : id?'Edit':'Tambah'} {titles[mode]}</h2>
      <fieldset disabled={busy}>
        {#if mode==='meeting'}
          {#if id}<p>Perubahan hanya berlaku untuk pertemuan ini.</p>{/if}
          <label>Mata kuliah
            <select bind:value={subject} disabled={!!id} required>
              {#each info.courses as c}<option value={c.id}>{courseName(c)}</option>{/each}
            </select>
          </label>
          <div class="dates">
            <label>Jenis
              <select bind:value={kind}>
                {#each Object.entries(kinds) as [key,label]}<option value={key}>{label}</option>{/each}
              </select>
            </label>
            <label>Ruangan
              <select bind:value={room}>
                <option value="">Belum ditentukan</option>
                {#each info.rooms as r}<option value={r.id}>{roomName(r)}</option>{/each}
              </select>
            </label>
          </div>
          <label>{repeat ? 'Pertemuan pertama':'Tanggal pertemuan'}
            <input type="date" min={semester.starts_on} max={semester.ends_on} required bind:value={day}/>
          </label>
          <div class="dates">
            <label>Mulai ({zones[semester.time_zone]})<input type="time" bind:value={start} required/></label>
            <label>Selesai ({zones[semester.time_zone]})<input type="time" bind:value={end} required/></label>
          </div>
          {#if !id}
            <label class="check"><input type="checkbox" bind:checked={repeat}/>Ulangi setiap minggu</label>
            {#if repeat}
              <label>Ulangi sampai<input type="date" min={day||semester.starts_on} max={semester.ends_on} required bind:value={until}/></label>
              {#if day && until>=day && day>=semester.starts_on && until<=semester.ends_on}
                <p>{count} pertemuan · {pretty(day)} sampai {pretty(shift(day,(count-1)*7))}</p>
              {/if}
            {/if}
          {/if}
        {:else}
          <label>Nama {titles[mode]}<input required maxlength="120" bind:value={name}/></label>
          {#if mode==='course'}
            <label>Kode mata kuliah<input maxlength="32" bind:value={code}/></label>
            <div class="dates">
              <label>Kelas<input maxlength="32" bind:value={section}/></label>
              <label>SKS<input type="number" min="1" step="1" bind:value={credits}/></label>
            </div>
            {#if info.lecturers.length}
              <fieldset class="faculty"><legend>Dosen pengampu</legend>
                {#each info.lecturers as l}
                  <label class="check"><input type="checkbox" value={l.id} bind:group={teachers}/>{l.name}</label>
                {/each}
              </fieldset>
            {:else}<p>Tambahkan pengajar lewat menu Dosen, lalu pilih saat mengedit mata kuliah.</p>{/if}
          {:else if mode==='lecturer'}
            <label>Email<input type="email" bind:value={email} maxlength="254"/></label>
            <label>Nomor kontak<input type="tel" maxlength="40" bind:value={phone}/></label>
            <label>Catatan<textarea bind:value={notes} rows="3" maxlength="2000"></textarea></label>
          {:else}
            <label>Gedung<input maxlength="100" bind:value={building}/></label>
          {/if}
        {/if}
        {#if error}<p role="alert" class="error">{error}</p>{/if}
        {#if conflicts.length}
          <div role="alert" tabindex="-1" class="warning">
            <strong>Jadwal bentrok</strong>
            {#each conflicts as conflict}<p>{conflict}</p>{/each}
            <p>Ubah waktunya atau simpan kedua kelas.</p>
          </div>
        {/if}
        <div class="actions">
          <button class="quiet" type="button" onclick={()=>{error='';modal.close()}}>Batal</button>
          <button class="primary" type="submit">
            {busy?'Menyimpan…':conflicts.length?'Tetap simpan':mode==='meeting' && restoring?'Pulihkan pertemuan':id?'Simpan perubahan':'Simpan '+titles[mode]}
          </button>
        </div>
      </fieldset>
    </form>
  </dialog>
{/if}

<style>
  .heading,.weekbar,.steps,.lesson,.guide,.check {display:flex;align-items:center;gap:16px}
  .heading,.weekbar,.guide {justify-content:space-between}
  .heading h1 {font-size:clamp(2.125rem,4vw,2.875rem)}
  .heading button {flex-shrink:0}
  .heading>div,.detail,.lesson {min-width:0;overflow-wrap:anywhere}
  .context {color:var(--soft);margin:0 0 10px}
  .guide {background:var(--panel);border-radius:16px;overflow:hidden;margin-top:32px}
  .guide>div:first-child {padding:32px 0 32px 34px;max-width:440px}
  .guide p {color:var(--soft);line-height:1.55;margin:14px 0 24px}
  .illustration {width:48%;align-self:end}
  .weekbar,.directory {margin-top:28px;border-top:1px solid var(--line)}
  .weekbar {padding-top:22px;flex-wrap:wrap}
  .steps {gap:10px}
  .steps input {width:auto}
  .steps button[aria-label] {font-size:1.5rem;line-height:1;min-width:44px;padding:6px 10px}
  .steps h2 {font-size:1.3125rem;margin-left:8px}
  h3 {font-size:1rem;color:var(--highlight);font-weight:500;margin:29px 0 0;border-bottom:1px solid var(--line);padding-bottom:12px}
  .lesson {gap:36px}
  .times {font-variant-numeric:tabular-nums;white-space:nowrap;min-width:116px}
  .times span {display:block;color:var(--soft);font-size:0.875rem;margin-top:4px}
  .detail .flag {color:var(--highlight)}
  .cancelled strong {text-decoration:line-through;color:var(--soft)}
  .link {padding:6px;background:none;color:var(--soft)}
  .link:hover {color:var(--highlight);text-decoration:underline}
  dialog p {font-size:0.9375rem;line-height:1.5}
  dialog p:not(.error) {color:var(--soft)}
  dialog fieldset {gap:16px;margin-top:20px}
  dialog .faculty {gap:4px;margin-top:0}
  legend {padding:0 0 6px}
  .check {gap:10px;cursor:pointer;min-height:44px;overflow-wrap:anywhere}
  .check input {width:19px;height:19px;min-height:0;flex-shrink:0;accent-color:var(--highlight);cursor:pointer}
  .warning {padding:14px;background:var(--panel);border-radius:10px;overflow-wrap:anywhere}
  .warning strong {color:var(--highlight)}
  @media(max-width:780px) {
    .heading,.guide {flex-direction:column;align-items:start}
    .guide>div:first-child {padding:24px}
    .illustration {display:none}
    .steps h2 {font-size:1.125rem}
    .lesson {gap:16px}
  }
  @media(max-width:540px) {
    dialog {padding:20px}
    .lesson {align-items:start;flex-direction:column;gap:8px}
    .times span {display:inline;margin-left:12px}
    .controls {justify-content:start}
    .steps {gap:6px;flex-wrap:wrap}
    .steps h2 {margin-left:0;font-size:1rem}
    .weekbar {gap:10px}
  }
</style>
