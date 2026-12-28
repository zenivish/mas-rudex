<script lang="ts">
  import {android} from './lib/device';
  import {calendarText} from './lib/campus';
  import {tick} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';
  import {zones,type Semester,type Input} from './lib/api/semesters';
  import {academicData,kinds,type Course,type AcademicData,type Meeting} from './lib/api/academics';
  import {place,sameSeries} from './lib/agent';
  import {readSource,type Slot,type Class,checkDates,shift,firstDate,weekdays,type Draft,type Profile,type Report} from './lib/capture';

  let {active,setup,refresh}:{active?:Semester;setup:()=>void;refresh:(answer:string)=>Promise<void>}=$props();
  let dialog:HTMLDialogElement;
  let picker=$state<HTMLInputElement>()!;
  let heading:HTMLHeadingElement;
  let profile=$state<Profile|null>(null);
  let pages=$state<string[]>([]);
  let selected=$state(0);
  let terms=$state<Draft[]>([]);
  let extra=$state<HTMLInputElement>()!;
  let campusData=$state.raw<AcademicData>();
  let reply=$state('');
  let correction=$state('');
  let filter=$state('');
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
    campusData=undefined;reply='';pages=[];selected=0;terms=[];correction=filter='';profile=null;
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

  export function open(seed?:Draft,attachment?:File,instruction=""){
    reset();
    reference=new Intl.DateTimeFormat('sv-SE',{timeZone:active?.time_zone}).format(new Date());
    dialog.showModal();
    dialog.scrollTop=0;
    void perform('Memeriksa profil…',async id=>{
      const p=await invoke<Profile|null>('ai_setup',{request:{action:'status'}});
      if(id!==generation)return;
      profile=p;
      text=instruction;
      if(seed)await review(seed,id);
      else if(attachment){
        await loadFile(attachment,id,false,0);
        if(draft&&instruction&&id===generation)draft.notes.push('Cocokkan hasil lokal dengan pesanmu. Periksa dan koreksi sebelum menyimpan.');
      }
    });
  }

  function read(f:File,asImage=false,page=0){
    void perform('Membaca file di perangkat…',id=>loadFile(f,id,asImage,page));
  }
  async function loadFile(f:File,id:number,asImage:boolean,page:number){
    const result=await readSource(f,asImage,true,page);
    if(id!==generation)return;
    if(result.pages){
      pages=result.pages;selected=0;filter='';file=f;
      const matches=pages.flatMap((s,i)=>s&&text.toLowerCase().split(/\s+/).includes(s.split(':').pop()!.trim().toLowerCase())?[i+1]:[]);
      if(matches.length===1)await loadFile(f,id,false,matches[0]);
      return;
    }
    if(draft && !result.drafts){pages=[];throw 'Format belum dikenali. Isi tanggal dan kegiatan secara manual atau analisis kalender secara terpisah dengan model gambar.';}
    pages=[];selected=page;
    if(!draft){text=[file?'':text,result.text].filter(Boolean).join('\n');file=f;visual=asImage;images=result.images}
    else {text+='\n'+result.text;images=result.images}
    if(result.drafts){
      terms=result.drafts;
      if(terms.length===1)await choose(terms[0],id);
    }
  }
  async function choose(data:Draft,id:number){
    if(draft){
      const a=draft,b=data;
      if(a.label&&b.label&&a.label!==b.label&&!window.confirm('Semester pada kedua dokumen berbeda. Tetap gabungkan?'))return;
      data={...a,label:a.label||b.label,starts_on:b.starts_on||info.starts_on,ends_on:b.ends_on||info.ends_on,
        courses:[...a.courses,...b.courses],events:[...a.events??[],...b.events??[]],notes:[...a.notes,...b.notes]};
    }
    terms=[];
    await review(data,id);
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
      await review(data,id);
    });
  }
  async function review(data:Draft,id:number){
      if(active){
        const campus=await academicData(active.id);
        if(id!==generation)return;
        if('courses' in campus){existing=campus.courses;campusData=campus}
      }
      if(id!==generation)return;
      data.events??=[];
      checkDates(data);
      const zone=(Object.keys(zones) as (keyof typeof zones)[]).find(k=>zones[k]===data.zone || k===data.zone);
      info={label:data.label,starts_on:data.starts_on,ends_on:data.ends_on,time_zone:zone??active?.time_zone??'Asia/Jakarta'};
      original={...info};
      draft=data;
      if(!info.ends_on)duration();
      target=!active&&data.events.length&&!hasCourses?'new':active?(data.label&&data.label.toLowerCase()!==active.label.toLowerCase()?'new':data.starts_on&&!hasCourses?'update':'active'):hasCourses||data.starts_on||data.label||data.weeks?'new':'draft';
      if(target==='update')selectTarget();
      report=undefined;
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

  function history(c:Class,m:Slot){
    if(!campusData||target==='new'||target==='draft')return [];
    const names=existing.filter(x=>x.name.toLowerCase()===c.name.trim().toLowerCase()&&(!c.section||x.section===c.section));
    if(names.length!==1)return [];
    const list=campusData.meetings.filter(r=>!r.cancelled&&r.course_id===names[0].id);
    if(!m.weekly)return list.filter(r=>r.day===m.day).map(r=>[r]);
    const groups:Meeting[][]=[];
    for(const r of list){
      if(!r.series||r.day!==r.slot_date||groups.some(group=>group.includes(r)))continue;
      groups.push(sameSeries(list,r));
    }
    return groups;
  }
  function differs(old:Meeting,m:Slot){
    const room=place(campusData?.rooms??[],old.room_id);
    return old.start!==m.start||old.end!==m.end||room.room!==m.room||room.building!==m.building||
      old.kind!==m.kind||new Date(firstDate(m.day,range.starts_on)).getUTCDay()!==new Date(old.day).getUTCDay();
  }
  function summary(rows:Meeting[]){
    const r=rows[0];
    return r.day+' · '+r.start+'–'+r.end+' · '+(place(campusData?.rooms??[],r.room_id).room||'Tanpa ruang')+' · '+rows.length+' pertemuan';
  }
  async function revise(){
    if(!draft||!profile||!correction.trim())return;
    const question=correction;
    const context='DRAF · '+JSON.stringify({semester:info,baris:draft.courses.map((c,i)=>({index:i+1,name:c.name,meetings:c.meetings.map(({day,start,end,room})=>({day,start,end,room}))}))});
    await perform('Membaca koreksi…',async id=>{
      const raw=await invoke<string>('ai_setup',{request:{action:'agent',profile,question,context}});
      if(id!==generation||!draft)return;
      const {answer,proposal:p}=JSON.parse(raw.trim().replace(/^```(?:json)?\s*/i,'').replace(/\s*```$/,''));
      reply=typeof answer==='string'?answer:'';
      if(!p)return;
      const valid=(s:unknown)=>typeof s==='string'&&s.trim()&&s.length<=120;
      if(p.kind==='semester'&&mode){
        if(valid(p.start))info.starts_on=p.start;
        if(valid(p.end))info.ends_on=p.end;
        else if(Number.isInteger(p.weeks)){draft.weeks=p.weeks;duration()}
      }else{
        const row=draft.courses[p.index-1];
        if(p.kind!=='revise'||!Number.isInteger(p.index)||!row)throw 'Sebutkan nomor baris yang perlu dikoreksi.';
        if(row.meetings.length!==1&&[p.day,p.start,p.end,p.room].some(valid))throw 'Pilih jadwal yang perlu dikoreksi langsung di formulir.';
        if(valid(p.name))row.name=p.name;
        if(valid(p.lecturer))row.lecturers=[p.lecturer];
        for(const k of ['day','start','end','room'] as const)if(valid(p[k]))row.meetings[0][k]=p[k];
        if(valid(p.room))row.meetings[0].building='';
      }
      correction='';changed();
    });
  }
  function changed(){ report=undefined;error='' }

  function save(confirmed=false){
    if(!draft)return;
    void perform('Menyimpan…',async id=>{
      const copy:Draft=$state.snapshot(draft!);
      if(!copy.courses.length&&!copy.events?.length&&!mode)throw 'Pilih data yang ingin disimpan.';
      if(target==='draft' && (hasCourses||copy.events?.length))throw 'Pilih semester untuk menyimpan mata kuliah dan jadwal.';
      for(const c of copy.courses){
        c.lecturers=c.lecturers.map(s=>s.trim()).filter(Boolean);
        if(!c.name.trim()&&!c.tasks.length)throw 'Lengkapi nama mata kuliah atau hapus entri kosong.';
        for(const m of c.meetings){
          if(m.replaces?.length && (target==='new'||target==='draft'))throw 'Pilih semester aktif untuk revisi jadwal.';
          if(m.building.trim()&&!m.room.trim())throw 'Lengkapi ruangan untuk '+c.name+' atau kosongkan gedung.';
          if(m.replaces?.length&&m.weekly&&!/^\d{4}-/.test(m.day)){
            const anchor=m.replaces[0].day;
            const monday=shift(anchor,-((new Date(anchor).getUTCDay()+6)%7));
            m.day=firstDate(m.day,monday);
          }else m.day=firstDate(m.day,range.starts_on);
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
        const counts=[result.meetings+' pertemuan',result.events+' kegiatan',result.courses+' mata kuliah',result.lecturers+' dosen',result.rooms+' ruang',result.tasks+' tugas'].filter(s=>!s.startsWith('0 '));
        await refresh(counts.length?'Tersimpan · '+counts.join(', '):result.semester?'Semester tersimpan.':'Tidak ada data baru.');
      }
    });
  }
</script>

<dialog bind:this={dialog} aria-labelledby="capture-title" oncancel={e=>{e.preventDefault();close()}}>
  <h2 id="capture-title" bind:this={heading} tabindex="-1">{step==='done'?'Catatan tersimpan':step==='review'?'Periksa catatan':'Lampiran Mas Rudex'}</h2>
  {#if pages.length}
    <label>Cari kelas atau halaman<input type="search" bind:value={filter} placeholder="Nama kelas atau nomor halaman"/></label>
    <div class="list">
      {#each pages as title,i}
        {#if (title+' '+(i+1)).toLowerCase().includes(filter.toLowerCase())}
          <button class="quiet" disabled={!!working} onclick={()=>file&&read(file,false,i+1)}>{title||'PDF'} · {i+1}</button>
        {/if}
      {/each}
    </div>
  {:else if terms.length}
    <p>Pilih semester dari kalender. Periksa hasil pindai sebelum menyimpan.</p>
    {#each terms as t}
      <button class="quiet term" disabled={!!working} onclick={()=>perform('Menyiapkan kalender…',id=>choose(t,id))}>{t.label} · {t.starts_on} – {t.ends_on}</button>
    {/each}
    {#if draft}<button class="quiet" onclick={()=>terms=[]}>Kembali</button>{/if}
  {:else if step==='done' && report}
    <p>{report.planned?'Buka Semester untuk mengaktifkan semester baru.':report.semester?'Data semester sudah disimpan.':'Data baru di perangkat ini'}</p>
    <dl>
      {#each [['Kegiatan kalender',report.events],['Mata kuliah',report.courses],['Dosen',report.lecturers],['Ruangan',report.rooms],['Pertemuan',report.meetings],['Tugas',report.tasks]] as row}
        <div class="line"><dt>{row[0]}</dt><dd>{row[1]}</dd></div>
      {/each}
    </dl>
    {#if report.skipped}<p>{report.skipped} entri yang sama atau bertepatan dengan libur dilewati.</p>{/if}
  {:else if draft}
    <p>{draft.courses.length} bagian · {draft.courses.reduce((n,c)=>n+c.meetings.length,0)} jadwal · {draft.courses.reduce((n,c)=>n+c.tasks.length,0)} tugas</p>
    <p>{new Set(draft.courses.flatMap(c=>c.lecturers).filter(Boolean)).size} dosen · {new Set(draft.courses.flatMap(c=>c.meetings.map(m=>m.room)).filter(Boolean)).size} ruang · {draft.events?.length??0} kegiatan</p>
    <input hidden type="file" accept=".pdf" bind:this={extra} onchange={e=>{const f=e.currentTarget.files?.[0];e.currentTarget.value='';if(f)read(f)}}/>
    <div class="buttons">
      <button class="quiet" disabled={!!working} onclick={()=>extra.click()}>Tambahkan PDF jadwal atau kalender</button>
    </div>
    {#each draft.notes as note}<p class="note">{note}</p>{/each}
    <details>
      <summary>Lihat sumber</summary>
      {#if text}<p class="source">{text}</p>{/if}
      {#each images as src,i}<img alt={'Gambar sumber '+(i+1)} src={'data:image/jpeg;base64,'+src}/>{/each}
    </details>
    {#if profile}
      <details>
        <summary>Koreksi lewat chat</summary>
        <p>Koreksi, semester, nama mata kuliah, jam dan ruang draf akan dikirim ke {profile.model}.</p>
        <label>Perubahan<textarea rows="2" maxlength="1000" placeholder="Ubah ruangan baris 2 ke RT01" bind:value={correction}></textarea></label>
        <button class="quiet" disabled={!!working||!correction.trim()} onclick={revise}>Koreksi draf</button>
        {#if reply}<p>{reply}</p>{/if}
      </details>
    {/if}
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
      {#if target!=='draft'}
        {#if draft.events?.length}
          <p>{draft.events.length} kegiatan terbaca. {#if !android}Tanggal boleh sampai 90 hari sebelum atau setelah masa kuliah.{/if}</p>
          <p>Libur dilewati saat membuat jadwal mingguan baru. Pertemuan yang sudah tersimpan tetap ada.</p>
        {/if}
        {#each draft.events??[] as event,i (event)}
          <div class="block">
            <label>Kegiatan<input bind:value={event.title} maxlength="120"/></label>
            <div class="pair">
              <label>Dari<input type="date" bind:value={event.starts_on}/></label>
              <label>Sampai<input type="date" bind:value={event.ends_on}/></label>
            </div>
            <div class="line"><label class="repeat"><input type="checkbox" bind:checked={event.holiday}/>Libur</label>
              <button class="quiet" onclick={()=>{draft!.events!.splice(i,1);changed()}}>Hapus kegiatan</button></div>
          </div>
        {/each}
        <button class="quiet" onclick={()=>{draft!.events!.push({title:'',starts_on:'',ends_on:'',holiday:false});changed()}}>Tambah kegiatan</button>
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
              {#if m.replaces?.length}
                <p class="note">Mengubah {summary(m.replaces)}. Tanggal pertama menjadi acuan pergeseran seluruh pilihan.</p>
                <button class="quiet" onclick={()=>{m.replaces=undefined;changed()}}>Batalkan revisi dan buat jadwal baru</button>
              {:else}
                <label class="repeat"><input type="checkbox" bind:checked={m.weekly}/>Setiap minggu sampai akhir semester</label>
                {#each history(c,m) as group}
                  <p class="note">Sudah ada · {summary(group)}</p>
                  {#if differs(group[0],m)}
                    <button class="quiet" onclick={()=>{m.replaces=group;changed()}}>Revisi {group.length} pertemuan ini</button>
                  {/if}
                {/each}
              {/if}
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
  {:else}
    <p>Jadwal kelas yang dikenali dibaca di perangkat. Kalender hasil pindai bisa dibaca dengan OCR Windows.</p>
    {#if profile}<p class="note">Saat kamu memilih Analisis, teks dan gambar dikirim ke <strong>{profile.provider} · {profile.model}</strong>. {profile.port?'Server lokal bisa meneruskan data ke cloud.':'Hapus data pribadi dulu. Biaya penyedia bisa berlaku.'}</p>{/if}
    <fieldset disabled={!!working}>
      <input hidden type="file" accept=".pdf,.jpg,.jpeg,.webp,.png,.txt,.csv,.tsv" bind:this={picker} onchange={e=>{const f=e.currentTarget.files?.[0];e.currentTarget.value='';if(f)read(f)}}/>
      <div class="buttons">
        <button class="quiet" onclick={()=>picker.click()}>{file?'Ganti file':'Pilih file'}</button>
        <span>{file?.name??'PDF, PNG, JPG, WebP, TXT, CSV, TSV · maks. 12 MiB'}</span>
        {#if file}<button class="quiet" onclick={()=>{file=undefined;images=[];text='';error=''}}>Lepas file</button>{/if}
      </div>
      {#if file && /\.pdf$/i.test(file.name)}
        <button class="quiet" onclick={()=>file && read(file,!visual,selected)}>{visual?'Baca sebagai teks':'Baca sebagai gambar'}</button>
      {/if}
      {#if images.length}
        <div class="buttons">{#each images as src,i}<img alt={'Gambar '+(i+1)} src={'data:image/jpeg;base64,'+src}/>{/each}</div>
        <p>Gunakan model yang bisa membaca gambar.</p>
      {/if}
      {#if !android||profile}<label>{file?'Teks dan catatan tambahan':'Tempel chat atau instruksi'}
        <textarea rows={images.length?2:5} maxlength="16000" placeholder="Contoh, tugas Basis Data dikumpulkan Jumat pukul 16.00." bind:value={text}></textarea>
      </label>
      {/if}
      {#if !android}
        <button class="quiet" disabled={!text.trim()} onclick={()=>perform('Membaca kalender.',id=>choose(calendarText(text),id))}>Baca kalender dari teks tanpa AI</button>
        <p>Satu kegiatan per baris, misalnya Pekan remedial 12–16 Januari 2027. Pilih satu semester saja.</p>
      {/if}
      {#if profile}
      <label>Tanggal acuan untuk “besok” dan “lusa”<input type="date" bind:value={reference}/></label>
      {:else if file && (android||!text.trim())}<p>Format belum dikenali. Pilih model yang mendukung sumber ini atau isi data secara manual.</p>{/if}
    </fieldset>
  {/if}
  {#if error}<p class="error" role="alert" tabindex="-1">{error}</p>{/if}
  {#if working}<p class="note" role="status">{working}</p>{/if}
  <footer>
    {#if step==='done'}
      <button onclick={close}>Selesai</button>
    {:else}
      <button class="quiet" disabled={working==='Menyimpan…'} onclick={close}>Tutup</button>
      {#if pages.length||terms.length}
        <span>Pilih satu untuk melanjutkan</span>
      {:else if draft}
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
  .term,.buttons {margin-block:10px}
  dialog { width:min(680px,96vw);max-width:96vw;max-height:92dvh;background:var(--bg);color:var(--ink);border:1px solid var(--line);border-radius:16px;padding:clamp(16px,4vw,28px);padding-bottom:0;overflow-wrap:anywhere;scroll-padding-block:24px 100px }
  dialog::backdrop {background:#000a}
  h2 {font-size:2rem;outline:0;margin-bottom:12px}
  h3 {font-size:1.1875rem;font-weight:600;margin:0}
  p,span {color:var(--soft);font-size:0.9375rem;line-height:1.5}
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
  .line button {padding:6px 10px;min-height:40px;font-size:0.875rem}
  dl .line {padding:12px 0;border-bottom:1px solid var(--line)}
  dd {margin:0;font-weight:600}
  .pair {display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px}
  textarea {border:1px solid var(--border);border-radius:9px;resize:vertical;color:inherit;background:var(--panel);padding:10px 12px;width:100%;font-family:inherit;font-size:1rem;line-height:1.5}
  .repeat input {width:20px;min-height:20px;accent-color:var(--accent)}
  summary {cursor:pointer;padding-block:12px;font-weight:600}
  .source {white-space:pre-wrap;max-height:220px;overflow:auto}
  details img {height:auto}
  img {height:96px;max-width:100%;object-fit:contain}
  footer {position:sticky;bottom:0;background:var(--bg);border-top:1px solid var(--line);margin-top:22px;padding:16px 0;justify-content:flex-end}
  @media(max-width:540px) {
    .pair {grid-template-columns:minmax(0,1fr)}
    button,button.quiet {padding-inline:10px;font-size:0.875rem}
    h2 {font-size:1.75rem}
  }
</style>
