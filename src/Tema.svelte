<script lang="ts">
  import {android} from './lib/device';
  const key = 'mas-rudex-theme';
  const presets = ['#f9b782','#8bc5ff','#ae96ff','#f995ad','#68d5aa'];
  const defaults = { light:false, color:'',campus:true, size:android?100:95, compact:!android, systemFont:false };
  const sizes = [...(android?[]:[80,85]),90,95,100,105,110,115,120,125];
  let error = $state('');
  function read() {
    try {
      const prefs = JSON.parse(localStorage.getItem(key) ?? 'null');
      if (typeof prefs?.light==='boolean' && /^(#[0-9a-f]{6})?$/i.test(prefs.color)) {
        return {...defaults,...prefs,size:sizes.includes(prefs.size)?prefs.size:100} as typeof defaults;
      }
    } catch { /* Pakai monokrom jika pengaturan lama tidak terbaca. */ }
    return defaults;
  }
  let theme = $state(read());
  let dialog: HTMLDialogElement;
  export function open(){dialog.showModal()}
  const accent = $derived(theme.color || (theme.light?'#161614':'#f6f3eb'));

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
    root.dataset.density=!android&&theme.compact?'compact':'normal';
    root.dataset.font=!android&&theme.systemFont?'system':'plex';
    root.dataset.campus=theme.campus?'on':'off';
    root.dataset.mode = theme.light ? 'light':'dark';
    root.style.fontSize = theme.size+'%';
    root.style.setProperty('--accent',accent);
    root.style.setProperty('--on-accent',l>0.179?'#000':'#fff');
    root.style.setProperty('--highlight',(theme.light?l<0.10:l>0.47)?accent:'var(--ink)');
    root.style.setProperty('--tint',theme.color || 'var(--base)');
  });

  function choose(change:Partial<typeof defaults>) {
    theme = {...theme,...change};
    try { localStorage.setItem(key,JSON.stringify(theme)); error=''; }
    catch {error='Tema berubah untuk sesi ini. Pengaturan tidak bisa disimpan.';}
  }
</script>

<dialog bind:this={dialog} aria-labelledby="theme-title">
  <h2 id="theme-title">Tema</h2>
  <fieldset>
    <legend>Tampilan</legend>
    <div class="modes">
      <button class="quiet" aria-pressed={!theme.light} onclick={()=>choose({light:false})}>Gelap</button>
      <button class="quiet" aria-pressed={theme.light} onclick={()=>choose({light:true})}>Terang</button>
    </div>
  </fieldset>
  {#if !android}
    <fieldset>
      <legend>Kepadatan antarmuka</legend>
      <div class="modes">
        <button class="quiet" aria-pressed={theme.compact} onclick={()=>choose({compact:true})}>Ringkas</button>
        <button class="quiet" aria-pressed={!theme.compact} onclick={()=>choose({compact:false})}>Normal</button>
      </div>
      <label class="illustration"><input type="checkbox" checked={theme.systemFont} onchange={e=>choose({systemFont:e.currentTarget.checked})}/>Gunakan font sistem</label>
    </fieldset>
  {/if}
  <fieldset>
    <legend>Ukuran teks</legend>
    <div class="size">
      <button class="quiet" aria-label="Perkecil teks" disabled={theme.size===sizes[0]} onclick={()=>choose({size:theme.size-5})}>A−</button>
      <output aria-label="Ukuran teks">{theme.size}%</output>
      <button class="quiet" aria-label="Perbesar teks" disabled={theme.size===sizes[sizes.length-1]} onclick={()=>choose({size:theme.size+5})}>A+</button>
    </div>
  </fieldset>
  <fieldset>
    <legend>Warna aksen</legend>
    <div class="colors">
      {#each ['',...presets] as c,i}
        <button class="quiet swatch" style:--sample={c||'var(--ink)'} aria-label={['Monokrom','Tembaga','Biru','Ungu','Merah muda','Hijau'][i]}
          aria-pressed={theme.color===c} onclick={()=>choose({color:c})}><span></span></button>
      {/each}
    </div>
    <label>Warna pilihanmu
      <input type="color" value={accent} oninput={e=>choose({color:e.currentTarget.value})}/>
      <code>{accent.toUpperCase()}</code>
    </label>
  </fieldset>
  <label class="illustration"><input type="checkbox" checked={theme.campus} onchange={e=>choose({campus:e.currentTarget.checked})}/>Tampilkan ilustrasi kampus</label>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="actions">
    <button class="quiet" onclick={()=>choose(defaults)}>Atur ulang</button>
    <button class="primary" onclick={()=>dialog.close()}>Selesai</button>
  </div>
</dialog>
<style>
  .illustration {flex-wrap:nowrap;display:flex;align-items:center;margin:22px 0}
  dialog {width:min(405px,94vw)}
  legend {padding:0 0 12px;color:var(--soft)}
  .modes,.colors {display:flex;gap:8px;flex-wrap:wrap}
  .modes button {flex:1}
  .size {display:grid;grid-template-columns:1fr 1fr 1fr;align-items:center;text-align:center;font-variant-numeric:tabular-nums}
  .size button {font-size:1rem;padding-inline:6px}
  .size button:last-child {font-size:1.15rem}
  [aria-pressed=true].quiet {box-shadow:inset 0 0 0 1px var(--ink);border-color:var(--ink);font-weight:700}
  .swatch {padding:6px;width:46px;border-radius:50%;display:grid;place-items:center}
  .swatch span {width:30px;height:30px;border-radius:50%;background:var(--sample)}
  label {display:flex;align-items:center;flex-wrap:wrap}
  input {padding:3px;width:54px;cursor:pointer}
  .actions {margin-top:28px;flex-wrap:wrap}
</style>
