// Run with Node 24+. These simulated coordinates contain no campus data.
import test from 'node:test';
import assert from 'node:assert/strict';
import {calendar,timetable,calendarText} from '../src/lib/campus.ts';

test('tabel aSc tetap terbaca saat teks PDF tidak berurutan',()=>{
  const cell=(str,x,y,width=10)=>({str,width,transform:[1,0,0,1,x,y]});
  const cells=[
    cell('Senin',0,300),cell('Selasa',0,250),
    cell('07:00 - 07:50',100,355),cell('08:00 - 08:50',150,355),
    cell('Kode Nama',0,110,70),cell('XX',0,100),cell('Dosen Contoh',30,100),
    cell('XX',165,282),cell('Contoh',125,300),cell('Lab 1',82,282),
  ];
  const result=timetable(cells,'A');
  const c=result.courses[0];
  assert.equal(c.section,'A');
  assert.deepEqual(c.lecturers,['Dosen Contoh']);
  assert.deepEqual(c.meetings,[{day:'Senin',start:'07:00',end:'08:50',room:'Lab 1',building:'',weekly:true,kind:'lecture'}]);
  cells[7].str='Tidak dikenal';
  assert.equal(timetable(cells,'A'),undefined);
});

test('kalender memisahkan semester dan menolak tanggal yang harinya salah',()=>{
  const line=(x,y,text)=>text.split(' ').map((s,i)=>[x+i*35,y,s]);
  const words=[
    ...line(100,100,"Sen 03 Jan '28 Jum 07 Jan '28"),...line(500,100,'Kuliah Semester Ganjil'),
    ...line(1100,100,"Sen 05 Feb '29 Jum 09 Feb '29"),...line(1500,100,'Kuliah Semester Genap'),
    ...line(1100,160,"Sen 05 Feb '29 Sel 06 Feb '29"),...line(1500,160,'Ujian UTS')
  ];
  const terms=calendar(words);
  assert.deepEqual(terms.map(t=>t.starts_on),['2028-01-03','2029-02-05']);
  assert.equal(terms[0].events.length,0);
  assert.equal(terms[1].events[0].ends_on,'2029-02-06');
  words[1][2]='04';
  assert.equal(calendar(words).length,1);
});

test('registrasi, remedial dan libur lintas tahun tidak memperpanjang perkuliahan',()=>{
  const line=(x,y,text)=>text.split(' ').map((s,i)=>[x+i*35,y,s]);
  const words=[
    ...line(100,100,"Sen 07 Sep '26 Jum 18 Des '26"),...line(500,100,'Kuliah Semester Ganjil'),
    ...line(1100,100,"Sen 05 Feb '29 Jum 09 Feb '29"),...line(1500,100,'Kuliah Semester Genap'),
    ...line(100,130,"Sen 31 Agu 2026 Pengisian KRS"),
    ...line(100,160,"Sen 21 Des '26 Jum 25 Des '26 Pekan Remedial"),
    ...line(100,190,"Sen 28 Des '26 Jum 08 Jan '27 Libur Akhir Semester"),
    ...line(100,220,"Sen 31 Agu 2026 Pengisian KRS")
  ];
  const [term]=calendar(words);
  assert.equal(term.ends_on,'2026-12-18');
  assert.deepEqual(term.events.map(e=>[e.title,e.ends_on,e.holiday]),[
    ['Pengisian KRS','2026-08-31',false],['Pekan remedial','2026-12-25',false],['Libur akhir semester','2027-01-08',true]
  ]);
});

test('kalender teks satu semester, tanggal tunggal dan lintas bulan',()=>{
  const draft=calendarText('KRS 4 Januari 2027\nPekan remedial 12–16 Januari 2027\nLibur akhir semester 27 Januari - 9 Februari 2027\nUTS 31 Februari 2027');
  assert.deepEqual(draft.events.map(e=>e.starts_on),['2027-01-04','2027-01-12','2027-01-27']);
  assert.equal(draft.events[2].ends_on,'2027-02-09');
  assert.throws(()=>calendarText('UAS 31 Februari 2027'));
});
