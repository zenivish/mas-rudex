<script lang="ts">
  import { onMount,tick } from 'svelte';
  import { LockKeyhole } from '@lucide/svelte';
  import App from './App.svelte';
  import { access,activity,gate,lockNow } from './lib/lock.svelte';
  let dialog:HTMLDialogElement;
  let input=$state<HTMLInputElement>();
  let mounted=$state(false);
  let password=$state('');
  let busy=$state(false);
  let error=$state('');

  async function enter(){
    if(busy)return;
    busy=true;
    error='';
    try {
      await access(gate.ready?'unlock':'status',password);
    } catch(e){
      error=typeof e==='string'?e:'Kunci tidak bisa diperiksa. Coba lagi.';
    } finally {
      password='';
      busy=false;
      await tick();
      if(gate.locked)input?.focus();
    }
  }
  onMount(()=>{void enter()});
  $effect(()=>{
    if(gate.locked){
      if(!dialog.open)dialog.showModal();
    }else{
      mounted=true;
      dialog.close();
    }
  });
</script>

<svelte:window onpointerdown={activity} onkeydown={activity} oninput={activity} onwheel={activity}/>
<svelte:document onvisibilitychange={()=>{if(document.hidden)lockNow()}}/>
{#if gate.warning&&!gate.locked}<p class="warning" role="alert">{gate.warning}</p>{/if}
{#if mounted}
  <div class="workspace" hidden={gate.locked} inert={gate.locked}><App/></div>
{/if}
<dialog bind:this={dialog} aria-labelledby="lock-title" oncancel={e=>e.preventDefault()}>
  <form onsubmit={e=>{e.preventDefault();void enter()}}>
    <LockKeyhole size={26} aria-hidden="true"/>
    <h2 id="lock-title">{gate.ready?'Buka Mas Rudex':'Mas Rudex'}</h2>
    {#if gate.ready}
      <label>Kata sandi aplikasi
        <input bind:this={input} type="password" autocomplete="current-password" required maxlength="256" bind:value={password} disabled={busy}/>
      </label>
    {/if}
    {#if error}<p role="alert" class="error">{error}</p>{/if}
    <button class="primary" disabled={busy}>{busy?'Memeriksa…':gate.ready?'Buka kunci':'Coba lagi'}</button>
  </form>
</dialog>

<style>
  dialog{width:min(390px,92vw);color:var(--ink)}
  dialog::backdrop{background:var(--base)}
  .warning{background:var(--panel);color:var(--ink);padding:12px 16px}
  form{display:grid;gap:18px}
  .workspace[hidden] :global(dialog){display:none!important}
</style>
