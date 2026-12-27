// Run from the repository root. No model, daemon or network needed.
const fs = require('node:fs')
const {execFileSync} = require('node:child_process')
const file = 'src-tauri/src/graphify-out/graph.json'
const name = process.argv[2]
if (!name) throw Error('Berikan nama fungsi Rust atau --update')
if (name === '--update') {
  const cli = process.platform === 'win32' ? 'work/graphenv/Scripts/graphify.exe' : 'work/graphenv/bin/graphify'
  execFileSync(cli, ['update', 'src-tauri/src', '--no-cluster'], {
    env: {...process.env, GRAPHIFY_NO_AUTO_REFRESH:'1', PYTHONUTF8:'1'},
    timeout:60000
  })
}
const {nodes,links} = JSON.parse(fs.readFileSync(file,'utf8'))
if (name === '--update') {
  console.log(nodes.length,'simpul,',links.length,'hubungan')
  process.exit()
}
const byId = new Map(nodes.map(n => [n.id,n]))
const matches = nodes.filter(n => n.id === name || n.label === name+'()')
if (!matches.length) console.log('Tidak ditemukan. Gunakan rg atau perbarui indeks.')
for (const n of matches.slice(0,3)) {
  console.log(n.id,n.source_file,n.source_location)
  const calls = links.filter(e => e.relation==='calls' && (e.source===n.id || e.target===n.id))
  for (const e of calls.slice(0,6)) {
    const out = e.source===n.id
    const other = byId.get(out ? e.target : e.source)
    console.log(out?'→':'←',other?.id,other?.source_location,e.confidence)
  }
  if (calls.length>6) console.log('Sisa hubungan',calls.length-6)
}
