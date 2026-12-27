import {emptyDraft} from './campus';
import type {AcademicData,Meeting,Room} from './api/academics';
import type {Draft,Slot} from './capture';

export type Edit={summary:string;change:object};
type Proposal=Record<string,unknown>;
const value=(v:unknown)=>typeof v==='string'?v.trim():'';
const key=(s:string)=>s.trim().toLowerCase();
const invalid='Sebutkan nama, kelas atau tanggal yang lebih spesifik. Belum ada data yang diubah.';

export function sameSeries(list:Meeting[],source:Meeting){
  return list.filter(m=>source.series&&m.series===source.series&&!m.cancelled&&m.day===m.slot_date&&
    m.room_id===source.room_id&&m.start===source.start&&m.end===source.end&&m.kind===source.kind);
}
export function place(rooms:Room[],id:string|null){
  const r=rooms.find(r=>r.id===id);
  return {room:r?.name??'',building:r?.building??''};
}
export function academicProposal(p:Proposal,data:AcademicData|undefined,courses:[string,string][],names:boolean,classes:boolean):Draft|Edit{
  const name=value(p.name),old=value(p.old),kind=value(p.kind);
  const draft=emptyDraft();
  if(kind==='semester'){
    draft.label=name;
    draft.starts_on=value(p.start);draft.ends_on=value(p.end);
    if(Number.isInteger(p.weeks))draft.weeks=Number(p.weeks);
    return draft;
  }
  if(!data)throw 'Buat semester dulu untuk mengatur data kuliah.';
  if(kind==='event'&&name){
    draft.events=[{title:name,starts_on:value(p.start),ends_on:value(p.end)||value(p.start),holiday:p.holiday===true}];
    return draft;
  }
  if(['room','lecturer','course'].includes(kind)&&name){
    const list=kind==='room'?data.rooms:kind==='course'?data.courses:data.lecturers;
    if(old && ((kind==='lecturer'&&!names)||(kind==='room'&&!classes)))throw 'Aktifkan nama dosen atau jadwal dan ruang di Data yang dikirim.';
    const matches=list.filter(r=>key(r.name)===key(old));
    if(old&&matches.length!==1)throw invalid;
    const current=matches[0];
    if(list.some(r=>r.id!==current?.id&&key(r.name)===key(name)))throw 'Nama itu sudah ada. Periksa data di menu akademik.';
    const base=kind==='room'?{building:null}:kind==='lecturer'?{phone:null,email:null,notes:null}:{code:null,credits:null,section:null,lecturer_ids:[]};
    const record={...base,...current,id:current?.id??null,name};
    const detail=value(kind==='room'?p.building:kind==='course'?p.section:null);
    if(detail)Object.assign(record,kind==='room'?{building:detail}:{section:detail});
    const scope=current&&kind!=='course'?' · semua semester':'';
    return {summary:({room:'Ruangan',course:'Mata kuliah',lecturer:'Dosen'}[kind]??'')+' · '+(old?old+' → ':'Tambah ')+name+(detail?' · '+detail:'')+scope,change:{action:kind,data:record}};
  }
  const course=data.courses.find(c=>Number.isInteger(p.course)&&c.id===courses[Number(p.course)-1]?.[0]);
  if(!course)throw invalid;
  const c={name:course.name,section:course.section??'',tasks:[],meetings:[] as Slot[],lecturers:[] as string[]};
  draft.courses=[c];
  if(kind==='teach'&&name){
    if(old){
      if(!names)throw 'Aktifkan Nama dosen di Data yang dikirim untuk mengganti pengampu.';
      const previous=data.lecturers.filter(r=>course.lecturer_ids.includes(r.id)&&key(r.name)===key(old));
      const next=data.lecturers.filter(r=>key(r.name)===key(name));
      if(previous.length!==1||next.length!==1)throw 'Periksa nama pengampu. Tambahkan dosen baru ke daftar dosen terlebih dahulu.';
      if(course.lecturer_ids.includes(next[0].id))throw 'Dosen ini sudah mengampu mata kuliah tersebut.';
      const lecturer_ids=course.lecturer_ids.map(id=>id===previous[0].id?next[0].id:id);
      return {summary:course.name+' · '+previous[0].name+' → '+next[0].name,change:{action:'course',data:{...course,lecturer_ids}}};
    }
    c.lecturers=[name];
    return draft;
  }
  if(kind!=='meeting'||!classes)throw invalid;
  const original=value(p.original);
  const edit=p.mode==='edit'||p.mode==='series';
  if(!edit&&p.mode!=='add')throw invalid;
  const matches=data.meetings.filter(m=>!m.cancelled&&m.course_id===course.id&&m.day===original&&(!p.originalTime||p.originalTime===m.start));
  if(edit&&(!original||matches.length!==1))throw invalid;
  const m=edit?matches[0]:undefined;
  const replaces=m?(p.mode==='series'?sameSeries(data.meetings,m):[m]):undefined;
  if(m&&!replaces?.some(r=>r.id===m.id))throw invalid;
  const room=value(p.room);
  const day=value(p.day)||m?.day||'';
  let first=day;
  if(m&&p.mode==='series'&&replaces){
    if(!/^\d{4}-\d\d-\d\d$/.test(day))throw invalid;
    const delta=Date.parse(day)-Date.parse(m.day);
    if(!Number.isFinite(delta)||Math.abs(delta)>6*86400000)throw invalid;
    first=new Date(Date.parse(replaces[0].day)+delta).toISOString().slice(0,10);
  }
  c.meetings=[{day:first,start:value(p.start)||m?.start||'',end:value(p.end)||m?.end||'',
    kind:m?.kind??'lecture',weekly:p.mode==='series'||(!edit&&p.weekly===true),replaces,
    ...room?{room,building:value(p.building)}:place(data.rooms,m?.room_id??null)}];
  return draft;
}
