import worker from 'pdfjs-dist/build/pdf.worker.min.mjs?url';
import type { Input } from './api/semesters';
import type { Meeting } from './api/academics';

export type Profile={provider:string;model:string;port:number|null};
export type Slot={day:string;start:string;end:string;room:string;building:string;weekly:boolean;kind:Meeting['kind']};
export type Work={title:string;due:string;requirements:string;checklist:string[]};
export type Class={name:string;section:string;lecturers:string[];meetings:Slot[];tasks:Work[]};
export type Draft=Omit<Input,'time_zone'> & {weeks:number;zone:string;notes:string[];courses:Class[]};
export type Report={semester:boolean;planned:boolean;courses:number;lecturers:number;rooms:number;meetings:number;tasks:number;skipped:number;conflicts:string[]};

export const weekdays=['Minggu','Senin','Selasa','Rabu','Kamis','Jumat','Sabtu'];
const dayMs=86400000;
export function shift(start:string,days:number) {
  const stamp=Date.parse(start+'T00:00:00Z')+days*dayMs;
  if(!Number.isFinite(stamp))return '';
  const date=new Date(stamp);
  return date.getUTCFullYear()<=9999 ? date.toISOString().slice(0,10):'';
}
export function firstDate(day:string,start:string){
  const index=weekdays.findIndex(d=>d.toLowerCase()===day.toLowerCase().replace(/['’]/g,'').trim());
  if(index<0)return /^\d{4}-\d\d-\d\d$/.test(day)?day:'';
  return shift(start,(index-new Date(start+'T00:00:00Z').getUTCDay()+7)%7);
}
export function checkDates(draft:Draft){
  for(const c of draft.courses){
    if(c.name.trim() && c.name.trim().toLowerCase()===draft.label.trim().toLowerCase()){
      draft.notes.push('Nama semester sama dengan nama mata kuliah. Periksa kembali judul semester.');
      draft.label='';
    }
    if(c.meetings.length>1 && c.lecturers.length>1)
      draft.notes.push('Ada beberapa dosen dan jadwal di '+c.name+'. Pastikan semua pertemuan ini untuk mata kuliah yang sama.');
    for(const m of c.meetings){
      if(!m.kind)m.kind='lecture';
      m.start=m.start.replace('.',':');
      m.end=m.end.replace('.',':');
      if(m.start.length===4)m.start='0'+m.start;
      if(m.end.length===4)m.end='0'+m.end;
    }
    for(const t of c.tasks){
      t.due=t.due.trim().replace(' ','T');
      if(t.due && (!/^\d{4}-\d\d-\d\dT(?:[01]\d|2[0-3]):[0-5]\d$/.test(t.due) ||
          shift(t.due.slice(0,10),0)!==t.due.slice(0,10))){
        t.requirements=(t.requirements+'\nTenggat dari sumber: '+t.due).trim();
        draft.notes.push('Lengkapi waktu pengumpulan untuk '+t.title+'.');
        t.due='';
      }
    }
  }
}
function canvas(width:number,height:number){
  const el=document.createElement('canvas');
  el.width=Math.ceil(width);el.height=Math.ceil(height);
  const ctx=el.getContext('2d',{alpha:false});
  if(!ctx)throw 'Gambar tidak bisa diproses.';
  ctx.fillStyle='white';
  ctx.fillRect(0,0,el.width,el.height);
  return {el,ctx};
}
function encode(el:HTMLCanvasElement){
  const jpeg=el.toDataURL('image/jpeg',0.9).split(',')[1];
  if(!jpeg || jpeg.length>4000000)throw 'Gambar terlalu besar. Potong bagian yang diperlukan.';
  return jpeg;
}
export async function readSource(file:File,asImage=false){
  if(file.size>12*1024*1024)throw 'Ukuran file maksimal 12 MiB.';
  const images:string[]=[];
  let text='';
  if(/\.(txt|csv|tsv)$/i.test(file.name)){
    text=await file.text();
  }else if(/\.(png|jpe?g|webp)$/i.test(file.name)){
    const bitmap=await createImageBitmap(file);
    try{
      const ratio=Math.min(1,1800/Math.max(bitmap.width,bitmap.height));
      const {el,ctx}=canvas(bitmap.width*ratio,bitmap.height*ratio);
      ctx.drawImage(bitmap,0,0,el.width,el.height);
      images.push(encode(el));
    }finally{bitmap.close()}
  }else if(/\.pdf$/i.test(file.name)){
    const pdf=await import('pdfjs-dist');
    pdf.GlobalWorkerOptions.workerSrc=worker;
    const job=pdf.getDocument({data:new Uint8Array(await file.arrayBuffer()),useWasm:false,useWorkerFetch:false,isOffscreenCanvasSupported:false});
    try{
      const doc=await job.promise;
      if(doc.numPages>30)throw 'Pilih PDF maksimal 30 halaman.';
      for(let n=1;n<=doc.numPages;n++){
        const page=await doc.getPage(n);
        let content='';
        if(!asImage){
          const rows=new Map<number,{x:number;value:string}[]>();
          for(const item of (await page.getTextContent()).items){
            if(!('str' in item)||!item.str.trim())continue;
            const y=Math.round(item.transform[5]/3);
            if(!rows.has(y))rows.set(y,[]);
            rows.get(y)!.push({x:item.transform[4],value:item.str});
          }
          content=[...rows.entries()].sort((a,b)=>b[0]-a[0]).map(([,row])=>row.sort((a,b)=>a.x-b.x).map(cell=>cell.value).join(' ')).join('\n');
        }
        if(content.trim())text+='\nHalaman '+n+'\n'+content;
        else{
          if(images.length>=4)throw 'Maksimal 4 halaman bergambar per analisis. Pilih halaman yang diperlukan.';
          const base=page.getViewport({scale:1});
          const viewport=page.getViewport({scale:Math.min(3,1800/Math.max(base.width,base.height))});
          const {el}=canvas(viewport.width,viewport.height);
          await page.render({canvas:el,viewport}).promise;
          images.push(encode(el));
        }
        page.cleanup();
      }
    }finally{await job.destroy()}
  }else throw 'Pilih PDF, PNG, JPG, WebP, TXT, CSV atau TSV.';
  if(text.length>16000)throw 'Teks lebih dari 16.000 karakter. Pilih bagian yang diperlukan.';
  if(!text.trim()&&!images.length)throw 'Tidak ada teks atau gambar yang terbaca.';
  return {text:text.trim(),images};
}
