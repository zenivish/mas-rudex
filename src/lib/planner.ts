import type {Board, TaskSummary} from './api/tasks';
import type {Semester} from './api/semesters';

type Priority=TaskSummary['priority'];
const labels={high:'Tinggi',normal:'Normal',low:'Rendah'};
const invalid='Rencana belum valid. Sebutkan tugas, mata kuliah dan tanggal dengan lebih spesifik.';
function priority(value:unknown):Priority {
  if(value==='high'||value==='normal'||value==='low')return value;
  throw invalid;
}
function title(value:unknown,max:number){
  if(typeof value!=='string'||!value.trim()||value.length>max||/[\x00-\x1f\x7f]/.test(value))throw invalid;
  return value.trim();
}
function date(value:unknown,time=false){
  if(typeof value!=='string'||!(time?/^\d{4}-\d\d-\d\dT\d\d:\d\d$/:/^\d{4}-\d\d-\d\d$/).test(value))throw invalid;
  const ms=Date.parse(value+(time?'Z':'T00:00:00Z'));
  if(!Number.isFinite(ms)||new Date(ms).toISOString().slice(0,value.length)!==value)throw invalid;
  return ms;
}
function item<T>(values:T[],index:unknown){
  if(typeof index!=='number'||!Number.isInteger(index)||index<1||index>values.length)throw invalid;
  return values[index-1];
}
function fields(row:Record<string,unknown>,allowed:string[]){
  if(Object.keys(row).some(k=>k!=='kind'&&!allowed.includes(k)))throw invalid;
}

export function compilePlan(raw:unknown,board:Board,semester:Semester,allowTasks:boolean,allowCalendar:boolean){
  if(!Array.isArray(raw)||raw.length>10)throw invalid;
  const offset=board.offset_seconds;
  const dueAt=(s:unknown)=>date(s,true)/1000-offset;
  const show=(due:number|null)=>due===null?'Tanpa tenggat':new Date((due+offset)*1000).toISOString().slice(0,16).replace('T',' ');
  const seen=new Set<string>();
  function once(key:string){
    if(seen.has(key))throw 'Ada langkah ganda. Gabungkan perubahan untuk objek yang sama.';
    seen.add(key);
  }
  const tasks=board.priority_order.map(id=>board.tasks.find(t=>t.id===id));
  return raw.map((entry:unknown)=>{
    if(!entry||typeof entry!=='object'||Array.isArray(entry))throw invalid;
    const p=entry as Record<string,unknown>;
    if(p.kind==='event'&&allowCalendar){
      fields(p,['title','start','end','holiday']);
      const name=title(p.title,120);
      const start=date(p.start),end=date(p.end);
      if(start>end||start<date(semester.starts_on)-90*86400000||end>date(semester.ends_on)+90*86400000||typeof p.holiday!=='boolean')throw invalid;
      once(JSON.stringify(['event',name,p.start]));
      return {label:(p.holiday?'Libur · ':'Kalender · ')+name,detail:p.start+(p.end===p.start?'':' hingga '+p.end),
        step:{kind:'event',data:{title:name,starts_on:p.start,ends_on:p.end,holiday:p.holiday}}};
    }
    if(!allowTasks)throw 'Aktifkan akses tugas di Data yang dikirim untuk mengusulkan perubahan tugas.';
    if(p.kind==='create'){
      fields(p,['title','course','minutes','due','priority']);
      const [course,name]=item(board.courses,p.course);
      const task=title(p.title,200), minutes=p.minutes??null;
      if(minutes!==null&&(typeof minutes!=='number'||!Number.isInteger(minutes)||minutes<1||minutes>60000))throw invalid;
      const due=p.due==null?null:dueAt(p.due);
      const level=priority(p.priority??'normal');
      once(JSON.stringify(['create',course,task.toLowerCase()]));
      if(board.tasks.some(t=>t.course_id===course&&t.status!=='submitted'&&t.title.toLowerCase()===task.toLowerCase()))throw 'Tugas aktif dengan judul itu sudah ada.';
      return {label:'Buat tugas · '+task,detail:[name,show(due),labels[level],minutes?minutes+' menit':''].filter(Boolean).join(' · '),
        step:{kind:'create',course,name,title:task,minutes,due,priority:level}};
    }
    if(p.kind==='update'){
      fields(p,['task','due','priority']);
      const t=item(tasks,p.task);
      if(!t?.course_id||t.status==='submitted'||t.status==='draft')throw invalid;
      const name=new Map(board.courses).get(t.course_id);
      if(!name)throw invalid;
      once('update:'+t.id);
      const due=p.due===undefined?t.due_at:dueAt(p.due);
      const level=p.priority===undefined?t.priority:priority(p.priority);
      const changes=[];
      if(due!==t.due_at)changes.push(show(t.due_at)+' → '+show(due));
      if(level!==t.priority)changes.push(labels[t.priority]+' → '+labels[level]);
      if(!changes.length)throw 'Tidak ada perubahan pada '+t.title+'.';
      return {label:'Ubah tugas · '+t.title,detail:[name,...changes].join(' · '),
        step:{kind:'update',id:t.id,course:t.course_id,name,title:t.title,old_due:t.due_at,old_priority:t.priority,due,priority:level}};
    }
    throw 'Tindakan tidak diizinkan atau tidak dikenali. Belum ada perubahan.';
  });
}

type Agenda=Pick<import('./api/academics').AcademicData,'meetings'|'events'>;
export function freeTime(tool:unknown,data:Agenda,semester:Semester,today:string){
  const denied='Permintaan waktu kosong tidak valid. Pilih 1–7 hari dalam masa kuliah.';
  if(!tool||typeof tool!=='object')throw denied;
  const p=tool as Record<string,unknown>;
  fields(p,['kind','start','days','minutes']);
  if(p.kind!=='free_time'||typeof p.days!=='number'||!Number.isInteger(p.days)||p.days<1||p.days>7||
    typeof p.minutes!=='number'||!Number.isInteger(p.minutes)||p.minutes<15||p.minutes>720)throw denied;
  const start=date(p.start),dayMs=86400000;
  if(start<date(today.slice(0,10))||start<date(semester.starts_on)||start+(p.days-1)*dayMs>date(semester.ends_on))throw denied;
  const toMin=(t:string)=>Number(t.slice(0,2))*60+Number(t.slice(3,5));
  const clock=(n:number)=>String(Math.floor(n/60)).padStart(2,'0')+':'+String(n%60).padStart(2,'0');
  const result=[];
  for(let i=0;i<p.days;i++){
    const day=new Date(start+i*dayMs).toISOString().slice(0,10);
    if(data.events.some(e=>e.starts_on<=day&&e.ends_on>=day)){result.push({day,skipped:true});continue}
    let cursor=Math.max(8*60,day===today.slice(0,10)?toMin(today.slice(11,16))+1:0);
    const slots=[];
    const blocks=data.meetings.filter(m=>!m.cancelled&&m.day===day)
      .map(m=>[toMin(m.start),toMin(m.end)]).sort((a,b)=>a[0]-b[0]);
    for(const [a,b] of [...blocks,[20*60,20*60]]){
      const end=Math.min(a,20*60);
      if(end-cursor>=p.minutes)slots.push(clock(cursor)+'-'+clock(end));
      cursor=Math.max(cursor,b);
      if(cursor>=20*60)break;
    }
    result.push({day,slots});
  }
  return JSON.stringify(result);
}
