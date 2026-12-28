<script lang="ts">
  import { tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let {disabled,dirty,restored}: {disabled:boolean;dirty:boolean;restored:()=>Promise<void>}=$props();
  import {access,gate,lockNow} from './lib/lock.svelte';
  import Sync from './Sync.svelte';
  import {android} from './lib/device';
  let sync=$state(false);
  async function receive(content:string){
    preview=await send<Preview>('preview',{text:content});
    source='Sinkronisasi Wi-Fi';
    text=content;
    sync=false;
    await tick();
    back?.focus();
  }
  type Dates={manual:number|null;previous:number|null;deleted:number|null};
  type Preview={created:number;active:string|null;semesters:number;courses:number;meetings:number;events:number;tasks:number;turns:number;reports:number};
  const date=(seconds:number)=>new Date(seconds*1000).toLocaleString('id-ID',{day:'numeric',month:'short',year:'numeric',hour:'2-digit',minute:'2-digit'});
  const send=<T,>(action:string,args:Record<string,unknown>={})=>invoke<T>('transfer_data',{request:{action,...args}});
  let dialog:HTMLDialogElement;
  let picker=$state<HTMLInputElement>()!;
  let back=$state<HTMLButtonElement>()!;
  let dates=$state<Dates>({manual:null,previous:null,deleted:null});
  let preview=$state<Preview>();
  let source=$state('');
  let text='';
  let busy=$state(false);
  let notice=$state('');
  let error=$state('');

  async function attempt(work:()=>Promise<void>) {
    if(busy)return;
    busy=true;
    notice=error='';
    try {await work()}
    catch(e) {error=typeof e==='string'?e:'File tidak bisa diproses. Periksa file dan coba lagi.'}
    finally {busy=false}
    await tick();
    if(error || notice)dialog.querySelector<HTMLElement>('.feedback')?.focus();
    else if(preview) back?.focus();
  }

  type DeletedTask={id:string;title:string;deleted:number};
  let trash=$state<DeletedTask[]>([]);
  let confirmation=$state('');
  function take(item:DeletedTask,restore:boolean){
    if(dirty||busy)return;
    if(!restore&&!window.confirm('Hapus permanen “'+item.title+'” dari Sampah?'))return;
    void attempt(async()=>{
      await send('trash_item',{id:item.id,restore});
      trash=trash.filter(t=>t.id!==item.id);
      if(restore)await restored();
      notice=restore?'Tugas dipulihkan. Cek semester asal atau Draf jika mata kuliah sudah dihapus.':'Tugas dihapus permanen.';
    });
  }
  function erase(){
    if(dirty||busy||confirmation!=='HAPUS SEMUA'||!window.confirm('Hapus permanen data Mas Rudex di perangkat ini beserta cadangan lokal?'))return;
    void attempt(async()=>{
      const failed=await send<string[]>('reset',{confirmation});
      try {localStorage.clear();sessionStorage.clear()} catch {failed.push('preferensi tampilan')}
      if(failed.length)window.alert('Data akademik dihapus. Belum terhapus: '+failed.join(', ')+'. Tutup file yang terkunci lalu ulangi reset.');
      window.location.reload();
    });
  }
  async function status(){
    dates=await send<Dates>('status');
    if(!android)trash=await send<DeletedTask[]>('trash');
  }

  export function open() {
    if(disabled || dialog.open)return;
    dialog.showModal();
    dialog.scrollTop=0;
    void attempt(status);
  }

  type Mode='enable'|'change'|'disable'|'export'|'decrypt';
  let mode=$state<Mode>();
  let password=$state('');
  let next=$state('');
  let repeat=$state('');
  const titles={enable:'Aktifkan kunci aplikasi',change:'Ubah kata sandi aplikasi',disable:'Matikan kunci aplikasi',export:'Ekspor terenkripsi',decrypt:'Buka cadangan'};
  function clearSecrets(){
    password=next=repeat='';
    mode=undefined;
  }
  $effect(()=>{if(gate.locked)clearSecrets()});
  async function ask(which:Mode){
    clearSecrets();
    error=notice='';
    mode=which;
    dialog.scrollTop=0;
    await tick();
    dialog.querySelector<HTMLInputElement>('input[type=password]')?.focus();
  }
  function confirmPassword(){
    const action=mode;
    if(!action)return;
    void attempt(async()=>{
      if(next!==repeat)throw 'Kata sandi belum cocok. Ketik ulang untuk memastikan.';
      if(action==='export'){
        const path=await send<string>('export',{password:next});
        notice='Cadangan terenkripsi tersimpan di '+path;
      }else if(action==='decrypt'){
        const content=await send<string>('decrypt',{password,text});
        preview=await send<Preview>('preview',{text:content});
        text=content;
      }else{
        await access(action,action==='enable'?next:password,action==='change'?next:'');
        notice=action==='disable'?'Kunci dimatikan. Database dan cadangan internal tidak lagi terenkripsi.':action==='change'?'Kata sandi aplikasi diperbarui.':'Kunci aplikasi aktif.';
      }
      clearSecrets();
    });
  }
  function save() {
    if(dates.manual && !window.confirm('Ganti cadangan manual sebelumnya dengan data yang tersimpan sekarang?'))return;
    void attempt(async()=>{
      await send('backup');
      notice='Cadangan lokal tersimpan.';
      await status();
    });
  }

  function check(file?:File,previous=false,deleted=false) {
    void attempt(async()=>{
      if(file && file.size>45*1024*1024)throw 'Pilih cadangan maksimal 45 MiB untuk file terenkripsi atau 32 MiB untuk JSON lama.';
      source=file?.name??(deleted?'Sebelum penghapusan terakhir':previous?'Sebelum pemulihan terakhir':'Cadangan manual');
      const content=file?new TextDecoder('utf-8',{fatal:true}).decode(await file.arrayBuffer()):await send<string>(deleted?'read_deleted':'read',{previous});
      if(file && /^\s*\{\s*"encrypted_v1"\s*:/.test(content)){
        text=content;
        await ask('decrypt');
        return;
      }
      preview=await send<Preview>('preview',{text:content});
      text=content;
      dialog.scrollTop=0;
    });
  }

  function reset(){
    clearSecrets();
    confirmation='';trash=[];
    sync=false;
    text=source=error=notice='';
    preview=undefined;
  }

  async function cancel(){
    reset();
    await attempt(status);
    await tick();
    dialog.querySelector<HTMLButtonElement>('.close')?.focus();
  }

  function restore(){
    if(!preview || dirty)return;
    void attempt(async()=>{
      await send('restore',{text});
      reset();
      await restored();
      notice='Data dipulihkan. Untuk membatalkan, pilih “Sebelum pemulihan terakhir”.';
      await status();
    });
  }
</script>

<dialog bind:this={dialog} aria-labelledby="data-title" oncancel={e=>{if(busy)e.preventDefault()}} onclose={reset}>
  <div class="head">
    <h2 id="data-title">{mode?titles[mode]:sync?'Sinkronisasi Wi-Fi':preview?'Periksa cadangan':'Data kuliah'}</h2>
    <button class="quiet close" aria-label="Tutup" disabled={busy} onclick={()=>dialog.close()}>
      <svg width="20" height="20" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M4 4l12 12M16 4 4 16"/></svg>
    </button>
  </div>
  {#if error}<p class="feedback error" role="alert" tabindex="-1">{error}</p>
  {:else if notice}<p class="feedback" role="status" tabindex="-1">{notice}</p>
  {:else if busy && !sync}<p class="feedback" role="status">Memproses data…</p>{/if}
  {#if mode}
    <form onsubmit={e=>{e.preventDefault();confirmPassword()}}>
      {#if mode==='export'}
        <p>Gunakan kata sandi khusus untuk file ini. Tanpa kata sandi, cadangan tidak bisa dipulihkan. {android?'Pilih lokasi penyimpanan setelah menekan Simpan.':'File akan disimpan di Unduhan.'}</p>
      {:else if mode==='decrypt'}<p>{source} · Masukkan kata sandi saat file ini dibuat.</p>
      {:else if mode==='enable'}<p>Buat ekspor terenkripsi dulu. Kalau lupa kata sandi aplikasi, database dan cadangan internal tidak bisa dibuka. Tutup versi lain Mas Rudex sebelum melanjutkan.</p>
      {:else if mode==='disable'}<p>Aplikasi akan terbuka tanpa kata sandi. Database dan cadangan internal akan disimpan tanpa enkripsi.</p>
      {:else}<p>Perubahan ini tidak mengganti kata sandi ekspor yang sudah dibuat.</p>{/if}
      {#if mode==='decrypt'||mode==='disable'||mode==='change'}
        <label>{mode==='decrypt'?'Kata sandi cadangan':'Kata sandi aplikasi saat ini'}
          <input type="password" autocomplete={mode==='decrypt'?'off':'current-password'} required maxlength="256" bind:value={password} disabled={busy}/>
        </label>
      {/if}
      {#if mode!=='decrypt'&&mode!=='disable'}
        <label>{mode==='export'?'Kata sandi cadangan':'Kata sandi aplikasi baru'} (minimal 12 karakter)
          <input type="password" autocomplete="new-password" required minlength="12" maxlength="256" bind:value={next} disabled={busy}/>
        </label>
        <label>Ulangi kata sandi
          <input type="password" autocomplete="new-password" required maxlength="256" bind:value={repeat} disabled={busy}/>
        </label>
      {/if}
      <div class="buttons">
        <button type="button" class="quiet" disabled={busy} onclick={cancel}>Batal</button>
        <button class="primary" disabled={busy}>{mode==='decrypt'?'Periksa cadangan':mode==='disable'?'Matikan kunci':'Simpan'}</button>
      </div>
    </form>
  {:else if sync}
    <Sync bind:busy {receive} back={()=>sync=false}/>
  {:else if preview}
    <p class="source">{source} · {date(preview.created)}</p>
    <div class="summary">
      <strong>{preview.active??'Tanpa semester aktif'}</strong>
      <p>{preview.semesters} semester · {preview.courses} mata kuliah</p>
      <p>{preview.meetings} pertemuan · {preview.events} kegiatan · {preview.tasks} tugas · {preview.turns} tanya jawab AI · {preview.reports} laporan</p>
    </div>
    <p><strong>Semua data kuliah di perangkat ini akan diganti.</strong> Data lama disimpan sebagai cadangan otomatis sampai pemulihan berikutnya. Tema tetap sama.</p>
    <div class="actions">
      <button class="quiet" bind:this={back} disabled={busy} onclick={cancel}>Batal</button>
      <button class="primary" disabled={busy||dirty} onclick={restore}>Ganti data dan pulihkan</button>
    </div>
  {:else}
    <button class="wifi" disabled={busy||dirty} onclick={()=>{sync=true;notice=error='';dialog.scrollTop=0}}>Sinkronisasi Wi-Fi</button>
    <p>Cadangan mencakup semua semester, jadwal, dosen, ruangan, tugas, checklist, pengingat, riwayat asisten, laporan, dan template DOCX tersimpan.</p>
    {#if dirty}<p class="feedback">Simpan atau batalkan isian semester sebelum memulihkan data. Cadangan hanya memuat data yang sudah disimpan.</p>{/if}
    <section>
      <h3>Kunci aplikasi</h3>
      <p>{gate.enabled?'Aktif.':'Belum aktif.'} Kunci meminta kata sandi saat aplikasi dibuka, disembunyikan, atau tidak dipakai selama 5 menit. Kunci mengenkripsi database dan cadangan internal.</p>
      <p>Pengingat yang sudah dijadwalkan tetap bisa muncul saat terkunci. Atur pratinjau di pengaturan perangkat.</p>
      {#if gate.warning}<p role="alert" class="error">{gate.warning}</p>{/if}
      <div class="buttons">
        {#if gate.enabled}
          <button disabled={busy} onclick={()=>{dialog.close();lockNow()}}>Kunci sekarang</button>
          <button disabled={busy} class="quiet" onclick={()=>ask('change')}>Ubah kata sandi</button>
          <button disabled={busy} class="quiet" onclick={()=>ask('disable')}>Matikan kunci</button>
        {:else}
          <button disabled={busy} onclick={()=>ask('enable')}>Aktifkan kunci</button>
        {/if}
      </div>
    </section>
    <section>
      <h3>Di perangkat ini</h3>
      <div class="line">
        <div>Cadangan manual<small>{dates.manual?date(dates.manual):'Belum ada cadangan'}</small></div>
        <div class="buttons">
          {#if dates.manual}<button class="quiet" disabled={busy||dirty} onclick={()=>check()}>Pulihkan</button>{/if}
          <button disabled={busy} onclick={()=>save()}>{dates.manual?'Perbarui':'Cadangkan'}</button>
        </div>
      </div>
      {#if dates.deleted}
        <div class="line">
          <div>Sebelum penghapusan terakhir<small>{date(dates.deleted)}</small></div>
          <button class="quiet" disabled={busy||dirty} onclick={()=>check(undefined,false,true)}>Buka salinan penghapusan</button>
        </div>
      {/if}
      {#if dates.previous}
        <div class="line">
          <div>Sebelum pemulihan terakhir<small>{date(dates.previous)}</small></div>
          <button class="quiet" disabled={busy||dirty} onclick={()=>check(undefined,true)}>Buka salinan</button>
        </div>
      {/if}
    </section>
    <section>
      <h3>File cadangan</h3>
      <p>Ekspor selalu memakai kata sandi. Kamu tetap bisa mengimpor JSON lama tanpa kata sandi.</p>
      <div class="buttons">
        <button class="quiet" disabled={busy} onclick={()=>ask('export')}>Ekspor terenkripsi</button>
        <button class="quiet" disabled={busy||dirty} onclick={()=>picker.click()}>Impor JSON</button>
        <input hidden type="file" aria-label="Pilih file cadangan" accept=".json,application/json" bind:this={picker}
          onchange={()=>{const file=picker.files?.[0];picker.value='';if(file)check(file)}}/>
      </div>
    </section>
    {#if !android}
      <section>
        <h3>Sampah tugas ({trash.length})</h3>
        <p>Tugas di Sampah hanya ada di perangkat ini dan tidak masuk cadangan. Pulihkan dulu jika ingin mencadangkannya.</p>
        {#each trash as item (item.id)}
          <div class="line">
            <div>{item.title}<small>{date(item.deleted)}</small></div>
            <div class="buttons">
              <button class="quiet" disabled={busy||dirty} onclick={()=>take(item,true)}>Pulihkan</button>
              <button class="quiet danger" disabled={busy||dirty} onclick={()=>take(item,false)}>Hapus permanen</button>
            </div>
          </div>
        {/each}
      </section>
      <details>
        <summary class="danger">Hapus seluruh data</summary>
        <p>Semester, tugas, Sampah, pengingat, profil AI, tampilan dan cadangan internal di perangkat ini akan dihapus permanen. File ekspor dan model AI di luar aplikasi tetap ada.</p>
        <p>Ekspor cadangan terenkripsi dulu jika kamu ingin menyimpan salinan data kuliah.</p>
        <label>Ketik HAPUS SEMUA untuk melanjutkan
          <input autocomplete="off" disabled={busy||dirty} bind:value={confirmation}/>
        </label>
        <button class="quiet danger" disabled={busy||dirty||confirmation!=='HAPUS SEMUA'} onclick={erase}>Hapus seluruh data</button>
      </details>
    {/if}
    <details>
      <summary>Pintasan keyboard</summary>
      <div class="line">Catat tugas <kbd>Ctrl + N</kbd></div>
      <div class="line">Cari tugas dan menu <kbd>Ctrl + K</kbd></div>
      <div class="line">Buka data kuliah <kbd>Ctrl + Shift + D</kbd></div>
      <div class="line">Tutup dialog <kbd>Esc</kbd></div>
    </details>
  {/if}
</dialog>

<style>
  form {display:grid;gap:16px}
  form button {min-height:44px}
  .danger {color:light-dark(#a12525,#ffa7a7)}
  details label {margin:14px 0}
  .wifi {width:100%;margin-top:14px}
  .head,.line,.buttons {display:flex;align-items:center;gap:8px}
  .head,.line {justify-content:space-between}
  .close {min-width:44px;display:grid;place-items:center;padding:0;border-color:transparent}
  dialog {width:min(540px,94vw);overflow-wrap:anywhere}
  p,small {font-size:0.9375rem;line-height:1.5;color:var(--soft)}
  p {margin-top:10px}
  strong {color:var(--ink)}
  small {display:block;margin-top:3px;font-size:0.875rem}
  h3 {font-weight:600;font-size:1.0625rem;margin:0}
  section,details {border-top:1px solid var(--line);margin-top:20px;padding-top:18px}
  .line,section>.buttons {margin-top:14px;flex-wrap:wrap}
  .buttons {flex-wrap:wrap}
  button {font-size:0.9375rem;padding-inline:14px}
  summary {cursor:pointer;min-height:44px;line-height:44px}
  details {padding-top:8px}
  kbd {font:inherit;font-size:0.875rem;border:1px solid var(--line);border-radius:6px;padding:4px 8px}
  .summary,.feedback {padding:16px;background:var(--panel);border-radius:10px;color:var(--ink)}
  .summary,.actions {margin-top:20px}
  .summary p {margin-top:5px}
  @media(max-width:540px){
    .line,.buttons {gap:10px}
    .actions {flex-direction:column-reverse;align-items:stretch}
  }
</style>
