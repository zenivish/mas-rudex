// Run from the repository root. Only --update needs a local Graphify CLI.
const fs = require('node:fs')
const {execFileSync} = require('node:child_process')
const args = process.argv.slice(2)
const names = new Set(args.filter(a => !a.startsWith('--')))
const flags = args.filter(a => a.startsWith('--'))
const update = flags.includes('--update')
const all = flags.includes('--all')
const modes = flags.filter(a => !['--update','--all'].includes(a))
const [mode] = modes
function fail(message) {
  console.error(message)
  process.exit(1)
}
if ((!names.size && !update) || modes.length>1 || (mode && !['--loc','--in','--out','--flow'].includes(mode))) {
  fail('node scripts/map.cjs [--update] [--loc|--in|--out|--flow] [--all] nama ...')
}

const nodes = [], calls = []
function index(root,ext,prefix) {
  const file = root+'graphify-out/graph.json'
  const files = fs.readdirSync(root,{recursive:true}).map(f=>root+f.replaceAll('\\','/'))
    .filter(f=>ext.test(f) && !f.startsWith(root+'graphify-out/'))
  const read = () => JSON.parse(fs.readFileSync(file,'utf8'))
  let graph = fs.existsSync(file) && read()
  const sources = new Set(graph ? graph.nodes.map(n=>n.source_file).filter(f=>ext.test(f)) : [])
  const indexed = graph && fs.statSync(file).mtimeMs
  const stale = !graph || sources.size!==files.length || files.some(f=>!sources.has(f) || fs.statSync(f).mtimeMs>indexed)
  if (stale && update) {
    const cli = process.platform==='win32' ? 'work/graphenv/Scripts/graphify.exe' : 'work/graphenv/bin/graphify'
    try {
      execFileSync(cli,['update',root.slice(0,-1),'--no-cluster'],{
        env:{...process.env,GRAPHIFY_NO_AUTO_REFRESH:'1',PYTHONUTF8:'1'},timeout:60000,stdio:'pipe'
      })
      graph = read()
    } catch (error) {
      fail('Graphify gagal di '+root+' ('+(error.code||error.status)+'). Periksa work/graphenv atau pakai rg.')
    }
  } else if (stale) {
    console.warn(root+' indeks belum ada atau usang. Jalankan node scripts/map.cjs --update.')
  }
  if (!graph) return
  if (!names.size) console.log(root,stale?'diperbarui':'tetap',graph.nodes.length,'simpul')
  for (const n of graph.nodes) {
    if (n.source_file && ext.test(n.source_file)) nodes.push({...n,id:prefix+n.id,source_file:n.source_file.replace(root,'')})
  }
  for (const e of graph.links) {
    if (e.relation==='calls') calls.push({...e,source:prefix+e.source,target:prefix+e.target})
  }
}
if (fs.existsSync('src-tauri/src')) index('src-tauri/src/',/\.rs$/,'')
if (fs.existsSync('src')) index('src/',/\.(ts|svelte)$/,'ui:')
if (!nodes.length) fail('Indeks kosong. Jalankan node scripts/map.cjs --update atau pakai rg.')
const byId = new Map(nodes.map(n=>[n.id,n]))
function location(n,from) {
  const path = n.source_file===from ? '' : n.source_file
  return (path && from?'@':'')+path+':'+n.source_location.slice(1)
}
function compact(items) {
  const unique = [...new Set(items)]
  return all || unique.length<=3 ? unique.join(' ') : unique.slice(0,3).join(' ')+' +'+(unique.length-3)
}
function neighbors(n,key,other,arrow) {
  const found = []
  for (const edge of calls) {
    if (edge[key]!==n.id) continue
    const target = byId.get(edge[other])
    const loc = target ? location(target,n.source_file) : ''
    found.push((edge.confidence==='EXTRACTED'?'':'?')+edge[other]+loc)
  }
  if (found.length) console.log(arrow+compact(found))
}

// Graphify cannot link an IPC string to a Tauri command. Read literal calls only.
function invocations() {
  const ts = require('typescript')
  const sites = new Map()
  const files = new Set(nodes.filter(n=>n.id.startsWith('ui:')).map(n=>n.source_file))
  for (const file of files) {
    if (!fs.existsSync('src/'+file)) continue
    let code = fs.readFileSync('src/'+file,'utf8')
    if (!code.includes('invoke')) continue
    if (file.endsWith('.svelte')) code = code.split('</script>')[0].replace(/<script\b[^>]*>/,'')
    const source = ts.createSourceFile(file,code,ts.ScriptTarget.Latest,false,ts.ScriptKind.TS)
    function visit(node,owner) {
      if (ts.isFunctionDeclaration(node) || ts.isVariableDeclaration(node) && ts.isArrowFunction(node.initializer??node)) {
        owner = node.name?.getText(source)
      }
      if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text==='invoke') {
        const arg = node.arguments[0]
        if (arg && ts.isStringLiteralLike(arg)) {
          const line = source.getLineAndCharacterOfPosition(node.getStart(source)).line+1
          if (!sites.has(arg.text)) sites.set(arg.text,[])
          let site = file+':'+line
          if (file.endsWith('.ts') && owner) {
            const wrapper = nodes.find(n=>n.source_file===file && n.label===owner+'()')
            const callers = calls.filter(e=>e.target===wrapper?.id && e.source_file?.endsWith('.svelte'))
              .map(e=>(e.confidence==='EXTRACTED'?'':'?')+e.source_file.slice(4)+':'+e.source_location.slice(1))
            if (callers.length) site = compact(callers)+' → '+site
          }
          sites.get(arg.text).push(site)
        }
      }
      ts.forEachChild(node,child=>visit(child,owner))
    }
    visit(source)
  }
  return sites
}
const sites = mode==='--flow' && invocations()
for (const name of names) {
  if (sites) {
    const cmd = nodes.find(n=>n.source_file==='lib.rs' && n.label===name+'()')
    if (!cmd) { console.log(name+': cek nama perintah di lib.rs'); continue }
    console.log(name,compact(sites.get(name)??['?']),'→',location(cmd))
    neighbors(cmd,'source','target','→')
    continue
  }
  const matches = byId.has(name) ? [byId.get(name)] : nodes.filter(n=>n.label===name+'()' || n.label==='.'+name+'()')
  if (!matches.length) console.log(name+': tidak ditemukan, cek rg')
  for (const n of matches) {
    console.log(n.id,location(n))
    if (mode==='--loc' || matches.length>1) continue
    if (mode!=='--out') neighbors(n,'target','source','←')
    if (mode!=='--in') neighbors(n,'source','target','→')
  }
}
