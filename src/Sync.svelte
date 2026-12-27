<script lang="ts">
  import {invoke} from '@tauri-apps/api/core';
  import {onMount,tick} from 'svelte';
  import {ArrowDownToLine,ArrowUpFromLine,ScanLine} from '@lucide/svelte';
  import {android} from './lib/device';

  let {busy=$bindable(),receive,back}:{busy:boolean;receive:(text:string)=>Promise<void>;back:()=>void}=$props();
  const run=<T,>(action:string,options:object={})=>invoke<T>('local_sync',{request:{action,...options}});
  let ips=$state<string[]>([]);
  let ip=$state('');
  let code=$state('');
  let entry=$state('');
  let qr=$state('');
  let manual=$state(false);
  let send=$state(false);
  let error=$state('');
  let sent=$state(false);
  let seconds=$state(0);
  let stopped=false;
  let cancelButton=$state<HTMLButtonElement>();
  onMount(()=>{
    if(!android)void run<string[]>('addresses').then(list=>{ips=list;ip=list[0]??''}).catch(()=>error='Alamat Wi-Fi tidak ditemukan.');
  });

  async function start(host:boolean){
    if(busy)return;
    stopped=false;
    error='';
    busy=true;
    let timer:ReturnType<typeof setInterval>|undefined;
    try{
      let text:string|null;
      if(host){
        const QR=await import('qrcode');
        const offer=await run<{session:number;code:string}>('offer',{ip,send});
        code=offer.code;
        seconds=120;
        const end=Date.now()+120000;
        timer=setInterval(()=>seconds=Math.max(0,Math.ceil((end-Date.now())/1000)),1000);
        qr=await QR.toDataURL(code,{width:288,margin:4,errorCorrectionLevel:'M'});
        await tick();
        cancelButton?.focus();
        text=await run<string|null>('wait',{session:offer.session});
      }else{
        text=await run<string|null>('join',{code:entry.trim(),send});
      }
      if(stopped)return;
      if(send)sent=true;
      else if(text)await receive(text);
    }catch(e){
      if(!stopped)error=typeof e==='string'?e:'Gagal menyambung. Buat kode baru dan coba lagi.';
      if(host)await run('cancel').catch(()=>{});
    }finally{
      clearInterval(timer);
      busy=false;code=qr=entry='';
    }
  }

  async function scan(){
    error='';busy=true;
    try{
      const scanner=await import('@tauri-apps/plugin-barcode-scanner');
      let permission=await scanner.checkPermissions();
      if(permission!=='granted')permission=await scanner.requestPermissions();
      if(permission!=='granted')throw 'Izinkan kamera di pengaturan Android atau tempel kode.';
      const result=await scanner.scan({formats:[scanner.Format.QRCode]});
      if(!result.content.startsWith('MR12|'))throw 'Pindai kode dari menu Sinkronisasi Mas Rudex.';
      entry=result.content;
    }catch(e){error=typeof e==='string' && e.startsWith('Izinkan')?e:'QR belum terbaca. Coba lagi atau tempel kode.'}
    finally{busy=false}
  }
</script>

{#if sent}
  <p role="status">Salinan terkirim. Periksa pratinjau dan setujui penggantian data di perangkat penerima.</p>
{:else if qr}
  <p role="status">{send?'Mengirim dari laptop':'Menerima di laptop'} · {seconds} detik tersisa</p>
  <img src={qr} alt="QR sekali pakai untuk memasangkan perangkat"/>
  <p>Pindai dari menu Sinkronisasi di HP. Rahasiakan kode ini.</p>
  <details><summary>Lihat kode untuk disalin</summary><code>{code}</code></details>
  <button class="quiet" bind:this={cancelButton} onclick={()=>{stopped=true;void run('cancel').catch(()=>{})}}>Batalkan sesi</button>
{:else}
  <p>Hubungkan kedua perangkat ke Wi-Fi pribadi yang sama. Pilih Kirim di satu perangkat dan Terima di perangkat lainnya.</p>
  <div class="choices">
    <button class="quiet" disabled={busy} aria-pressed={send} onclick={()=>{send=true;entry=''}}><ArrowUpFromLine size={18}/>Kirim</button>
    <button class="quiet" disabled={busy} aria-pressed={!send} onclick={()=>{send=false;entry=''}}><ArrowDownToLine size={18}/>Terima</button>
  </div>
  <p>{send?'Semua data kuliah, termasuk kontak, riwayat tugas dan laporan, akan dikirim. Profil AI dan tema tetap di sini.':'Kamu akan melihat pratinjau sebelum data lokal diganti. Perubahan di dua perangkat tidak digabung.'}</p>
  {#if !android && !manual}
    {#if ips.length}
      <label>Alamat Wi-Fi laptop<select bind:value={ip} disabled={busy}>{#each ips as address}<option>{address}</option>{/each}</select></label>
      <button class="start" disabled={busy} onclick={()=>start(true)}>Buat QR untuk {send?'mengirim':'menerima'}</button>
    {:else}<p>Belum ada alamat IPv4 lokal. Periksa Wi-Fi atau gunakan kode dari laptop lain.</p>{/if}
  {:else}
    {#if android && !manual}
      <button class="quiet start" disabled={busy} onclick={scan}><ScanLine size={18}/>Pindai QR laptop</button>
    {:else}
      <label>Kode dari perangkat lain<input type="password" maxlength="110" autocomplete="off" bind:value={entry} disabled={busy}/></label>
    {/if}
    {#if entry}
      <p>Tujuan koneksi · {entry.split('|')[2]?.slice(0,24)}. Hanya lanjutkan jika ini perangkatmu.</p>
      <button class="start" disabled={busy} onclick={()=>start(false)}>{send?'Kirim salinan':'Terima salinan'}</button>
    {/if}
  {/if}
  <button class="quiet start" disabled={busy} onclick={()=>{manual=!manual;entry=error=''}}>{manual?'Gunakan QR':'Masukkan kode manual'}</button>
{/if}
{#if error}<p role="alert" class="error">{error}</p>{/if}
{#if !busy}<button class="quiet start" onclick={back}>Kembali</button>{/if}
<style>
  p {line-height:1.5;color:var(--soft);margin:14px 0}
  img {width:min(288px,100%);display:block;margin:auto;border-radius:8px}
  .choices,.choices button,.start {display:flex;align-items:center;justify-content:center;gap:9px}
  .choices button {flex:1;border-color:var(--line)}
  .choices [aria-pressed=true] {background:var(--accent);color:var(--on-accent)}
  .start {margin-top:12px;width:100%}
  details {margin:16px 0;cursor:pointer}
  code {display:block;user-select:all;overflow-wrap:anywhere;margin-top:10px}
</style>
