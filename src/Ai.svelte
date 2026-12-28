<script lang="ts">
  let {changed}:{changed:()=>void}=$props();
  import {android} from './lib/device';
  import { tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  const providers = {
    ollama: {name:'Ollama',hint:'Jalankan Ollama dan siapkan model chat lokal.',port:11434},
    lmstudio: {name:'LM Studio',hint:'Aktifkan server di tab Developer atau gunakan server lokal yang kompatibel dengan OpenAI.',port:1234},
    openai: {name:'OpenAI',hint:'platform.openai.com/api-keys',port:null},
    gemini: {name:'Gemini',hint:'aistudio.google.com/apikey',port:null},
    groq: {name:'Groq',hint:'console.groq.com/keys',port:null},
    openrouter: {name:'OpenRouter',hint:'openrouter.ai/keys',port:null},
  };
  type Provider=keyof typeof providers;
  type Summary={provider:Provider;port:number|null;model:string};
  type Stage='pick'|'setup'|'review'|'saved'|'remove';
  const list=Object.keys(providers) as Provider[];
  const send=<T,>(action:string,profile?:object)=>invoke<T>('ai_setup',{request:{action,profile}});

  let dialog:HTMLDialogElement;
  let heading=$state<HTMLHeadingElement>()!;
  let stage=$state<Stage>('pick');
  let cloud=$state(false);
  let selected=$state<Provider>();
  let config=$derived(selected?providers[selected]:null);
  let port=$state<number>();
  let key=$state('');
  let model=$state('');
  let models=$state.raw<string[]>([]);
  type Probes=Record<number,{provider:Provider;models?:string[];error?:string}>;
  let guide=$state(false);
  let route=$state<'ollama'|'lmstudio'|'cloud'>('ollama');
  let step=$state(1);
  let detected=$state.raw<Probes>();
  let saved=$state<Summary|null>(null);
  let busy=$state('');
  let error=$state('');
  let notice=$state('');
  let unreadable=$state(false);
  let ready=$derived(cloud?!!key.trim():port!==undefined && Number.isInteger(port) && port>0 && port<=65535);
  let localPort=$derived(stage==='saved'?saved?.port:port);
  let selector=$state<HTMLSelectElement>();
  let progress=$derived(guide?step:stage==='pick'?1:stage==='setup'?2:3);

  function clear(){
    selected=undefined;
    key=model=error=notice='';
    port=undefined;
    models=[];
  }

  async function show(next:Stage){
    stage=next;
    error=notice='';
    await tick();
    dialog.scrollTop=0;
    heading?.focus();
  }

  async function perform(label:string,work:()=>Promise<void>){
    if(busy)return;
    busy=label;
    error=notice='';
    try {await work()}
    catch(e){error=typeof e==='string'?e:'Pengaturan AI belum bisa diproses. Coba lagi.'}
    finally {busy=''}
    await tick();
    if(!error && stage==='setup' && models.length)selector?.focus();
    if(error) dialog.querySelector<HTMLElement>('[role=alert]')?.focus();
  }

  export function open(){
    clear();
    guide=false;step=1;
    detected=undefined;
    cloud=unreadable=false;
    saved=null;
    stage='pick';
    dialog.showModal();
    void perform('Membuka pengaturan…',async()=>{
      unreadable=true;
      saved=await send<Summary|null>('status');
      unreadable=false;
      await show(saved?'saved':'pick');
    });
  }

  function choose(id:Provider,local?:number){
    clear();
    selected=id;
    port=providers[id].port??undefined;
    if(id===saved?.provider){
      port=saved.port??undefined;
      model=saved.model;
    }
    if(local)port=local;
    const available=port?detected?.[port]:undefined;
    if(available?.provider===id && available.models?.length){
      models=available.models;
      if(!models.includes(model))model='';
    }
    void show('setup');
  }

  function profile(){
    return {provider:selected,port:cloud?null:port,model:model.trim(),key:cloud?key.trim():''};
  }

  function providerStatus(id:Provider){
    const defaultPort=providers[id].port;
    if(id===saved?.provider)return 'Tersimpan';
    if(!defaultPort)return '';
    return 'Port '+defaultPort;
  }

  function detect(){
    void perform('Mencari AI di perangkat ini…',async()=>{
      detected=await send<Probes>('detect');
      notice=Object.values(detected).some(p=>p.models?.length)
        ?'Pilih server untuk melihat daftar model.':'Periksa server atau masukkan port secara manual.';
    });
  }

  function discover(){
    if(!ready)return;
    void perform('Mengambil daftar model…',async()=>{
      models=await send<string[]>('models',profile());
      if(!models.includes(model))model='';
      await tick();
    });
  }

  function review(e:SubmitEvent){
    e.preventDefault();
    if(busy || !ready)return;
    model=model.trim();
    if(!model || /\s/.test(model)){error='Masukkan ID model tanpa spasi.';return}
    void show('review');
  }

  function connect(retest=false){
    void perform('Menunggu jawaban model, maksimal 60 detik…',async()=>{
      const result=await send<Summary>(retest?'check':'connect',retest?undefined:profile());
      saved=result;
      clear();
      await show('saved');
      notice=retest?'Model merespons. Koneksi berhasil diuji.':android?'Model terhubung untuk sesi ini.':'Model merespons. Profil AI sudah tersimpan.';
    });
  }

  function remove(){
    void perform('Menghapus profil…',async()=>{
      await send('disconnect');
      saved=null;
      unreadable=cloud=false;
      clear();
      await show('pick');
      notice='Profil AI sudah dihapus dari perangkat ini.';
    });
  }
</script>

<dialog bind:this={dialog} aria-labelledby="ai-title" oncancel={e=>{if(busy)e.preventDefault()}} onclose={()=>{clear();changed()}}>
  <div class="top">
    <span class="meta">{stage==='saved'||stage==='remove'?'Pengaturan AI':'Langkah '+progress+' dari 3'}</span>
    <button class="quiet close" aria-label="Tutup" disabled={!!busy} onclick={()=>dialog.close()}>
      <svg width="20" height="20" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M4 4l12 12M16 4 4 16"/></svg>
    </button>
  </div>
  <h2 id="ai-title" bind:this={heading} tabindex="-1">{guide?'Panduan pemasangan AI':stage==='pick'?'Pilih penyedia AI':stage==='setup'?'Atur '+config?.name:stage==='review'?'Uji koneksi':stage==='remove'?'Hapus profil AI?':'Profil AI'}</h2>
  {#if stage!=='saved' && stage!=='remove'}
    <div class="steps" aria-hidden="true">{#each [1,2,3] as i}<i class={{done:i<=progress}}></i>{/each}</div>
  {/if}
  {#if error}<p role="alert" class="error" tabindex="-1">{error}</p>
  {:else if busy || notice}<p class="message" role="status">{busy||notice}</p>{/if}

  {#if unreadable && stage!=='remove'}
    {#if !busy}<button class="quiet go" onclick={()=>show('remove')}>Hapus profil</button>{/if}
  {:else if stage==='pick' && guide && !android}
    <p aria-live="polite">{step===1?'Pilih metode':step===2?(route==='cloud'?'Siapkan kunci API':'Pasang '+providers[route].name):'Uji koneksi'}</p>
    {#if step===1}
      <label>Pilih cara menjalankan AI
        <select bind:value={route}>
          <option value="ollama">Ollama · lokal lewat terminal</option>
          <option value="lmstudio">LM Studio · lokal lewat aplikasi</option>
          <option value="cloud">Cloud · dengan kunci API</option>
        </select>
      </label>
      <p>{route==='cloud'?'Pesan dan lampiran yang kamu pilih dikirim ke penyedia. Periksa tarif dan batas pemakaian akun API.':'Siapkan internet untuk mengunduh aplikasi dan model. Untuk laptop RAM 16 GB, mulai dengan model chat kecil 2–4B. Pilih model lokal agar bisa dipakai offline.'}</p>
    {:else if step===2}
      {#if route==='ollama'}
        <p>Unduh pemasang Windows dari <code>ollama.com/download</code>, pasang dan buka Ollama. Di PowerShell baru, jalankan perintah berikut.</p>
        <code>ollama pull llama3.2:3b</code>
        <p>Tunggu sampai selesai. Jalankan <code>ollama list</code> dan pastikan model muncul. Biarkan Ollama berjalan di port 11434.</p>
      {:else if route==='lmstudio'}
        <p>Pasang aplikasi Windows dari <code>lmstudio.ai</code>. Di Discover, unduh model chat Instruct berformat GGUF. Muat model ke memori.</p>
        <p>Buka Developer, jalankan server lokal di port 1234. Gunakan alamat 127.0.0.1 dan jangan aktifkan akses jaringan luar.</p>
      {:else}
        <p>Buka halaman penyedia pilihanmu, masuk dan buat kunci API pribadi. Simpan di tempat aman dan jangan tempel di percakapan.</p>
        {#each Object.values(providers).filter(p=>!p.port) as provider}
          <p>{provider.name} · <code>{provider.hint}</code></p>
        {/each}
      {/if}
    {:else}
      <p>{route==='cloud'?'Pilih penyedia, tempel kunci API dan klik Ambil daftar model.':'Klik Deteksi AI lokal lalu pilih server dan model chat yang tadi disiapkan.'} Pilih Lanjut lalu Uji dan simpan. Tes mengirim “Balas OK.”</p>
      <p>{route==='cloud'?'Jika ditolak, periksa kunci, izin model dan kuota API.':'Jika tidak terdeteksi, periksa port dan jalankan ulang server. Jika daftar kosong, pastikan model telah diunduh dan dimuat.'}</p>
      <p>Setelah tersambung, buka Agen AI dan coba kirim pesan. Untuk membaca gambar lewat AI, pilih model yang mendukung gambar.</p>
    {/if}
    <div class="actions">
      <button class="quiet" onclick={()=>{if(step===1)guide=false;else step--}}>{step===1?'Tutup panduan':'Kembali'}</button>
      <button class="primary" onclick={()=>{if(step<3)step++;else{guide=false;cloud=route==='cloud';if(!cloud)detect()}}}>{step<3?'Berikutnya':route==='cloud'?'Pilih penyedia':'Deteksi AI lokal'}</button>
    </div>
  {:else if stage==='pick'}
    {#if !android}<button class="quiet" disabled={!!busy} onclick={()=>{guide=true;step=1}}>Panduan pemasangan AI</button>{/if}
    <p>{saved?'Profil lama tetap dipakai sampai koneksi baru berhasil.':'AI opsional. Pencatatan manual tetap bisa dipakai tanpa menghubungkan penyedia.'}</p>
    <div class="switch" role="group" aria-label="Lokasi AI">
      <button class="quiet" aria-pressed={!cloud} disabled={!!busy} onclick={()=>{cloud=false;notice=error=''}}>
        <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.7" fill="none"><rect x="3" y="4" width="18" height="13" rx="2"/><path d="M7 21h10M12 17v4"/></svg>Lokal
      </button>
      <button class="quiet" aria-pressed={cloud} disabled={!!busy} onclick={()=>{cloud=true;notice=error=''}}>
        <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.7" fill="none"><path d="M6 19a5 5 0 0 1-.6-10A7 7 0 0 1 19 11a4 4 0 0 1-1 8Z"/></svg>Cloud
      </button>
    </div>
    <p>{cloud?'Perlu internet dan kunci API pribadi. Kuota dan biaya mengikuti penyedia.':'Mas Rudex hanya meminta daftar model di port 11434, 1234 dan port lokal tersimpan.'}</p>
    {#if !cloud}
      <button class="quiet detect" disabled={!!busy} onclick={detect}>{detected?'Periksa lagi':'Deteksi AI lokal'}</button>
      {#each Object.entries(detected??{}) as [number,probe]}
        <div class="probe">
          <strong>{providers[probe.provider]?.name??'Lokal'} · {number}</strong>
          {#if probe.models?.length}
            <button class="quiet" disabled={!!busy} onclick={()=>choose(probe.provider,Number(number))}>Pilih model ({probe.models.length})</button>
            <p>{probe.models.slice(0,3).join(' · ')}{probe.models.length>3?' …':''}</p>
          {:else}
            <p>{probe.error??'Server aktif, daftar model kosong.'}</p>
          {/if}
        </div>
      {/each}
      <p>Atur manual</p>
    {/if}
    <div class="choices">
      {#each list.filter(id=>cloud===(providers[id].port===null)) as id}
        <button class="quiet provider" aria-label={providers[id].name} aria-describedby={'ai-state-'+id} disabled={!!busy} onclick={()=>choose(id)}>
          <strong>{id==='lmstudio'?'LM Studio / OpenAI lokal':providers[id].name}</strong>
          <span id={'ai-state-'+id}>{providerStatus(id)}</span>
          <svg width="18" height="18" viewBox="0 0 20 20" stroke="currentColor" fill="none" stroke-width="1.7" aria-hidden="true"><path d="m7 4 6 6-6 6"/></svg>
        </button>
      {/each}
    </div>
    <button class="quiet go" onclick={()=>dialog.close()}>{saved?'Batal':'Lewati dulu'}</button>
  {:else if stage==='setup' && config}
    <form onsubmit={review}>
      <fieldset disabled={!!busy}>
        {#if cloud}
          <label>Kunci API {config.name}
            <input type="password" required maxlength="2048" autocomplete="off" spellcheck="false" bind:value={key}
              oninput={()=>{models=[];notice=error=''}} placeholder="Tempel kunci API di sini"/>
          </label>
          {#if !models.length}<p>Kunci tersedia di <code>{config.hint}</code>. Masukkan kembali kunci jika mengganti model.</p>{/if}
        {:else}
          {#if !models.length}<p>{config.hint} Gunakan server lokal tanpa token.</p>{/if}
          <label>Port lokal
            <input type="number" required min="1" max="65535" step="1" bind:value={port} oninput={()=>{models=[];notice=error=''}}/>
          </label>
        {/if}
        {#if models.length}
          <label>Pilih dari daftar
            <select bind:this={selector} bind:value={model} required>
              <option value="">Pilih model chat</option>
              {#each models as id}<option value={id}>{id}</option>{/each}
            </select>
          </label>
          <p role="status">{models.length} model tersedia. Pilih model yang mendukung chat.</p>
          <button class="quiet" type="button" onclick={()=>models=[]}>Ketik ID manual</button>
        {:else}
          <label>ID model chat
            <input type="text" required maxlength="256" bind:value={model} autocomplete="off" spellcheck="false"
              placeholder="Ketik ID atau ambil daftar model" oninput={()=>error=''}/>
          </label>
          <button class="quiet" type="button" disabled={!ready} onclick={discover}>Ambil daftar model</button>
        {/if}
        {#if !models.length}<p>{cloud?'Daftar diambil langsung dari '+config.name+' dengan kunci API milikmu.':'Alamat server di perangkat ini menggunakan 127.0.0.1.'}</p>{/if}
        <div class="actions">
          <button class="quiet" type="button" onclick={()=>{clear();show('pick')}}>Kembali</button>
          <button class="primary" disabled={!ready || !model.trim()}>Lanjut</button>
        </div>
      </fieldset>
    </form>
  {:else if stage==='review' || (stage==='saved' && saved)}
    <div class="summary">
      <strong>{stage==='saved' && saved?providers[saved.provider].name:config?.name}</strong>
      <span>{localPort?'Lokal · 127.0.0.1:'+localPort:'Cloud'}</span>
      <code>{stage==='saved'?saved?.model:model}</code>
    </div>
    <p>Uji koneksi mengirim pesan “Balas OK.” tanpa data kuliah. {localPort?'Server lokal dapat meneruskan pesan jika kamu memilih model cloud.':'Pengujian bisa memakai kuota atau menimbulkan biaya.'}</p>
    {#if stage==='review'}
      {#if android}<p>Profil dan kunci hanya disimpan di memori sampai proses aplikasi berhenti.</p>{:else}<p>Setelah model menjawab, Windows melindungi profil {cloud?'dan kunci API ':''}di akun ini. Profil tidak ikut dalam ekspor.</p>{/if}
      <div class="actions">
        <button class="quiet" disabled={!!busy} onclick={()=>show('setup')}>Kembali</button>
        <button class="primary" disabled={!!busy} onclick={()=>connect()}>Uji dan simpan</button>
      </div>
    {:else}
      <p>Buka Agen AI untuk mengobrol atau melampirkan jadwal dan kalender.</p>
      <div class="actions">
        <button class="quiet" disabled={!!busy} onclick={()=>{cloud=!saved?.port;show('pick')}}>Ganti penyedia atau model</button>
        <button class="primary" disabled={!!busy} onclick={()=>connect(true)}>Uji ulang</button>
      </div>
      <button class="quiet go" disabled={!!busy} onclick={()=>show('remove')}>Hapus profil</button>
    {/if}
  {:else if stage==='remove'}
    <p>Profil dan kunci yang tersimpan di perangkat ini akan dihapus. Kunci di akun penyedia tetap berlaku. Data kuliah tidak berubah.</p>
    <div class="actions">
      <button class="quiet" disabled={!!busy} onclick={()=>dialog.close()}>Batal</button>
      <button class="primary" disabled={!!busy} onclick={remove}>Hapus dari perangkat</button>
    </div>
  {/if}
</dialog>
<style>
  .probe {display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:6px;margin:12px 0;padding:14px;background:var(--panel);border-radius:12px}
  .probe p {width:100%;margin:0;overflow-wrap:anywhere}
  dialog {width:min(510px,94vw);overflow-wrap:anywhere;padding-top:14px}
  .top,.provider,.switch,.switch button,.close,.summary {display:flex;align-items:center;gap:10px}
  .top {justify-content:space-between}
  .close {width:44px;justify-content:center;padding:0;border-color:transparent}
  .meta, p, .provider span,.summary span {color:var(--soft);font-size:0.9375rem;line-height:1.5}
  h2 {font-size:2rem;margin-top:2px}
  h2:focus {outline:none}
  .steps {display:flex;gap:5px;margin-top:16px}
  .steps i {flex:1;background:var(--line);height:3px;border-radius:2px}
  .steps .done {background:var(--highlight)}
  p {margin-top:14px}
  .message,.summary {background:var(--panel);border-radius:10px;padding:14px 16px}
  .message,.error {color:var(--ink)}
  .switch {margin-top:20px;gap:4px;padding:4px;background:var(--panel);border-radius:12px}
  .switch button {flex:1;justify-content:center;gap:8px;border-color:transparent}
  .switch button[aria-pressed=true] {background:var(--accent);color:var(--on-accent)}
  .detect {width:100%;margin-top:12px}
  .choices {margin-top:14px;border-top:1px solid var(--line)}
  button.provider {width:100%;border:0;border-bottom:1px solid var(--line);border-radius:0;text-align:left;padding:14px 6px;min-height:56px}
  .provider strong {font-size:1.0625rem;font-weight:600;margin-right:auto}
  .provider span {font-size:0.875rem;font-weight:400}
  .summary {margin-top:18px;flex-wrap:wrap}
  .summary strong {margin-right:auto}
  .summary code {width:100%;min-width:0}
  .actions {margin-top:22px}
  fieldset {margin-top:18px;gap:14px}
  fieldset p,fieldset .actions {margin:0}
  fieldset p {font-size:0.875rem}
  input,select {max-width:100%}
  label {grid-template-columns:minmax(0,1fr)}
  code {font-size:0.875rem;color:var(--ink)}
  @media(max-height:600px) {
    dialog {padding-block:6px 12px}
    .steps {margin-top:8px}
    fieldset {margin-top:12px;gap:10px}
    label {gap:4px}
  }
  @media(max-width:540px) {
    .switch button {padding-inline:8px}
    fieldset {gap:10px;margin-top:12px}
    .actions button {flex:1 1 auto}
    h2 {font-size:1.625rem}
  }
</style>
