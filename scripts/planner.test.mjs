import test from 'node:test';
import assert from 'node:assert/strict';
import {compilePlan,freeTime} from '../src/lib/planner.ts';

const term={starts_on:'2026-09-01',ends_on:'2027-01-31'};
const board={courses:[['c','Java']],offset_seconds:25200,priority_order:['t'],
  tasks:[{id:'t',course_id:'c',title:'Praktikum',priority:'normal',due_at:null,status:'todo'}]};
const create={kind:'create',course:1,title:'Laporan',due:'2026-12-30T08:00',minutes:45};
const update={kind:'update',task:1,priority:'high'};
const event={kind:'event',title:'Remedial',start:'2027-01-04',end:'2027-01-06',holiday:false};
const plan=(steps,tasks=true,calendar=true)=>compilePlan(steps,board,term,tasks,calendar);

test('nomor lokal, zona kampus, prioritas dan kalender',()=>{
 const [a,b,c]=plan([create,update,event]);
 assert.equal(a.step.due,Date.parse('2026-12-30T01:00Z')/1000);
 assert.equal(b.step.id,'t');
 assert.equal(b.step.old_priority,'normal');
 assert.equal(c.step.data.ends_on,event.end);
 assert.deepEqual(plan([]),[]);
});

test('tolak izin yang mati, ID model, duplikat, tanggal palsu dan langkah berlebih',()=>{
 for(const steps of [[create,create],[update,update],[{...create,id:'x'}],[{kind:'delete'}],
   [{...event,start:'2026-02-30'}],[{...create,due:'2026-12-13T25:00'}],
   [{...update,priority:'root'}],[{...update,task:2}],Array(11).fill(create)])assert.throws(()=>plan(steps));
 assert.throws(()=>plan([event],true,false));
 assert.throws(()=>plan([update],false,true));
});

test('slot waktu lokal melewati kelas tumpang tindih, kegiatan, dan jam lampau',()=>{
 const day='2026-12-28';
 const data={meetings:[{day,start:'10:00',end:'12:00'},{day,start:'11:00',end:'13:00'},
 {day,start:'14:00',end:'16:00',cancelled:true}],events:[{starts_on:'2026-12-29',ends_on:'2026-12-30'}]};
 const tool={kind:'free_time',start:day,days:2,minutes:60};
 const run=t=>JSON.parse(freeTime(t,data,term,day+'T09:30'));
 assert.deepEqual(run(tool),[{day,slots:['13:00-20:00']},{day:'2026-12-29',skipped:true}]);
 assert.throws(()=>run({...tool,days:8}));
 assert.throws(()=>run({...tool,kind:'sql'}));
 assert.throws(()=>run({...tool,start:'2026-12-27'}));
});
