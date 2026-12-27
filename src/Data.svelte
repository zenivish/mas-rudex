<script lang="ts">
  import { tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let {disabled,dirty,restored}: {disabled:boolean;dirty:boolean;restored:()=>Promise<void>}=$props();
  type Dates={manual:number|null;previous:number|null};
  type Preview={created:number;active:string|null;semesters:number;courses:number;meetings:number;tasks:number;turns:number;reports:number};
  const date=(seconds:number)=>new Date(seconds*1000).toLocaleString('id-ID',{day:'numeric',month:'short',year:'numeric',hour:'2-digit',minute:'2-digit'});
  const send=<T,>(action:string,args:Record<string,unknown>={})=>invoke<T>('transfer_data',{request:{action,...args}});
  let dialog:HTMLDialogElement;
  let picker=$state<HTMLInputElement>()!;
  let back=$state<HTMLButtonElement>()!;
  let dates=$state<Dates>({manual:null,previous:null});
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

  function check(file?:File,previous=false) {
    void attempt(async()=>{
      if(file && file.size>32*1024*1024)throw 'Pilih file JSON berukuran maksimal 32 MiB.';
      source=file?.name??(previous?'Sebelum pemulihan terakhir':'Cadangan manual');
      const content=file?new TextDecoder('utf-8',{fatal:true}).decode(await file.arrayBuffer()):await send<string>('read',{previous});
      preview=await send<Preview>('preview',{text:content});
      text=content;
      dialog.scrollTop=0;
    });
  }

  function reset(){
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

<button class="quiet data" aria-label="Data" aria-keyshortcuts="Control+Shift+d" title="Data dan pintasan" aria-haspopup="dialog" {disabled} onclick={open}>
  <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true">
    <ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 4 16 4 16 0V5M4 12c0 4 16 4 16 0"/>
  </svg><span>Data</span>
</button>
<dialog bind:this={dialog} aria-labelledby="data-title" oncancel={e=>{if(busy)e.preventDefault()}} onclose={reset}>
  <div class="head">
    <h2 id="data-title">{preview?'Periksa cadangan':'Data kuliah'}</h2>
    <button class="quiet close" aria-label="Tutup" disabled={busy} onclick={()=>dialog.close()}>
      <svg width="20" height="20" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M4 4l12 12M16 4 4 16"/></svg>
    </button>
  </div>
  {#if error}<p class="feedback error" role="alert" tabindex="-1">{error}</p>
  {:else if notice}<p class="feedback" role="status" tabindex="-1">{notice}</p>
  {:else if busy}<p class="feedback" role="status">Memproses data…</p>{/if}
  {#if preview}
    <p class="source">{source} · {date(preview.created)}</p>
    <div class="summary">
      <strong>{preview.active??'Tanpa semester aktif'}</strong>
      <p>{preview.semesters} semester · {preview.courses} mata kuliah</p>
      <p>{preview.meetings} pertemuan · {preview.tasks} tugas · {preview.turns} tanya jawab AI · {preview.reports} laporan</p>
    </div>
    <p><strong>Semua data kuliah di perangkat ini akan diganti.</strong> Data lama disimpan sebagai cadangan otomatis sampai pemulihan berikutnya. Tema tetap sama.</p>
    <div class="actions">
      <button class="quiet" bind:this={back} disabled={busy} onclick={cancel}>Batal</button>
      <button class="primary" disabled={busy||dirty} onclick={restore}>Ganti data dan pulihkan</button>
    </div>
  {:else}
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
      {#if dates.previous}
        <div class="line">
          <div>Sebelum pemulihan terakhir<small>{date(dates.previous)}</small></div>
          <button class="quiet" disabled={busy||dirty} onclick={()=>check(undefined,true)}>Buka salinan</button>
        </div>
      {/if}
    </section>
    <section>
      <h3>Pindah perangkat</h3>
      <p>Ekspor menyimpan file JSON di folder Unduhan. File ini tidak terenkripsi. Simpan di tempat pribadi.</p>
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
      <div class="line">Cari tugas <kbd>Ctrl + K</kbd></div>
      <div class="line">Buka data kuliah <kbd>Ctrl + Shift + D</kbd></div>
      <div class="line">Tutup dialog <kbd>Esc</kbd></div>
    </details>
  {/if}
</dialog>

<style>
  .head,.line,.buttons,.data {display:flex;align-items:center;gap:8px}
  .head,.line {justify-content:space-between}
  .data {border-radius:24px;padding:8px 13px}
  .close {min-width:44px;display:grid;place-items:center;padding:0;border-color:transparent}
  dialog {width:min(540px,94vw);overflow-wrap:anywhere}
  p,small {font-size:15px;line-height:1.5;color:var(--soft)}
  p {margin-top:10px}
  strong {color:var(--ink)}
  small {display:block;margin-top:3px;font-size:14px}
  h3 {font-weight:600;font-size:17px;margin:0}
  section,details {border-top:1px solid var(--line);margin-top:20px;padding-top:18px}
  .line,section>.buttons {margin-top:14px;flex-wrap:wrap}
  .buttons {flex-wrap:wrap}
  button {font-size:15px;padding-inline:14px}
  summary {cursor:pointer;min-height:44px;line-height:44px}
  details {padding-top:8px}
  kbd {font:inherit;font-size:14px;border:1px solid var(--line);border-radius:6px;padding:4px 8px}
  .summary,.feedback {padding:16px;background:var(--panel);border-radius:10px;color:var(--ink)}
  .summary,.actions {margin-top:20px}
  .summary p {margin-top:5px}
  @media(max-width:540px){
    .data {width:44px;justify-content:center;padding:0}
    .data span {display:none}
    .line,.buttons {gap:10px}
    .actions {flex-direction:column-reverse;align-items:stretch}
  }
</style>
