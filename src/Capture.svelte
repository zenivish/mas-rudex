<script lang="ts">
  import {tick} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';
  import {zones,type Semester,type Input} from './lib/api/semesters';
  import {academicData,kinds,type Course} from './lib/api/academics';
  import {readSource,checkDates,shift,firstDate,weekdays,type Draft,type Profile,type Report} from './lib/capture';

  let {active,setup,refresh}:{active?:Semester;setup:()=>void;refresh:()=>Promise<void>}=$props();
  let dialog:HTMLDialogElement;
  let picker=$state<HTMLInputElement>()!;
  let heading:HTMLHeadingElement;
  let profile=$state<Profile|null>(null);
  let file=$state<File>();
  let images=$state.raw<string[]>([]);
  let text=$state('');
  let reference=$state('');
  let working=$state('');
  let error=$state('');
  let draft=$state<Draft>();
  let report=$state<Report>();
  let target=$state('active');
  let info=$state<Input>({label:'',starts_on:'',ends_on:'',time_zone:'Asia/Jakarta'});
  let original:Input;
  let existing=$state.raw<Course[]>([]);
  let range=$derived(target==='active' && active?active:info);
  let hasCourses=$derived(draft?.courses.some(c=>c.name.trim() || c.meetings.length || c.lecturers.some(l=>l.trim())));
  let mode=$derived(target==='new'||target==='update');
  let step=$derived(report && !report.conflicts.length?'done':draft?'review':'source');
  let generation=0;
  let visual=$state(false);
  let weekCount=$derived(range.starts_on&&range.ends_on&&range.ends_on>=range.starts_on?
    Math.ceil(((Date.parse(range.ends_on)-Date.parse(range.starts_on))/86400000+1)/7):0);

  function reset(){
    generation++;
    draft=report=file=undefined;
    profile=null;
    text=error=working='';
    images=[];existing=[];visual=false;
  }

  function close(){
    if(working==='Menyimpan…')return;
    if(step==='review' && !window.confirm('Tutup dan buang hasil yang belum disimpan?'))return;
    dialog.close();
    reset();
  }

  async function perform(label:string,work:(id:number)=>Promise<void>){
    if(working)return;
    const id=generation;
    working=label;
    error='';
    void tick().then(()=>dialog.querySelector('[role=status]')?.scrollIntoView({block:'nearest'}));
    try {await work(id)}
    catch(e){if(id===generation)error=typeof e==='string'?e:'Sumber belum bisa dibaca. Pilih file lain atau tempel teksnya.'}
    finally {if(id===generation)working=''}
    await tick();
    if(id!==generation)return;
    if(error || report?.conflicts.length)dialog.querySelector<HTMLElement>('[role=alert]')?.focus();
    else if(step!=='source'){dialog.scrollTop=0;heading.focus()}
  }

  export function open(){
    reset();
    reference=new Intl.DateTimeFormat('sv-SE',{timeZone:active?.time_zone}).format(new Date());
    dialog.showModal();
    dialog.scrollTop=0;
    void perform('Memeriksa profil…',async id=>{
      const p=await invoke<Profile|null>('ai_setup',{request:{action:'status'}});
      if(id===generation)profile=p;
    });
  }

  function read(f:File,asImage=false){
    if(text.trim() && !window.confirm('Ganti teks saat ini dengan isi file yang dipilih?'))return;
    void perform('Membaca file di perangkat…',async id=>{
      const data=await readSource(f,asImage);
      if(id!==generation)return;
      text=data.text;
      images=data.images;
      file=f;
      visual=asImage;
    });
  }

  function duration(){
    if(draft && draft.weeks>0 && draft.weeks<=53 && info.starts_on)
      info.ends_on=shift(info.starts_on,draft.weeks*7-1);
  }

  function analyze(){
    if(!profile || (!text.trim()&&!images.length) || !reference)return;
    void perform('AI sedang membaca sumber. Proses bisa memakan waktu hingga 3 menit.',async id=>{
      const source={profile:$state.snapshot(profile),reference,text,images};
      const data=await invoke<Draft>('ai_setup',{request:{action:'extract',source}});
      if(id!==generation)return;
      if(active){
        const campus=await academicData(active.id);
        if(id!==generation)return;
        if('courses' in campus)existing=campus.courses;
      }
      checkDates(data);
      const zone=(Object.keys(zones) as (keyof typeof zones)[]).find(k=>zones[k]===data.zone || k===data.zone);
      info={label:data.label,starts_on:data.starts_on,ends_on:data.ends_on,time_zone:zone??active?.time_zone??'Asia/Jakarta'};
      original={...info};
      draft=data;
      if(!info.ends_on)duration();
      target=active?'active':hasCourses||data.starts_on||data.label||data.weeks?'new':'draft';
      report=undefined;
    });
  }

  function selectTarget(){
    if(target==='new' && draft){
      info={...original};
      if(!info.ends_on)duration();
    }
    if(target==='update' && active && draft){
      info={label:active.label,starts_on:draft.starts_on||active.starts_on,ends_on:draft.ends_on||active.ends_on,time_zone:active.time_zone};
      if(!draft.ends_on)duration();
    }
    report=undefined;
  }

  function changed(){ report=undefined;error='' }

  function save(confirmed=false){
    if(!draft)return;
    void perform('Menyimpan…',async id=>{
      const copy:Draft=$state.snapshot(draft!);
      if(!copy.courses.length&&!mode)throw 'Pilih data yang ingin disimpan.';
      if(target==='draft' && hasCourses)throw 'Pilih semester untuk menyimpan mata kuliah dan jadwal.';
      for(const c of copy.courses){
        c.lecturers=c.lecturers.map(s=>s.trim()).filter(Boolean);
        if(!c.name.trim()&&!c.tasks.length)throw 'Lengkapi nama mata kuliah atau hapus entri kosong.';
        for(const m of c.meetings){
          if(m.building.trim()&&!m.room.trim())throw 'Lengkapi ruangan untuk '+c.name+' atau kosongkan gedung.';
          m.day=firstDate(m.day,range.starts_on);
          if(!m.day||!m.start||!m.end)throw 'Lengkapi hari, jam mulai, dan jam selesai untuk '+c.name+'.';
        }
        for(const t of c.tasks){
          t.checklist=t.checklist.map(s=>s.trim()).filter(Boolean);
          if(!c.name.trim() && t.due)throw 'Isi mata kuliah untuk tugas bertenggat atau kosongkan tenggat agar tersimpan sebagai draf.';
        }
      }
      const result=await invoke<Report>('save_capture',{draft:copy,target:target==='active'||target==='update'?active?.id:null,
        semester:mode?$state.snapshot(info):null,confirmed});
      if(id!==generation)return;
      report=result;
      if(!report.conflicts.length){
        draft=undefined;
        text='';images=[];file=undefined;
        await refresh();
      }
    });
  }
</script>

<dialog bind:this={dialog} aria-labelledby="capture-title" oncancel={e=>{e.preventDefault();close()}}>
  <h2 id="capture-title" bind:this={heading} tabindex="-1">{step==='done'?'Catatan tersimpan':step==='review'?'Periksa catatan':'Catat dengan AI'}</h2>
  {#if step==='done' && report}
    <p>{report.planned?'Buka Semester untuk mengaktifkan semester baru.':report.semester?'Data semester sudah disimpan.':'Data baru di perangkat ini'}</p>
    <dl>
      {#each [['Mata kuliah',report.courses],['Dosen',report.lecturers],['Ruangan',report.rooms],['Pertemuan',report.meetings],['Tugas',report.tasks]] as row}
        <div class="line"><dt>{row[0]}</dt><dd>{row[1]}</dd></div>
      {/each}
    </dl>
    {#if report.skipped}<p>{report.skipped} pertemuan atau tugas yang sama dilewati.</p>{/if}
  {:else if draft}
    <p>{draft.courses.length} bagian · {draft.courses.reduce((n,c)=>n+c.meetings.length,0)} jadwal · {draft.courses.reduce((n,c)=>n+c.tasks.length,0)} tugas</p>
    <p>Cek nama, jam, dan tenggat. Hapus bagian yang tidak kamu perlukan.</p>
    {#each draft.notes as note}<p class="note">{note}</p>{/each}
    <details>
      <summary>Lihat sumber</summary>
      {#if text}<p class="source">{text}</p>{/if}
      {#each images as src,i}<img alt={'Gambar sumber '+(i+1)} src={'data:image/jpeg;base64,'+src}/>{/each}
    </details>
    <fieldset disabled={!!working} oninput={changed}>
      <label>Simpan ke
        <select bind:value={target} onchange={selectTarget}>
          {#if active}
            <option value="active">{active.label} · aktif</option>
            <option value="update">Perbarui tanggal semester aktif</option>
          {/if}
          <option value="new">Semester baru{active?' · rencana':''}</option>
          {#if !active}<option value="draft">Draf tugas tanpa mata kuliah</option>{/if}
        </select>
      </label>
      {#if target!=='draft'}
        {#if mode}
          {#if target==='new'}
            <div class="pair"><label>Nama semester<input bind:value={info.label} maxlength="80" placeholder="Genap 2026/2027"/></label>
            <label>Zona waktu<select bind:value={info.time_zone}>{#each Object.entries(zones) as [key,name]}<option value={key}>{name}</option>{/each}</select></label></div>
          {/if}
          <div class="pair">
            <label>Mulai<input type="date" bind:value={info.starts_on} onchange={()=>{if(!info.ends_on)duration()}}/></label>
            <label>Selesai<input type="date" bind:value={info.ends_on}/></label>
          </div>
          {#if draft.weeks && draft.weeks<=53}
            <button class="quiet" disabled={!info.starts_on} onclick={duration}>Hitung akhir dari {draft.weeks} minggu</button>
          {/if}
        {:else if draft.starts_on || draft.ends_on || draft.weeks || draft.label}
          <p>Di sumber · {draft.label} {draft.starts_on} {draft.ends_on} {draft.weeks?draft.weeks+' minggu':''}. Tanggal semester aktif tetap.</p>
        {/if}
        <p>{range.starts_on||'…'} – {range.ends_on||'…'} · {weekCount} minggu · {zones[range.time_zone]}</p>
        {#if draft.zone && draft.zone!==range.time_zone && draft.zone!==zones[range.time_zone]}
          <p class="note">Sumber menyebut {draft.zone}. Sesuaikan jam ke {zones[range.time_zone]} sebelum menyimpan.</p>
        {/if}
      {/if}
      <datalist id="known-courses">{#if target!=='new'}{#each existing as c}<option value={c.name}>{c.section??''}</option>{/each}{/if}</datalist>
      <datalist id="weekdays">{#each weekdays as day}<option value={day}></option>{/each}</datalist>
      {#each draft.courses as c,i (c)}
        <section>
          <div class="line">
            <h3>{i+1}. {c.name||'Tanpa mata kuliah'}</h3>
            <button class="quiet" onclick={()=>{draft?.courses.splice(i,1);changed()}}>Hapus bagian</button>
          </div>
          <div class="pair">
            <label>Mata kuliah<input list="known-courses" bind:value={c.name} placeholder="Nama mata kuliah"/></label>
            <label>Kelas<input bind:value={c.section} placeholder="Misalnya TI 2A"/></label>
          </div>
          <label>Dosen · satu per baris<textarea rows={Math.max(1,c.lecturers.length)} value={c.lecturers.join('\n')} oninput={e=>c.lecturers=e.currentTarget.value.split('\n')}></textarea></label>
          {#each c.meetings as m,j (m)}
            <div class="block">
              <div class="line"><strong>Jadwal {j+1}</strong><button class="quiet" onclick={()=>{c.meetings.splice(j,1);changed()}}>Hapus jadwal</button></div>
              <div class="pair">
                <label>Hari atau tanggal<input list="weekdays" bind:value={m.day} placeholder="Senin atau YYYY-MM-DD"/></label>
                <label>Jenis<select bind:value={m.kind}>{#each Object.entries(kinds) as [key,name]}<option value={key}>{name}</option>{/each}</select></label>
                <label>Jam mulai<input type="time" bind:value={m.start}/></label>
                <label>Jam selesai<input type="time" bind:value={m.end}/></label>
                <label>Ruangan<input bind:value={m.room}/></label>
                <label>Gedung<input bind:value={m.building}/></label>
              </div>
              <label class="repeat"><input type="checkbox" bind:checked={m.weekly}/>Setiap minggu sampai akhir semester</label>
              <p>{m.weekly?'Pertemuan pertama':'Tanggal pertemuan'} · {firstDate(m.day,range.starts_on)||'Lengkapi tanggal'}</p>
            </div>
          {/each}
          {#each c.tasks as t,j (t)}
            <div class="block">
              <div class="line"><strong>Tugas {j+1}</strong><button class="quiet" onclick={()=>{c.tasks.splice(j,1);changed()}}>Hapus tugas</button></div>
              <div class="pair">
                <label>Judul tugas<input bind:value={t.title}/></label>
                <label>Tenggat {zones[range.time_zone]}<input type="datetime-local" bind:value={t.due}/></label>
              </div>
              <label>Ketentuan<textarea rows="2" bind:value={t.requirements}></textarea></label>
              <label>Langkah pengerjaan · satu per baris<textarea rows={Math.max(2,t.checklist.length)} value={t.checklist.join('\n')} oninput={e=>t.checklist=e.currentTarget.value.split('\n')}></textarea></label>
            </div>
          {/each}
          <div class="buttons">
            <button class="quiet" onclick={()=>{c.meetings.push({day:'',start:'',end:'',room:'',building:'',weekly:false,kind:'lecture'});changed()}}>Tambah jadwal</button>
            <button class="quiet" onclick={()=>{c.tasks.push({title:'',requirements:'',due:'',checklist:[]});changed()}}>Tambah tugas</button>
          </div>
        </section>
      {/each}
      <button class="quiet" onclick={()=>{draft?.courses.push({name:'',section:'',lecturers:[],meetings:[],tasks:[]});changed()}}>Tambah mata kuliah</button>
    </fieldset>
    {#if report?.conflicts.length}
      <div role="alert" tabindex="-1" class="note">
        <strong>{report.conflicts.length} bentrok. Belum ada yang disimpan.</strong>
        <p>Perbaiki jadwal di atas atau izinkan semua bentrok.</p>
        <div class="list">{#each report.conflicts as conflict}<p>{conflict}</p>{/each}</div>
      </div>
    {/if}
  {:else if profile}
    <p>Masukkan satu jadwal atau pesan dosen. Periksa hasilnya sebelum menyimpan.</p>
    <p class="note">Saat kamu memilih Analisis, teks dan gambar dikirim ke <strong>{profile.provider} · {profile.model}</strong>. {profile.port?'Server lokal bisa meneruskan data ke cloud.':'Hapus data pribadi dulu. Biaya penyedia bisa berlaku.'}</p>
    <fieldset disabled={!!working}>
      <input hidden type="file" accept=".pdf,.jpg,.jpeg,.webp,.png,.txt,.csv,.tsv" bind:this={picker} onchange={e=>{const f=e.currentTarget.files?.[0];e.currentTarget.value='';if(f)read(f)}}/>
      <div class="buttons">
        <button class="quiet" onclick={()=>picker.click()}>{file?'Ganti file':'Pilih file'}</button>
        <span>{file?.name??'PDF, PNG, JPG, WebP, TXT, CSV, TSV · maks. 12 MiB'}</span>
        {#if file}<button class="quiet" onclick={()=>{file=undefined;images=[];text='';error=''}}>Lepas file</button>{/if}
      </div>
      {#if file && /\.pdf$/i.test(file.name)}
        <button class="quiet" onclick={()=>file && read(file,!visual)}>{visual?'Baca sebagai teks':'Baca sebagai gambar'}</button>
      {/if}
      {#if images.length}
        <div class="buttons">{#each images as src,i}<img alt={'Gambar '+(i+1)} src={'data:image/jpeg;base64,'+src}/>{/each}</div>
        <p>Gunakan model yang bisa membaca gambar.</p>
      {/if}
      <label>{file?'Teks dan catatan tambahan':'Tempel chat atau instruksi'}
        <textarea rows={images.length?2:5} maxlength="16000" placeholder="Contoh, tugas Basis Data dikumpulkan Jumat pukul 16.00." bind:value={text}></textarea>
      </label>
      <label>Tanggal acuan untuk “besok” dan “lusa”<input type="date" bind:value={reference}/></label>
    </fieldset>
  {:else if !working && !error}
    <p>Hubungkan AI lokal atau cloud untuk membaca file dan pesan. Kamu tetap bisa mencatat tugas secara manual.</p>
  {/if}
  {#if error}<p class="error" role="alert" tabindex="-1">{error}</p>{/if}
  {#if working}<p class="note" role="status">{working}</p>{/if}
  <footer>
    {#if step==='done'}
      <button onclick={close}>Selesai</button>
    {:else}
      <button class="quiet" disabled={working==='Menyimpan…'} onclick={close}>Tutup</button>
      {#if draft}
        <button disabled={!!working} onclick={()=>save(!!report?.conflicts.length)}>{report?.conflicts.length?'Izinkan semua dan simpan':'Simpan catatan'}</button>
      {:else if profile}
        <button disabled={!!working||(!text.trim()&&!images.length)||!reference} onclick={analyze}>Analisis dengan AI</button>
      {:else if !working}
        <button onclick={()=>{close();setup()}}>Atur AI</button>
      {/if}
    {/if}
  </footer>
</dialog>

<style>
  dialog { width:min(680px,96vw);max-width:96vw;max-height:92dvh;background:var(--bg);color:var(--ink);border:1px solid var(--line);border-radius:16px;padding:clamp(16px,4vw,28px);padding-bottom:0;overflow-wrap:anywhere;scroll-padding-block:24px 100px }
  dialog::backdrop {background:#000a}
  h2 {font-size:32px;outline:0;margin-bottom:12px}
  h3 {font-size:19px;font-weight:600;margin:0}
  p,span {color:var(--soft);font-size:15px;line-height:1.5}
  p+p,.note,.error {margin-top:12px}
  .note {border-left:2px solid var(--border);padding-left:12px}
  strong {color:var(--ink)}
  .list {max-height:175px;overflow:auto}
  fieldset,section,.block {display:grid;grid-template-columns:minmax(0,1fr);gap:16px}
  section,.block {border-top:1px solid var(--line);padding-top:18px}
  section {border-color:var(--border)}
  .line,.buttons,footer,.repeat {display:flex;align-items:center;gap:10px;flex-wrap:wrap}
  .buttons span {min-width:0;flex:1}
  .line {justify-content:space-between}
  .line button {padding:6px 10px;min-height:40px;font-size:14px}
  dl .line {padding:12px 0;border-bottom:1px solid var(--line)}
  dd {margin:0;font-weight:600}
  .pair {display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px}
  textarea {border:1px solid var(--border);border-radius:9px;resize:vertical;color:inherit;background:var(--panel);padding:10px 12px;width:100%;font-family:inherit;font-size:16px;line-height:1.5}
  .repeat input {width:20px;min-height:20px;accent-color:var(--accent)}
  summary {cursor:pointer;padding-block:12px;font-weight:600}
  .source {white-space:pre-wrap;max-height:220px;overflow:auto}
  details img {height:auto}
  img {height:96px;max-width:100%;object-fit:contain}
  footer {position:sticky;bottom:0;background:var(--bg);border-top:1px solid var(--line);margin-top:22px;padding:16px 0;justify-content:flex-end}
  @media(max-width:540px) {
    .pair {grid-template-columns:minmax(0,1fr)}
    button,button.quiet {padding-inline:10px;font-size:14px}
    h2 {font-size:28px}
  }
</style>
