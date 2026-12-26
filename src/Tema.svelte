<script lang="ts">
  const key = 'mas-rudex-theme';
  const presets = ['#f9b782','#8bc5ff','#ae96ff','#f995ad','#68d5aa'];
  const defaults = { light:false, color:'' };
  let error = $state('');
  function read() {
    try {
      const prefs = JSON.parse(localStorage.getItem(key) ?? 'null');
      if (typeof prefs?.light==='boolean' && /^(#[0-9a-f]{6})?$/i.test(prefs.color)) return prefs as typeof defaults;
    } catch { /* Pakai monokrom jika pengaturan lama tidak terbaca. */ }
    return defaults;
  }
  let theme = $state(read());
  let dialog: HTMLDialogElement;
  const accent = $derived(theme.color || (theme.light?'#000000':'#ffffff'));

  function luminance(hex:string) {
    const [r,g,b] = [1,3,5].map(i=>{
      const c=parseInt(hex.slice(i,i+2),16)/255;
      return c<=0.04045 ? c/12.92 : ((c+0.055)/1.055)**2.4;
    });
    return 0.2126*r + 0.7152*g + 0.0722*b;
  }

  $effect(()=>{
    const root = document.documentElement;
    const l = luminance(accent);
    root.dataset.mode = theme.light ? 'light':'dark';
    root.style.setProperty('--accent',accent);
    root.style.setProperty('--on-accent',l>0.179?'#000':'#fff');
    root.style.setProperty('--highlight',(theme.light?l<0.10:l>0.47)?accent:'var(--ink)');
    root.style.setProperty('--tint',theme.color || 'var(--base)');
  });

  function choose(light:boolean,color:string) {
    theme = {light,color};
    try { localStorage.setItem(key,JSON.stringify(theme)); error=''; }
    catch {error='Tema berubah untuk sesi ini. Pengaturan tidak bisa disimpan.';}
  }
</script>

<button class="quiet theme" aria-label="Tema" title="Tema" onclick={()=>dialog.showModal()} aria-haspopup="dialog">
  <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
    <circle cx="12" cy="12" r="9"/><path d="M12 3a9 9 0 0 1 0 18Z" fill="currentColor"/>
  </svg><span>Tema</span>
</button>
<dialog bind:this={dialog} aria-labelledby="theme-title">
  <h2 id="theme-title">Tema</h2>
  <fieldset>
    <legend>Tampilan</legend>
    <div class="modes">
      <button class="quiet" aria-pressed={!theme.light} onclick={()=>choose(false,theme.color)}>Gelap</button>
      <button class="quiet" aria-pressed={theme.light} onclick={()=>choose(true,theme.color)}>Terang</button>
    </div>
  </fieldset>
  <fieldset>
    <legend>Warna aksen</legend>
    <div class="colors">
      {#each ['',...presets] as c,i}
        <button class="quiet swatch" style:--sample={c||'var(--ink)'} aria-label={['Monokrom','Tembaga','Biru','Ungu','Merah muda','Hijau'][i]}
          aria-pressed={theme.color===c} onclick={()=>choose(theme.light,c)}><span></span></button>
      {/each}
    </div>
    <label>Warna pilihanmu
      <input type="color" value={accent} oninput={e=>choose(theme.light,e.currentTarget.value)}/>
      <code>{accent.toUpperCase()}</code>
    </label>
  </fieldset>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="actions">
    <button class="quiet" onclick={()=>choose(false,'')}>Atur ulang</button>
    <button class="primary" onclick={()=>dialog.close()}>Selesai</button>
  </div>
</dialog>
<style>
  .theme {display:flex;align-items:center;gap:8px;padding:8px 13px;border-radius:24px}
  @media(max-width:410px){.theme {width:44px;padding:0;justify-content:center}.theme span {display:none}}
  dialog {width:min(405px,94vw)}
  legend {padding:0 0 12px;color:var(--soft)}
  .modes,.colors {display:flex;gap:8px;flex-wrap:wrap}
  .modes button {flex:1}
  [aria-pressed=true].quiet {box-shadow:inset 0 0 0 1px var(--ink);border-color:var(--ink);font-weight:700}
  .swatch {padding:6px;width:46px;border-radius:50%;display:grid;place-items:center}
  .swatch span {width:30px;height:30px;border-radius:50%;background:var(--sample)}
  label {display:flex;align-items:center;flex-wrap:wrap}
  input {padding:3px;width:54px;cursor:pointer}
  .actions {margin-top:28px;flex-wrap:wrap}
</style>
