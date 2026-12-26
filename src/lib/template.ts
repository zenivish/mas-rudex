import {readSource} from './capture';

export async function templateText(file:File){
  if(file.size>12*1024*1024)throw 'Ukuran template maksimal 12 MiB.';
  if(/\.pdf$/i.test(file.name)){
    const {text,images}=await readSource(file);
    if(images.length)throw 'Ada halaman tanpa teks. Tempel bagian yang diperlukan dari hasil pindai.';
    return text;
  }
  if(!/\.docx$/i.test(file.name))throw 'Pilih template PDF atau DOCX.';
  const {unzipSync}=await import('fflate');
  const path='word/document.xml';
  let found=false;
  const entries=unzipSync(new Uint8Array(await file.arrayBuffer()),{filter:entry=>{
    if(entry.name!==path)return false;
    if(found || entry.originalSize>2*1024*1024)throw 'Isi DOCX terlalu besar atau tidak valid.';
    found=true;
    return true;
  }});
  if(!entries[path])throw 'Dokumen Word tidak terbaca.';
  const xml=new TextDecoder().decode(entries[path]);
  if(/<!DOCTYPE/i.test(xml))throw 'Format DOCX tidak didukung.';
  const doc=new DOMParser().parseFromString(xml,'application/xml');
  if(doc.querySelector('parsererror'))throw 'Isi dokumen Word rusak.';
  const lines=Array.from(doc.getElementsByTagNameNS('*','p'),p=>
    Array.from(p.getElementsByTagNameNS('*','t'),el=>el.textContent).join('').trim());
  const text=lines.filter(Boolean).join('\n');
  if(!text)throw 'Tidak ada teks pada isi dokumen.';
  return text;
}
