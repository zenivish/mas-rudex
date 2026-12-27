export const dayMs=86400000;
export const stamp=(date:string)=>Date.parse(date+'T00:00:00Z');
export const iso=(ms:number)=>new Date(ms).toISOString().slice(0,10);
export const mondayOf=(date:string)=>stamp(date)-((new Date(stamp(date)).getUTCDay()+6)%7)*dayMs;

export function semesterInfo(day:string,term:{starts_on:string;ends_on:string;label:string}){
  const {starts_on:start,ends_on:end,label}=term;
  const week=(date:string)=>1+(mondayOf(date)-mondayOf(start))/(7*dayMs);
  const days=(stamp(start)-stamp(day))/dayMs;
  const status=days>0?'Mulai '+days+' hari lagi':day>end?'Semester selesai':'Minggu ke-'+week(day);
  const progress=Math.max(0,Math.min(100,Math.round(100*(1-days)/(1+(stamp(end)-stamp(start))/dayMs))));
  return {status,title:status+' · '+label,progress,total:week(end)};
}

export function exam(title:string){
  if(/\b(UTS|ujian tengah semester)\b/i.test(title))return 'UTS';
  if(/\b(UAS|ujian akhir semester)\b/i.test(title))return 'UAS';
  return '';
}

export const labels={
  term:'Informasi semester',progress:'Progres semester',exam:'Hitung mundur ujian',
  week:'Kalender mingguan',summary:'Ringkasan aktivitas',next:'Kelas berikutnya',
  classes:'Jadwal kuliah',deadlines:'Tenggat terdekat',events:'Agenda akademik',
  late:'Tugas terlambat',draft:'Draf tugas'
};
export type Section=keyof typeof labels;
export const sections=Object.keys(labels) as Section[];
export const presets:Record<string,Section[]>={
  Minimalis:['term','next','deadlines'],
  Standar:sections.filter(id=>id!=='summary' && id!=='draft'),
  Lengkap:sections
};
export const dashboardKey='masrudex.dashboard.v1';
export function loadDashboard():Section[]{
  try {
    const ids=JSON.parse(localStorage.getItem(dashboardKey)??'null');
    if(Array.isArray(ids) && ids.length && ids.every(id=>sections.includes(id)))return [...new Set<Section>(ids)];
  }catch { /* Preferensi lokal tidak tersedia. */ }
  return presets.Standar;
}
