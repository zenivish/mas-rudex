import type {Draft} from './capture';


type Cell={str:string;transform:number[];width:number};
export function emptyDraft(label=''):Draft{
  return {label,starts_on:'',ends_on:'',weeks:0,zone:'',courses:[],notes:[],events:[]};
}

// aSc places the room at the left edge and lecturer code at the right edge
// of each merged cell. Text order alone loses the duration and day.
export function timetable(items:Cell[],section:string){
  const cells=items.map(i=>({s:i.str.trim(),x:i.transform[4],y:i.transform[5],right:i.transform[4]+i.width})).filter(i=>i.s);
  const times=cells.filter(c=>/^\d\d?:\d\d\s*-\s*\d\d?:\d\d$/.test(c.s)).sort((a,b)=>a.x-b.x);
  const days=cells.filter(c=>/^(Senin|Selasa|Rabu|Kamis|Jumat|Sabtu|Minggu)$/i.test(c.s)).sort((a,b)=>b.y-a.y);
  const key=cells.find(c=>/^Kode\s+Nama$/i.test(c.s));
  if(times.length<2||days.length<2||!key)return;
  const pitch=(times[times.length-1].x-times[0].x)/(times.length-1);
  const row=days[0].y-days[1].y;
  if(pitch<=0||row<=0)return;
  const names=new Map<string,string>();
  for(const code of cells.filter(c=>c.y<key.y && Math.abs(c.x-key.x)<4 && /^[A-Z0-9]+$/.test(c.s))){
    const name=cells.find(c=>c.x>code.right && c.x<key.right+8 && Math.abs(c.y-code.y)<2);
    if(name&&!names.has(code.s))names.set(code.s,name.s);
    else return;
  }
  const term=cells.find(c=>/^SEM\./i.test(c.s))?.s.match(/(ganjil|genap).*?(\d{4}\/\d{4})/i);
  const draft=emptyDraft(term?(term[1].toUpperCase()==='GANJIL'?'Ganjil ':'Genap ')+term[2]:'');
  const index=(x:number)=>Math.round((x-(times[0].x+times[0].right)/2)/pitch);
  for(const day of days){
    const line=cells.filter(c=>c.x>day.right && Math.abs(c.y-day.y)<row*.48).sort((a,b)=>a.x-b.x);
    const titles=line.filter(c=>Math.abs(c.y-day.y)<row*.16);
    const foot=line.filter(c=>c.y<day.y-row*.16);
    if(foot.length!==titles.length*2||line.length!==titles.length+foot.length)return;
    for(const [i,title] of titles.entries()){
      const room=foot[i*2],code=foot[i*2+1];
      const first=index(room.x),last=index(code.right);
      const name=names.get(code.s);
      if(!name||!times[first]||!times[last]||last<first||Math.abs(index((title.x+title.right)/2)-(first+last)/2)>.6)return;
      const start=times[first].s.split('-')[0].trim().padStart(5,'0');
      const end=times[last].s.split('-')[1].trim().padStart(5,'0');
      draft.courses.push({name:title.s,section,lecturers:[name],tasks:[],meetings:[
        {day:day.s,start,end,room:room.s,building:'',kind:/^prak/i.test(title.s)?'lab':'lecture',weekly:true}
      ]});
    }
  }
  if(draft.courses.length)return draft;
}

const activities:[RegExp,string][]=[
  [/libur(?:an)? (?:akhir |antar |antar-)?semester|libur akhir kuliah/i,'Libur akhir semester'],
  [/libur idul fitri/i,'Libur Idul Fitri'],[/cuti bersama/i,'Cuti bersama'],
  [/remedi|ujian (?:ulang|perbaikan)/i,'Pekan remedial'],
  [/pekan tenang|minggu tenang/i,'Pekan tenang'],
  [/\bUTS\b|ujian tengah semester/i,'UTS'],[/\bUAS\b|ujian akhir semester/i,'UAS'],
  [/perubahan KRS|revisi KRS/i,'Perubahan KRS'],[/\bKRS\b/i,'Pengisian KRS'],
  [/\bUKT\b/i,'Pembayaran UKT'],[/registrasi|daftar ulang/i,'Registrasi'],
  [/\bKHS\b/i,'Penerbitan KHS'],[/pengumuman nilai/i,'Pengumuman nilai'],[/yudisium/i,'Yudisium']
];
function academicTitle(label:string){return activities.find(([pattern])=>pattern.test(label))?.[1]}
type Word=[number,number,string];
const months=['jan','feb','mar','apr','mei','jun','jul','agu','sep','okt','nov','des'];
const weekday=/^(mgg|sen|sel|sei|rab|kam|jum|sab)$/i;
function parseDate(words:string[],fallbackYear?:number,pairedMonth?:number){
  const day=Number(words[1]);
  const month=months.indexOf(words[2]?.slice(0,3).toLowerCase())+1||pairedMonth;
  const yearText=words.slice(2).join(' ').replace(/(['’]) +/g,'$1').match(/(?:['’](\d\d)|\b(20\d\d)\b)/);
  const year=yearText?(yearText[2]?Number(yearText[2]):2000+Number(yearText[1])):fallbackYear;
  if(!day||!month||!year)return '';
  const d=new Date(Date.UTC(year,month-1,day));
  const expected=['mgg','sen','sel','rab','kam','jum','sab'].indexOf(words[0]?.toLowerCase().replace('sei','sel'));
  return d.getUTCDate()===day && expected===d.getUTCDay()?d.toISOString().slice(0,10):'';
}

// Read the two semester columns independently. Reject uncertain dates instead
// of silently turning an OCR error into an entire semester of wrong meetings.
export function calendar(words:Word[]):Draft[]{
  const headings=words.filter(w=>/^kuliah$/i.test(w[2])&&words.some(s=>/^semester$/i.test(s[2])&&Math.abs(s[1]-w[1])<12&&Math.abs(s[0]-w[0])<300)).sort((a,b)=>a[0]-b[0]);
  if(headings.length!==2)return [];
  const width=headings[1][0]-headings[0][0];
  if(width<100 || Math.abs(headings[1][1]-headings[0][1])>width*.02)return [];
  const rows:Word[][]=[];
  for(const w of [...words].sort((a,b)=>a[1]-b[1])){
    if(!rows.length||w[1]-rows[rows.length-1][0][1]>width*.014)rows.push([]);
    rows[rows.length-1].push(w);
  }
  for(const row of rows)row.sort((a,b)=>a[0]-b[0]);
  const holidayHeader=rows.find(r=>/libur nasional/i.test(r.map(w=>w[2]).join(' ')));
  const left=holidayHeader?.find(w=>/^libur$/i.test(w[2]))?.[0];
  const dates=(r:Word[])=>r.map((w,i)=>weekday.test(w[2])?i:-1).filter(i=>i>=0);
  const drafts:Draft[]=[];
  for(const [i,anchor] of headings.entries()){
    const lines=rows.map(row=>row.filter(w=>w[0]>=anchor[0]-width*.43 && w[0]<anchor[0]+width*.54));
    const main=lines.find(r=>r.includes(anchor));
    if(!main||!main.some(w=>/^semester$/i.test(w[2])))continue;
    const term=main.map(w=>w[2]).join(' ');
    if(!(i===0?/gan/i:/gen/i).test(term))continue;
    const pair=(r:Word[],year?:number,sameMonth=false)=>{
      const [a,b]=dates(r);
      if(a==null||b==null)return ['',''];
      const s=r.map(w=>w[2]);
      const end=parseDate(s.slice(b,b+5),year);
      const start=parseDate(s.slice(a,b),year,sameMonth&&end?Number(end.slice(5,7)):undefined);
      return [start,end];
    };
    let [start,end]=pair(main);
    if(!end)continue;
    const year=Number(end.slice(0,4));
    const draft=emptyDraft((i?'Genap ':'Ganjil ')+(year-i)+'/'+(year-i+1));
    const weeks=Number(term.match(/\b1-(\d{1,2})\b/)?.[1]);
    if(!start && weeks>0 && weeks<=53){
      const d=new Date(Date.parse(end)-((weeks-1)*7+4)*86400000);
      const a=dates(main)[0];
      if(d.getUTCDay()===1&&d.getUTCDate()===Number(main[a+1]?.[2])&&/^sen$/i.test(main[a]?.[2])){
        start=d.toISOString().slice(0,10);
        draft.notes.push('Bulan awal kurang jelas. Tanggal mulai dihitung dari jumlah minggu dan hari terakhir. Periksa lagi.');
      }
    }
    if(!start||start>end)continue;
    draft.starts_on=start;draft.ends_on=end;
    const add=(title:string,starts_on:string,ends_on:string,holiday:boolean)=>{
      const margin=90*86400000;
      if(!starts_on||!ends_on||starts_on>ends_on||Date.parse(starts_on)<Date.parse(start)-margin||Date.parse(ends_on)>Date.parse(end)+margin)return;
      if(!draft.events!.some(e=>e.title===title&&e.starts_on===starts_on))draft.events!.push({title,starts_on,ends_on,holiday});
    };
    for(const r of lines){
      const label=r.map(w=>w[2]).join(' ');
      const title=academicTitle(label);
      if(!title)continue;
      const positions=dates(r);
      const match=(y:number)=>{
        if(positions.length===1){
          const d=parseDate(r.slice(positions[0],positions[0]+5).map(w=>w[2]),y);
          return [d,d];
        }
        return pair(r,y,true);
      };
      const range=[year,Number(start.slice(0,4)),year+1,year-1].map(match)
        .find(([a,b])=>a&&b&&a<=b&&Date.parse(a)>=Date.parse(start)-90*86400000&&Date.parse(b)<=Date.parse(end)+90*86400000);
      if(range)add(title,range[0],range[1],/^(Libur|Cuti)/.test(title));
      else draft.notes.push('Periksa tanggal '+title+' yang belum terbaca.');
    }
    if(holidayHeader && left){
      for(const row of rows.slice(rows.indexOf(holidayHeader)+1)){
        const line=row.filter(w=>w[0]>=left-width*.09&&w[0]<left+width*.7);
        const a=dates(line)[0];
        if(a==null)continue;
        const date=parseDate(line.slice(a,a+4).map(w=>w[2]));
        const label=line.slice(a+4).map(w=>w[2]).join(' ');
        if(date&&label&&date>=start&&date<=end)add(label,date,date,true);
      }
    }
    draft.notes.push('Periksa kegiatan dan tanggal hasil pemindaian. Tambahkan baris yang terlewat sebelum menyimpan.');
    drafts.push(draft);
  }
  return drafts;
}

// One activity per line. Never infer a missing year from the current date.
export function calendarText(text:string){
  const draft=emptyDraft();
  const monthPattern='(jan(?:uari)?|feb(?:ruari)?|mar(?:et)?|apr(?:il)?|mei|jun(?:i)?|jul(?:i)?|agu(?:stus)?|sep(?:tember)?|okt(?:ober)?|nov(?:ember)?|des(?:ember)?)';
  const period=new RegExp('\\b(?:(\\d{1,2})(?: +'+monthPattern+')?(?: +(20\\d{2}))? *(?:[-–—]|s[.]?d[.]?|sampai) *)?(\\d{1,2}) +'+monthPattern+' +(20\\d{2})\\b','i');
  const date=(d:string,m:string,y:string)=>{
    const value=Date.UTC(+y,months.indexOf(m.toLowerCase().slice(0,3)),+d);
    return new Date(value).getUTCDate()===+d?new Date(value).toISOString().slice(0,10):'';
  };
  for(const raw of text.split(/\r?\n/)){
    const line=raw.replace(/\s+/g,' ').trim();
    const title=academicTitle(line);
    if(!title)continue;
    const match=period.exec(line);
    if(!match||period.test(line.slice(match.index+match[0].length))){
      draft.notes.push('Periksa tanggal '+title+' secara manual.');
      continue;
    }
    const [,d1,m1,y1,d2,m2,y2]=match;
    const starts_on=date(d1||d2,m1||m2,y1||y2);
    const ends_on=date(d2,m2,y2);
    if(!starts_on||!ends_on||starts_on>ends_on){
      draft.notes.push('Rentang '+title+' belum valid.');
      continue;
    }
    if(!draft.events!.some(e=>e.title===title&&e.starts_on===starts_on)){
      draft.events!.push({title,starts_on,ends_on,holiday:/^(Libur|Cuti)/.test(title)});
    }
  }
  if(!draft.events!.length)throw 'Tidak ada kegiatan yang dikenali. Coba satu baris per kegiatan, misalnya Pekan remedial 12–16 Januari 2027.';
  draft.notes.push('Periksa semua baris dan pilih semester tujuan. Tanggal kuliah tidak dihitung dari kegiatan.');
  return draft;
}
