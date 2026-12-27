import {templateText} from './template';

export type Field={label:string;text:string};
export type Report={filename:string;source:string;fields:Field[]};
export const blank=(title:string,body=''):Report=>({filename:'',source:'',fields:[
  {label:'Judul',text:title},{label:'Isi laporan',text:body}
]});

const word='http://schemas.openxmlformats.org/wordprocessingml/2006/main';
const main='word/document.xml';
function markers(text:string){
  const marker=/\{\{\s*([^{}\r\n]{1,100}?)\s*\}\}/g;
  const matches:RegExpExecArray[]=[];
  let match;
  while((match=marker.exec(text)))if(match[1].trim())matches.push(match);
  return matches;
}
const xmlHead='<?xml version="1.0" encoding="UTF-8" standalone="yes"?>';
const invalid='Pilih DOCX biasa tanpa makro, objek tertanam atau tautan data eksternal.';
const clean=(s:string)=>s.replace(/[\x00-\x08\x0b\x0c\x0e-\x1f]/g,'');
const escape=(s:string)=>clean(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');

function base64(bytes:Uint8Array){
  let raw='';
  for(let i=0;i<bytes.length;i+=16384)raw+=String.fromCharCode(...bytes.subarray(i,i+16384));
  return btoa(raw);
}

function xml(bytes:Uint8Array){
  const text=new TextDecoder().decode(bytes);
  if(/<!DOCTYPE/i.test(text))throw invalid;
  const doc=new DOMParser().parseFromString(text,'application/xml');
  if(doc.querySelector('parsererror'))throw invalid;
  return doc;
}

async function unpack(bytes:Uint8Array){
  const {unzipSync}=await import('fflate');
  const seen=new Set<string>();
  let size=0;
  const entries=unzipSync(bytes,{filter:e=>{
    const name=e.name;
    size+=Math.max(e.originalSize,e.size);
    if(size>24*1024*1024||seen.size>=1000||(name===main&&e.originalSize>2*1024*1024))
      throw 'Template terlalu besar setelah dibuka.';
    if(seen.has(name)||/(^\/|\\|\.\.\/|:|vbaProject|embeddings\/|activeX\/|_xmlsignatures\/)/i.test(name))throw invalid;
    if(/\.bin$/i.test(name)&&!/^word\/printerSettings\/printerSettings\d+\.bin$/i.test(name))throw invalid;
    seen.add(name);
    return !name.endsWith('/');
  }});
  if(!entries[main]||!entries['[Content_Types].xml']||!entries['_rels/.rels'])throw invalid;
  const types=Array.from(xml(entries['[Content_Types].xml']).getElementsByTagNameNS('*','Override'));
  if(!types.some(t=>t.getAttribute('PartName')==='/word/document.xml' &&
    t.getAttribute('ContentType')==='application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml'))throw invalid;
  for(const [name,data] of Object.entries(entries)){
    if(name.endsWith('.rels')){
      const rels=xml(data).getElementsByTagNameNS('*','Relationship');
      for(const rel of Array.from(rels)){
        if(rel.getAttribute('TargetMode')==='External' &&
          !(rel.getAttribute('Type')?.endsWith('/hyperlink') && /^https?:\/\//i.test(rel.getAttribute('Target')??'')))throw invalid;
      }
    }
  }
  const doc=xml(entries[main]);
  const ns=doc.documentElement.namespaceURI;
  if(!ns||doc.documentElement.localName!=='document'||doc.getElementsByTagNameNS(ns,'altChunk').length)throw invalid;
  const parts=Array.from(doc.getElementsByTagNameNS(ns,'p')).map(p=>{
    const nested=Array.from(p.getElementsByTagNameNS(ns,'p'));
    const nodes=Array.from(p.getElementsByTagNameNS(ns,'t')).filter(t=>!nested.some(child=>child.contains(t)));
    const text=nodes.map(n=>n.textContent).join('');
    return {nodes,text};
  }).filter(p=>p.text.trim());
  const labels=new Set<string>();
  for(const part of parts)for(const match of markers(part.text))labels.add(match[1].trim());
  if((labels.size||parts.length)>500)throw 'Gunakan template dengan maksimal 500 bagian.';
  if(!parts.length)throw 'Template tidak memiliki paragraf teks.';
  return {entries,doc,parts,labels};
}

export async function fromTemplate(file:File,title:string):Promise<Report>{
  if(/\.pdf$/i.test(file.name)){
    const draft=blank(title,(await templateText(file)).replace(/^Halaman \d+\n?/gm,'').trim());
    draft.filename=file.name;
    return draft;
  }
  if(!/\.docx$/i.test(file.name))throw 'Pilih file DOCX atau PDF teks.';
  if(file.size>4*1024*1024)throw 'Ukuran DOCX maksimal 4 MiB.';
  const bytes=new Uint8Array(await file.arrayBuffer());
  const {parts,labels}=await unpack(bytes);
  const fields=labels.size?Array.from(labels,label=>({label,text:/^judul$/i.test(label)?title:''})):
    parts.map((p,i)=>({label:'Paragraf '+(i+1),text:p.text}));
  return {fields,filename:file.name,source:base64(bytes)};
}

// Word can split one marker across runs. Keep the unaffected runs and their formatting.
function edit(nodes:Element[],start:number,end:number,value:string){
  let offset=0;
  for(const node of nodes){
    const raw=node.textContent??'';
    const next=offset+raw.length;
    if(offset<end&&next>start){
      node.setAttributeNS('http://www.w3.org/XML/1998/namespace','xml:space','preserve');
      node.textContent=raw.slice(0,Math.max(0,start-offset))+(offset<=start?clean(value):'')+raw.slice(end-offset);
    }
    offset=next;
  }
}

function lineBreaks(node:Element){
  const lines=(node.textContent??'').split(/\r?\n/);
  if(lines.length===1)return;
  const frag=node.ownerDocument.createDocumentFragment();
  for(const line of lines.slice(1)){
    frag.append(node.ownerDocument.createElementNS(node.namespaceURI,'w:br'));
    const run=node.cloneNode(false);
    run.textContent=line;
    frag.append(run);
  }
  node.textContent=lines[0];
  node.after(frag);
}

function basic(fields:Field[]){
  const encode=(s:string)=>new TextEncoder().encode(xmlHead+s);
  const paragraphs=fields.map(f=>f.text).join('\n').split(/\r?\n/).map((line,i)=>{
    const heading=i===0||/^#{1,3} /.test(line);
    const style=i===0?'<w:jc w:val="center"/>':'';
    const size=i===0?32:heading?28:24;
    return '<w:p><w:pPr><w:spacing w:after="120" w:line="360" w:lineRule="auto"/>'+style+
      '</w:pPr><w:r><w:rPr><w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman"/>'+
      (heading?'<w:b/>':'')+'<w:sz w:val="'+size+'"/></w:rPr><w:t xml:space="preserve">'+
      escape(line.replace(/^#{1,3} /,''))+'</w:t></w:r></w:p>';
  }).join('');
  return {
    '[Content_Types].xml':encode('<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>'),
    '_rels/.rels':encode('<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>'),
    [main]:encode('<w:document xmlns:w="'+word+'"><w:body>'+paragraphs+'<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1701" w:right="1701" w:bottom="1701" w:left="2268" w:header="720" w:footer="720" w:gutter="0"/></w:sectPr></w:body></w:document>')
  };
}

export async function exportDocx(report:Report){
  const {zipSync}=await import('fflate');
  if(!report.source)return base64(zipSync(basic(report.fields)));
  const {entries,parts,labels,doc}=await unpack(Uint8Array.from(atob(report.source),s=>s.charCodeAt(0)));
  const fields=new Map(report.fields.map(f=>[f.label,f.text]));
  if((labels.size||parts.length)!==fields.size)throw invalid;
  for(const [i,p] of parts.entries()){
    if(labels.size){
      for(const m of markers(p.text).reverse()){
        const value=fields.get(m[1].trim());
        if(value===undefined)throw invalid;
        edit(p.nodes,m.index,m.index+m[0].length,value);
      }
    }else{
      const value=report.fields[i].text;
      if(value!==p.text)edit(p.nodes,0,p.text.length,value);
    }
    for(const node of p.nodes)lineBreaks(node);
  }
  entries[main]=new TextEncoder().encode(xmlHead+new XMLSerializer().serializeToString(doc.documentElement));
  return base64(zipSync(entries));
}
