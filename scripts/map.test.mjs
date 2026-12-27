import test from 'node:test'
import assert from 'node:assert/strict'
import {mkdirSync,mkdtempSync,writeFileSync,utimesSync,rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {spawnSync} from 'node:child_process'

test('Peta Rust membatasi panggilan, menerima beberapa nama dan mendeteksi indeks lama', t=>{
  const cwd=mkdtempSync(join(tmpdir(),'rudex-map-'))
  t.after(()=>rmSync(cwd,{recursive:true,force:true}))
  const root='src-tauri/src/'
  const file=join(cwd,root,'graphify-out/graph.json')
  mkdirSync(join(cwd,root,'graphify-out'),{recursive:true})
  const nodes=['a','b','c','d','e'].map((id,i)=>({
    id,label:i?'.run()':'start()',source_file:root+id+'.rs',source_location:'L1'
  }))
  for(const n of nodes)writeFileSync(join(cwd,n.source_file),'')
  const links=nodes.slice(1).map(n=>({source:'a',target:n.id,relation:'calls',confidence:'INFERRED'}))
  writeFileSync(file,JSON.stringify({nodes,links}))
  const run=(...args)=>spawnSync(process.execPath,[resolve('scripts/map.cjs'),...args],{cwd,encoding:'utf8'})
  const compact=run('start')
  assert.equal(compact.stderr,'')
  assert.match(compact.stdout,/→\?b@b.rs:1 .* \+1/)
  assert.match(run('--out','--all','a').stdout,/\?e@e.rs:1/)
  assert.match(run('--in','b').stdout,/←\?a@a.rs:1/)
  assert.equal(run('--loc','start','b').stdout.trim(),'a a.rs:1\nb b.rs:1')
  utimesSync(file,1,1)
  const stale=run('run')
  assert.match(stale.stderr,/--update/)
  assert.doesNotMatch(stale.stdout,/←/)
  assert.match(stale.stdout,/e e.rs:1/)
})

test('Alur Svelte dan TypeScript ke Tauri mengabaikan komentar dan nama dinamis', t=>{
  const cwd=mkdtempSync(join(tmpdir(),'rudex-flow-'))
  t.after(()=>rmSync(cwd,{recursive:true,force:true}))
  function graph(root,files,links=[]) {
    mkdirSync(join(cwd,root,'graphify-out'),{recursive:true})
    const nodes=files.map(([file,id,label,code])=>{
      const source_file=root+file
      writeFileSync(join(cwd,source_file),code)
      return {id,label,source_file,source_location:'L1'}
    })
    writeFileSync(join(cwd,root,'graphify-out/graph.json'),JSON.stringify({nodes,links}))
  }
  graph('src-tauri/src/',[['lib.rs','lib_load','load()','fn load() {}']])
  graph('src/',[
    ['App.svelte','app_load','load()',"<script lang='ts'>\nfunction load(){ fetchAll() }\n// invoke('load')\ninvoke(cmd)\n</script>"],
    ['api.ts','lib_load','fetchAll()', "export const fetchAll=()=>\n invoke<Array<string>>('load')"]
  ],[{source:'app_load',target:'lib_load',source_file:'src/App.svelte',source_location:'L2',relation:'calls',confidence:'EXTRACTED'}])
  const run=(...args)=>spawnSync(process.execPath,[resolve('scripts/map.cjs'),...args],{cwd,encoding:'utf8'})
  const flow=run('--flow','load')
  assert.equal(flow.status,0,flow.stderr)
  assert.equal(flow.stdout.trim(),'load App.svelte:2 → api.ts:2 → lib.rs:1')
  assert.equal(run('--loc','load').stdout.trim(),'lib_load lib.rs:1\nui:app_load App.svelte:1')
  assert.match(run('--in','fetchAll').stdout,/←ui:app_load@App.svelte:1/)
  assert.match(run('--update').stdout,/src\/ tetap/)
})
