<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let {missed=$bindable(),messages=$bindable()}:{missed:number;messages:string[]}=$props();
  type Options={class_min:number|null;task_min:number|null;second_min:number|null};
  const keys=['class_min','task_min','second_min'] as const;
  const names=['Kelas','Pengingat tugas 1','Pengingat tugas 2'];
  const defaults=[15,1440,60];
  let dialog:HTMLDialogElement;
  let prefs=$state<Options>();
  let enabled=$state(false);
  let busy=$state(false);
  let error=$state('');
  let notice=$state('');

  onMount(()=>{
    let pending=false;
    async function read() {
      if(pending) return;
      pending=true;
      try {
        const batch=await invoke<{missed:number;alerts:string[];error:string|null}>('take_alerts');
        missed+=batch.missed;
        if(batch.alerts.length) messages=[...messages,...batch.alerts];
        if(batch.error && !messages.includes(batch.error)) messages=[...messages,batch.error];
      } catch {
        const msg='Pengingat belum bisa diperiksa. Buka ulang Mas Rudex.';
        if (!messages.includes(msg)) messages=[...messages,msg];
      } finally {pending=false;}
    }
    void read();
    const timer=setInterval(read,5000);
    window.addEventListener('focus',read);
    return ()=>{clearInterval(timer);window.removeEventListener('focus',read)};
  });

  async function options(change:Options|null=null) {
    error=notice='';
    busy=true;
    if(!change) {prefs=undefined;dialog.showModal();}
    try {
      [prefs,enabled]=await invoke<[Options,boolean]>('reminder_options',{change});
      if(change) {dialog.close();messages=[...messages,'Pengaturan pengingat tersimpan.'];}
    } catch(e) {error=typeof e==='string'?e:'Pengaturan belum bisa diproses. Coba lagi.'}
    finally {busy=false;}
  }

  async function test() {
    busy=true;
    try {enabled=await invoke<boolean>('test_notification');}
    catch {enabled=false;}
    finally {busy=false;}
    notice=enabled?'Permintaan terkirim ke Windows. Kalau tidak terlihat, periksa pengaturan notifikasi Windows.':'Notifikasi Windows tidak tersedia. Pengingat tetap muncul di dalam aplikasi.';
  }
</script>

<button class="quiet bell" onclick={()=>options()} aria-label="Pengingat" title="Pengingat" aria-haspopup="dialog">
  <svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round" stroke-linecap="round">
    <path d="M18 9a6 6 0 0 0-12 0c0 6-2.5 6-2.5 8h17C20.5 15 18 15 18 9ZM10 20a2.4 2.4 0 0 0 4 0M12 2v1"/>
  </svg>
</button>
<dialog bind:this={dialog} aria-labelledby="alarm-title" oncancel={e=>{if(busy)e.preventDefault()}}>
  <h2 id="alarm-title">Pengingat</h2>
  <p>Pilih berapa menit sebelum kelas atau tenggat kamu ingin diingatkan. Isi 0 untuk tepat waktu.</p>
  {#if prefs}
    <form oninput={()=>{error=notice=''}} onsubmit={e=>{e.preventDefault();if(prefs)void options($state.snapshot(prefs))}}>
      <fieldset disabled={busy}>
        {#each keys as key,i}
          <div class="lead">
            <label><input type="checkbox" checked={prefs[key]!==null} onchange={e=>{if(prefs)prefs[key]=e.currentTarget.checked?defaults[i]:null}}/>{names[i]}</label>
            {#if prefs[key]!==null}
              <input type="number" aria-label={names[i]+' dalam menit'} min="0" max="525600" step="1" required bind:value={prefs[key]}/>
              <span>menit</span>
            {:else}<span>Nonaktif</span>{/if}
          </div>
        {/each}
        <div class="system">
          <strong>{enabled?'Notifikasi Windows aktif':'Pengingat di dalam aplikasi'}</strong>
          <p>Biarkan Mas Rudex terbuka atau diminimalkan. Kalau ditutup, cek ringkasan pengingat terlewat di Hari ini saat kembali.</p>
          <button type="button" class="quiet" onclick={test}>Uji notifikasi</button>
          {#if notice}<p role="status">{notice}</p>{/if}
        </div>
        {#if error}<p role="alert" class="error">{error}</p>{/if}
        <div class="actions">
          <button type="button" class="quiet" onclick={()=>dialog.close()}>Batal</button>
          <button class="primary">Simpan</button>
        </div>
      </fieldset>
    </form>
  {:else if error}<p role="alert">{error}</p><button class="quiet" onclick={()=>dialog.close()}>Tutup</button>
  {:else}<p role="status">Membuka pengaturan…</p>{/if}
</dialog>
<style>
  .bell {width:46px;padding:0;display:grid;place-items:center;border-radius:50%}
  p,span {color:var(--soft);font-size:0.9375rem;line-height:1.5}
  p {margin:12px 0}
  fieldset {gap:12px;margin-top:18px}
  .lead,label {display:flex;align-items:center;gap:8px;min-height:44px}
  label {flex:1;cursor:pointer}
  input[type=number] {width:100px}
  .actions {position:sticky;bottom:-1px;background:var(--bg);padding-block:8px}
  .system {border-top:1px solid var(--line);padding-top:18px;margin-top:6px}
  @media(max-width:420px){.lead {flex-wrap:wrap}.lead label {flex-basis:100%}}
</style>
