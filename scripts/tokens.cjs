// Read only the active thread's local usage counters. Never print messages.
const fs = require('node:fs')
const path = require('node:path')
const {createInterface} = require('node:readline')
const home = process.env.CODEX_HOME || path.join(require('node:os').homedir(),'.codex')
const id = process.env.CODEX_THREAD_ID
if (!id || !/^[a-f0-9-]{36}$/i.test(id)) throw Error('Jalankan melalui Codex di chat proyek.')
const dir = path.join(home,'sessions')
const files = fs.readdirSync(dir,{recursive:true}).filter(f =>
  f.endsWith('-'+id+'.jsonl') || (f.includes('-'+id+'_') && f.endsWith('.jsonl')))
async function measure(){
  let input=0, cached=0, output=0, count=0
  for (const file of files) {
    let usage
    const lines = createInterface({input:fs.createReadStream(path.join(dir,file)),crlfDelay:Infinity})
    for await (const line of lines) {
      if (!line.includes('"token_count"')) continue
      let event
      try {event=JSON.parse(line)} catch {continue}
      const p=event.payload
      if (p?.type==='token_count' && p.info?.total_token_usage) usage=p.info.total_token_usage
    }
    if (!usage) continue
    count++
    input+=usage.input_tokens
    cached+=usage.cached_input_tokens
    output+=usage.output_tokens
  }
  if (!count) throw Error('Belum ada data token untuk chat ini.')
  console.log({files:count,uncached:input-cached,cached,output})
}
measure()
