import test from 'node:test';
import assert from 'node:assert/strict';
import { semesterInfo, exam, loadDashboard, presets } from '../src/lib/agenda.ts';

test('Minggu berganti Senin meski semester dimulai tengah pekan',()=>{
  const info=date=>semesterInfo(date,{starts_on:'2026-12-30',ends_on:'2027-01-05',label:'Semester 2'});
  assert.equal(info('2026-12-29').progress,0);
  assert.equal(info('2026-12-29').title,'Mulai 1 hari lagi · Semester 2');
  assert.equal(info('2027-01-03').title,'Minggu ke-1 · Semester 2');
  assert.equal(info('2027-01-04').title,'Minggu ke-2 · Semester 2');
  assert.equal(info('2027-01-05').total,2);
  assert.equal(info('2027-01-05').progress,100);
  assert.equal(info('2027-01-06').title,'Semester selesai · Semester 2');
});

test('Nama ujian lengkap dan singkatan dikenali sebagai kata utuh',()=>{
  assert.equal(exam('Pekan uts'),'UTS');
  assert.equal(exam('Ujian Tengah Semester'),'UTS');
  assert.equal(exam('UJIAN AKHIR SEMESTER'),'UAS');
  assert.equal(exam('UAS · Statistik'),'UAS');
  assert.equal(exam('Penguasaan materi'),'');
});

test('Preferensi rusak kembali ke bawaan, urutan yang sah dipertahankan',()=>{
  const old=Object.getOwnPropertyDescriptor(globalThis,'localStorage');
  let stored;
  try {
    Object.defineProperty(globalThis,'localStorage',{configurable:true,value:{getItem:()=>stored}});
    for(stored of ['oops','[]','["tidak dikenal"]'])assert.deepEqual(loadDashboard(),presets.Standar);
    stored='["next","term","next"]';
    assert.deepEqual(loadDashboard(),['next','term']);
  }finally{
    if(old)Object.defineProperty(globalThis,'localStorage',old);
    else delete globalThis.localStorage;
  }
});
