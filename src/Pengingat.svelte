<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { android } from './lib/device';
  import { Channel, invoke } from '@tauri-apps/api/core';

  let {missed=$bindable(),messages=$bindable()}:{missed:number;messages:string[]}=$props();
  type Options={class_min:number|null;task_min:number|null;second_min:number|null};
  const keys=['class_min','task_min','second_min'] as const;
  const names=['Kelas','Pengingat tugas 1','Pengingat tugas 2'];
  const defaults=[15,1440,60];
  let dialog:HTMLDialogElement;
  let prefs=$state<Options>();
  type Status={enabled:boolean;exact:boolean;scheduled:number;total:number};
  type Batch={missed:number;alerts:string[];error:string|null};
  let status=$state<Status>();
  let busy=$state(false);
  let error=$state('');
  let notice=$state('');

  async function refresh() {
    try {status=await invoke<Status>('notification_status');}
    catch {status=undefined;}
  }

  onMount(()=>{
    const channel=new Channel<Batch>();
    channel.onmessage=batch=>{
      missed+=batch.missed;
      if(batch.alerts.length) messages=[...messages,...batch.alerts];
      if(batch.error && !messages.includes(batch.error)) messages=[...messages,batch.error];
    };
    void invoke('watch_alerts',{channel}).catch(()=>{
      messages=[...messages,'Pengingat belum bisa diperiksa. Buka ulang Mas Rudex.'];
    });
    const resume=()=>{if(dialog.open && !document.hidden && !busy) void refresh()};
    window.addEventListener('focus',resume);
    return ()=>window.removeEventListener('focus',resume);
  });

  async function options(change:Options|null=null) {
    error=notice='';
    busy=true;
    if(!change) {prefs=undefined;dialog.showModal();}
    try {
      prefs=await invoke<Options>('reminder_options',{change});
      await refresh();
      if(change) {dialog.close();messages=[...messages,'Pengaturan pengingat tersimpan.'];}
    } catch(e) {error=typeof e==='string'?e:'Pengaturan belum bisa diproses. Coba lagi.'}
    finally {busy=false;}
  }

  async function test() {
    busy=true;
    try {
      const sent=await invoke<boolean>('test_notification');
      await refresh();
      notice=sent?'Uji terkirim. Jika tidak terlihat, periksa mode Jangan Ganggu.':'Notifikasi belum terkirim. Periksa izin Mas Rudex di pengaturan perangkat.';
    } catch {notice='Uji gagal. Coba lagi setelah membuka ulang aplikasi.';}
    finally {
      busy=false;
      await tick();
      if(dialog.open) dialog.scrollTop=dialog.scrollHeight;
    }
  }

  async function settings() {
    if(!await invoke<boolean>('alarm_settings').catch(()=>false))
      notice='Buka pengaturan Android dan cari Mas Rudex untuk memeriksa izin.';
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
          {#if !status?.enabled}
            <strong>Pengingat di dalam aplikasi</strong>
            <p>{android?'Tekan Uji notifikasi dan izinkan Mas Rudex mengirim pengingat saat aplikasi ditutup.':'Aktifkan notifikasi Mas Rudex di Pengaturan Windows. Gunakan versi yang terpasang.'}</p>
          {:else}
            <strong>Notifikasi {android?'Android':'Windows'} aktif</strong>
            <p>{status.total===0?'Belum ada pengingat mendatang.':status.scheduled===status.total?'Pengingat sudah dijadwalkan dan bisa muncul saat aplikasi ditutup.':`${status.scheduled} dari ${status.total} waktu pengingat terjadwal. Buka ulang aplikasi untuk mencoba lagi.`}</p>
            {#if android && !status.exact}<p>Android bisa menunda pengingat. Izinkan alarm tepat waktu jika diperlukan.</p>{/if}
          {/if}
          <div class="tests">
            <button type="button" class="quiet" onclick={test}>Uji notifikasi</button>
            {#if android && (!status?.enabled || !status.exact)}
              <button type="button" class="quiet" onclick={settings}>{status?.enabled?'Izin alarm':'Atur izin'}</button>
            {/if}
          </div>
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
  .tests {display:flex;gap:8px;flex-wrap:wrap}
  .system {border-top:1px solid var(--line);padding-top:18px;margin-top:6px}
  @media(max-width:420px){.lead {flex-wrap:wrap}.lead label {flex-basis:100%}}
</style>
