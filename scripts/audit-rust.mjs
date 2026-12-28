// Kirim hanya nama dan versi paket publik crates.io.
import { readFileSync } from 'node:fs';
const lock=readFileSync(new URL('../src-tauri/Cargo.lock',import.meta.url),'utf8');
const queries=[];
for(const entry of lock.split(/^\[\[package\]\]\s*$/m)){
  if(!/^source = /m.test(entry))continue;
  if(!/^source = "registry\+https:\/\/github\.com\/rust-lang\/crates\.io-index"$/m.test(entry))throw Error('Sumber paket belum didukung oleh audit.');
  const name=entry.match(/^name = "([\w-]+)"$/m)?.[1];
  const version=entry.match(/^version = "([\w.+-]+)"$/m)?.[1];
  if(!name||!version)throw Error('Entri Cargo.lock tidak terbaca.');
  queries.push({package:{ecosystem:'crates.io',name},version});
}
if(!queries.length)throw Error('Tidak ada paket untuk diperiksa.');
for(let i=0;i<queries.length;i+=500){
  const batch=queries.slice(i,i+500);
  const response=await fetch('https://api.osv.dev/v1/querybatch',{
    method:'POST',headers:{'content-type':'application/json'},
    body:JSON.stringify({queries:batch}),signal:AbortSignal.timeout(45000)
  });
  if(!response.ok)throw Error('Audit OSV gagal, HTTP '+response.status);
  const {results}=await response.json();
  if(!Array.isArray(results)||results.length!==batch.length)throw Error('Hasil OSV tidak lengkap.');
  results.forEach((result,index)=>{
    if(result.vulns?.length||result.next_page_token){
      const item=batch[index];
      console.error(item.package.name,item.version,result.vulns?.map(v=>v.id));
      process.exitCode=1;
    }
  });
}
console.log('Paket Rust yang diperiksa OSV:',queries.length);
