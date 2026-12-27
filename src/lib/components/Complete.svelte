<script lang="ts">
  import { Check, FilePenLine } from '@lucide/svelte';
  import type { TaskSummary } from '../api/tasks';
  let {task,disabled,change}:{task:TaskSummary;disabled:boolean;change:(id:string,submitted:boolean)=>void}=$props();
  const done=$derived(task.status==='submitted');
  const label=$derived((done?'Buka kembali ':'Tandai sudah dikumpulkan · ')+task.title);
</script>
{#if task.status==='draft'}
  <span title="Draf"><FilePenLine size={18}/></span>
{:else}
  <button {disabled} aria-label={label} title={label} onclick={()=>change(task.id,!done)}>
    <i class={{done}}>{#if done}<Check size={14} strokeWidth={3}/>{/if}</i>
  </button>
{/if}
<style>
  button,span,i {display:grid;place-items:center}
  button,span {flex:none;width:44px;height:44px;padding:0;background:none;color:var(--ink);border:0}
  button:hover {box-shadow:none;background:var(--hover)}
  i {width:20px;height:20px;border:1.6px solid var(--ink);border-radius:50%}
  .done {background:var(--accent);color:var(--on-accent);border-color:var(--accent)}
</style>
