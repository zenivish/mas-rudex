<script lang="ts">
  import { academicData,type AcademicData,type AcademicEvent } from '../api/academics';
  import type { Semester } from '../api/semesters';
  import { android } from '../device';
  import { iso,stamp,dayMs,exam } from '../agenda';

  let {semester,saved}:{semester:Semester;saved:(result:AcademicData,date:string)=>void}=$props();
  const minDay=$derived(iso(stamp(semester.starts_on)-(android?0:90)*dayMs));
  const maxDay=$derived(iso(stamp(semester.ends_on)+(android?0:90)*dayMs));
  let dialog:HTMLDialogElement;
  let original=$state<AcademicEvent>();
  let title=$state(''),start=$state(''),end=$state(''),kind=$state('');
  let error=$state(''),busy=$state(false);

  export function open(day:string,event?:AcademicEvent){
    original=event;
    title=event?.title??'';
    start=event?.starts_on??(day<minDay?minDay:day>maxDay?maxDay:day);
    end=event?.ends_on??start;
    kind=event?.holiday?'Libur':exam(title);
    error='';
    dialog.showModal();
  }
  async function save(e:SubmitEvent){
    e.preventDefault();
    if(busy)return;
    busy=true;
    error='';
    const name=title.trim();
    const prefix=kind==='UTS'||kind==='UAS'?kind:'';
    if(kind!=='Libur' && exam(name) && exam(name)!==prefix){
      error='Sesuaikan jenis kegiatan dengan nama ujian atau ganti namanya.';
      busy=false;
      return;
    }
    const data={title:prefix && exam(name)!==prefix?prefix+(name?' · '+name:''):name,starts_on:start,ends_on:end,holiday:kind==='Libur'};
    try{
      const result=await academicData(semester.id,{action:'save_event',data,original});
      if(!('courses' in result))throw 'Kegiatan belum tersimpan.';
      saved(result,start);
      dialog.close();
    }catch(e){error=typeof e==='string'?e:'Kegiatan belum bisa disimpan.'}
    finally{busy=false}
  }
</script>

<dialog bind:this={dialog} aria-labelledby="event-name" oncancel={e=>{if(busy)e.preventDefault()}}>
  <h2 id="event-name">{original?'Edit':'Tambah'} kegiatan</h2>
  <form onsubmit={save}>
    <fieldset disabled={busy}>
      <label>Jenis kegiatan
        <select bind:value={kind}>
          <option value="">Kegiatan lainnya</option>
          <option>Libur</option><option>UTS</option><option>UAS</option>
        </select>
      </label>
      <label>Nama kegiatan
        <input bind:value={title} required={kind!=='UTS' && kind!=='UAS'} maxlength="120" placeholder={kind||'Contoh: Seminar kampus'}/>
      </label>
      <label>Mulai
        <input type="date" required min={minDay} max={maxDay} bind:value={start}
          onchange={e=>{if(end<e.currentTarget.value)end=e.currentTarget.value}}/>
      </label>
      <label>Selesai
        <input type="date" required min={start} max={maxDay} bind:value={end}/>
      </label>
      <p>Nama yang memuat UTS atau UAS ditandai sebagai ujian. Jadwal kuliah yang sudah ada tetap berlaku.</p>
      {#if error}<p class="error" role="alert">{error}</p>{/if}
      <div class="controls">
        <button type="button" class="quiet" onclick={()=>dialog.close()}>Batal</button>
        <button type="submit">Simpan kegiatan</button>
      </div>
    </fieldset>
  </form>
</dialog>
<style>
  p {font-size:0.875rem;color:var(--soft)}
  .controls {justify-content:flex-end;flex-wrap:wrap}
</style>
