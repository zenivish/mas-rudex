<script lang="ts">
  import { ArrowUp,ArrowDown,SlidersHorizontal,GripVertical } from '@lucide/svelte';
  import { android } from '../device';
  import { labels,sections,presets,dashboardKey,type Section } from '../agenda';

  let {visible=$bindable()}:{visible:Section[]}=$props();
  let dialog:HTMLDialogElement;
  let order=$state<Section[]>([]);
  let enabled=$state<Section[]>([]);
  let error=$state('');
  let dragging=$state<Section>();
  function apply(ids:Section[]){
    enabled=[...ids];
    order=[...ids,...sections.filter(id=>!ids.includes(id))];
    error='';
  }
  function move(i:number,n:number){
    const [item]=order.splice(i,1);
    order.splice(i+n,0,item);
  }
  function save(){
    const result=order.filter(id=>enabled.includes(id));
    if(!result.length)return;
    try {
      localStorage.setItem(dashboardKey,JSON.stringify(result));
      visible=result;
      dialog.close();
    }catch {error='Pengaturan belum bisa disimpan di perangkat ini.'}
  }
</script>

<button class="quiet settings" aria-label="Atur dasbor" title="Atur dasbor" onclick={()=>{apply(visible);dialog.showModal()}}><SlidersHorizontal size={19}/></button>
<dialog bind:this={dialog} aria-labelledby="dash-title">
  <h2 id="dash-title">Atur dasbor</h2>
  <p>Pilih bagian yang ingin kamu lihat. Seret pegangan atau gunakan panah untuk mengatur urutan.</p>
  <div class="presets">
    {#if !android}
      <button class="quiet" onclick={()=>apply(['deadlines','late','draft','next','week'])}>Fokus tugas</button>
      <button class="quiet" onclick={()=>apply(['exam','events','week','classes','progress'])}>Masa ujian</button>
    {/if}
    {#each Object.entries(presets) as [name,ids]}
      <button class="quiet" onclick={()=>apply(ids)}>{name}</button>
    {/each}
  </div>
  <div class="items">
    {#each order as id,i (id)}
      <div class="item" role="group" aria-label={labels[id]}
        ondragover={e=>{if(dragging)e.preventDefault()}}
        ondrop={e=>{
          if(!dragging)return;
          e.preventDefault();
          const from=order.indexOf(dragging);
          move(from,i-from);
          dragging=undefined;
        }}>
        <span draggable="true" title="Seret untuk memindahkan" role="img" aria-label="Pegangan"
          ondragstart={e=>{dragging=id;e.dataTransfer?.setData('text/plain',id)}} ondragend={()=>dragging=undefined}><GripVertical size={16}/></span>
        <label><input type="checkbox" value={id} bind:group={enabled}/>{labels[id]}</label>
        <button class="quiet" aria-label={'Naikkan '+labels[id]} disabled={!i} onclick={()=>move(i,-1)}><ArrowUp size={16}/></button>
        <button class="quiet" aria-label={'Turunkan '+labels[id]} disabled={i===order.length-1} onclick={()=>move(i,1)}><ArrowDown size={16}/></button>
      </div>
    {/each}
  </div>
  {#if !enabled.length || error}<p role="alert">{error||'Pilih minimal satu bagian.'}</p>{/if}
  <div class="controls">
    <button class="quiet" onclick={()=>dialog.close()}>Batal</button>
    <button disabled={!enabled.length} onclick={save}>Simpan</button>
  </div>
</dialog>
<style>
  .settings,.presets,.item,label {display:flex;align-items:center;gap:8px}
  .settings {width:44px;min-height:44px;justify-content:center;padding:0;color:var(--soft);border:none}
  dialog[open] {display:flex;flex-direction:column;gap:12px}
  p {font-size:0.9375rem;color:var(--soft)}
  .items {overflow:auto;min-height:90px;padding:4px}
  .item {border-bottom:1px solid var(--line);padding:3px 0}
  .item button {display:grid;place-items:center;min-height:34px;padding:7px;border:0}
  .item span {cursor:grab;color:var(--soft);display:flex;padding:8px 0}
  label {flex:1;cursor:pointer;min-height:34px}
  .presets {flex-wrap:wrap}
  .presets button {padding:6px 10px;font-size:0.875rem}
  .controls {justify-content:flex-end}
</style>
