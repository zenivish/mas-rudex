<script lang="ts">
  import {tick} from 'svelte';
  import {invoke} from '@tauri-apps/api/core';
  type Impact={name:string;state:string;courses:number;meetings:number;tasks:number;reports:number};
  let dialog:HTMLDialogElement;
  let cancel:HTMLButtonElement;
  let semester_id='';
  let course_id=$state<string|null>(null);
  let impact=$state<Impact>();
  let busy=$state(false);
  let keep=$state(true);
  let error=$state('');
  let refresh:()=>Promise<void>;
  export function open(semester:string,course:string|null,after:()=>Promise<void>){
    semester_id=semester;
    course_id=course;
    refresh=after;
    impact=undefined;
    error='';
    keep=true;
    dialog.showModal();
    void request(null);
  }
  async function request(expected:Impact|null){
    if(busy)return;
    busy=true;
    error='';
    try{
      const result=await invoke<Impact>('transfer_data',{request:{action:'remove',semester_id,course_id,expected,keep_tasks:keep}});
      if(!expected)impact=result;
      else {
        dialog.close();
        await refresh();
      }
    }catch(e){error=typeof e==='string'?e:'Data belum bisa diproses.'}
    finally{
      busy=false;
      await tick();
      if(dialog.open)cancel.focus({preventScroll:true});
    }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="remove-title" oncancel={e=>{if(busy)e.preventDefault()}}>
  <h2 id="remove-title">Hapus {course_id?'mata kuliah':'semester'}?</h2>
  {#if impact}
    <p><strong>{impact.name}</strong></p>
    <p>{course_id?'Mata kuliah ini':impact.courses+' mata kuliah'} dan {impact.meetings} pertemuan akan dihapus, termasuk yang dibatalkan. Dosen dan ruangan tetap tersimpan.</p>
    {#if !course_id && impact.state==='active'}<p>Setelah ini, pilih semester aktif yang baru.</p>{/if}
    {#if impact.tasks}
      <label><input type="checkbox" bind:checked={keep} disabled={busy}/>Simpan {impact.tasks} tugas sebagai draf</label>
      <p>{keep?'Status dan tenggat dihapus. Checklist, riwayat asisten dan laporan tetap tersimpan.':impact.tasks+' tugas, '+impact.reports+' laporan, checklist dan riwayat asisten ikut dihapus.'}</p>
    {/if}
    <p>Mas Rudex menyimpan satu cadangan sebelum penghapusan. Salinan ini menggantikan cadangan penghapusan sebelumnya. Pulihkan lewat Data dan cadangan.</p>
  {:else if busy}<p role="status">Memeriksa data terkait…</p>{/if}
  {#if error}<p role="alert" class="error">{error}</p>{/if}
  <div class="actions">
    <button bind:this={cancel} class="quiet" disabled={busy} onclick={()=>dialog.close()}>Batal</button>
    {#if impact}<button disabled={busy} onclick={()=>request(impact!)}>{busy?'Menghapus…':course_id?'Hapus mata kuliah':'Hapus semester'}</button>{/if}
  </div>
</dialog>
<style>
  p {margin:14px 0;line-height:1.5;color:var(--soft);overflow-wrap:anywhere}
  strong {color:var(--ink)}
  label {display:flex;align-items:center;min-height:44px}
  .actions {justify-content:flex-end;padding-top:8px}
</style>
