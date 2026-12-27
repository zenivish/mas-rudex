<script lang="ts">
  import { tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let {disabled,dirty,restored}: {disabled:boolean;dirty:boolean;restored:()=>Promise<void>}=$props();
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

  async function status(){
    dates=await send<Dates>('status');
  }

  export function open() {
    if(disabled || dialog.open)return;
    dialog.showModal();
    dialog.scrollTop=0;
    void attempt(status);
  }

  function save(local:boolean) {
    if(local && dates.manual && !window.confirm('Ganti cadangan manual sebelumnya dengan data yang tersimpan sekarang?'))return;
    void attempt(async()=>{
      const path=await send<string>(local?'backup':'export');
      notice=local?'Cadangan lokal tersimpan.':'File tersimpan di '+path;
      if(local)await status();
    });
  }

  function check(file?:File,previous=false,deleted=false) {
    void attempt(async()=>{
      if(file && file.size>32*1024*1024)throw 'Pilih file JSON berukuran maksimal 32 MiB.';
      source=file?.name??(deleted?'Sebelum penghapusan terakhir':previous?'Sebelum pemulihan terakhir':'Cadangan manual');
      const content=file?new TextDecoder('utf-8',{fatal:true}).decode(await file.arrayBuffer()):await send<string>(deleted?'read_deleted':'read',{previous});
      preview=await send<Preview>('preview',{text:content});
      text=content;
      dialog.scrollTop=0;
    });
  }

  function reset(){
    sync=false;
    text=source=error=notice='';
    preview=undefined;
  }

  async function cancel(){
    reset();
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
    <h2 id="data-title">{sync?'Sinkronisasi Wi-Fi':preview?'Periksa cadangan':'Data kuliah'}</h2>
    <button class="quiet close" aria-label="Tutup" disabled={busy} onclick={()=>dialog.close()}>
      <svg width="20" height="20" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M4 4l12 12M16 4 4 16"/></svg>
    </button>
  </div>
  {#if error}<p class="feedback error" role="alert" tabindex="-1">{error}</p>
  {:else if notice}<p class="feedback" role="status" tabindex="-1">{notice}</p>
  {:else if busy && !sync}<p class="feedback" role="status">Memproses data…</p>{/if}
  {#if sync}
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
      <h3>Di perangkat ini</h3>
      <div class="line">
        <div>Cadangan manual<small>{dates.manual?date(dates.manual):'Belum ada cadangan'}</small></div>
        <div class="buttons">
          {#if dates.manual}<button class="quiet" disabled={busy||dirty} onclick={()=>check()}>Pulihkan</button>{/if}
          <button disabled={busy} onclick={()=>save(true)}>{dates.manual?'Perbarui':'Cadangkan'}</button>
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
      {#if android}<p>Pilih lokasi pribadi untuk menyimpan JSON. File cadangan tidak terenkripsi.</p>{:else}<p>Ekspor menyimpan file JSON di folder Unduhan. File ini tidak terenkripsi. Simpan di tempat pribadi.</p>{/if}
      <div class="buttons">
        <button class="quiet" disabled={busy} onclick={()=>save(false)}>Ekspor JSON</button>
        <button class="quiet" disabled={busy||dirty} onclick={()=>picker.click()}>Impor JSON</button>
        <input hidden type="file" aria-label="Pilih file cadangan" accept=".json,application/json" bind:this={picker}
          onchange={()=>{const file=picker.files?.[0];picker.value='';if(file)check(file)}}/>
      </div>
    </section>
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
