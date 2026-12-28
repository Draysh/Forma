// Mirror studio/examples/workspace_profile.rs against the release WebAssembly module.
// Only input and render calls are timed. Inspect visible controls outside the interval.
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { performance } from 'node:perf_hooks'
const module = await WebAssembly.compile(readFileSync(process.env.FORMA_WASM ?? 'site/forma.wasm'))
const decoder = new TextDecoder()
const first = 21000, count = 4096
const soak = process.argv.includes('--soak')
for (const name of soak ? ['player'] : ['playback', 'active', 'player']) {
  const player = name === 'player'
  const { exports: e } = await WebAssembly.instantiate(module)
  function files() {
    const ptr = e.describe()
    const tree = decoder.decode(new Uint8Array(e.memory.buffer, ptr, e.meta_len()))
    return tree.split('\n').filter(line => /^2[1-5]\d{3}\|choice/.test(line))
      .map(line => line.split('|')).filter(row => +row[0] < first + count)
  }
  const click = id => e.event(7, id, 0, 0)
  e.event(19, 1, 0, 0)
  e.event(13, 109, +player, 0)
  e.resize(1280, 1, 0, player ? 840 : 800)
  e.frame(1)
  click(810)
  e.frame(1)
  click(802)
  click(603)
  click(600)
  e.frame(1/60)
  assert.equal(e.measure(14), 1)
  const [, , , x, y, w, h] = files().find(row => +row[0] === first + 1).map(Number)
  if (player) assert.ok(x > 960, 'Expected Files to the right of the video')
  for (let pass = 1; pass <= (soak ? 5 : 1); ++pass) {
    const seen = new Set(), times = []
    let maxRows = 0
    const delta = pass%2 ? 180 : -180
    for (let i=0; i<960; ++i) {
      const start = performance.now()
      if (player && i>0 && i<825) {
        e.scroll_layers(x+w/2, y+h/2, delta)
      } else if (name==='active') {
        e.scroll_layers(x+w/2, y+h/2, 4)
        if (i%60===0) click(682+i/60%3)
        if (i%45===0) click(685)
        if (i%30===0) click(686)
      }
      e.frame(1/60)
      const ms = performance.now()-start
      if (i>=60) times.push(ms)
      assert.ok(e.reel_audio(0))
      const rows = files()
      assert.ok(rows.length && rows.length<=12)
      maxRows = Math.max(maxRows, rows.length)
      for (const row of rows) seen.add(+row[0])
    }
    if (name==='active') assert.ok(seen.size>100)
    if (player) assert.equal(seen.size,count)
    times.sort((a,b)=>a-b)
    const percentile = p => times[times.length*p/100-1].toFixed(2)
    console.log(name,{pass,frames:times.length,p50:percentile(50),p95:percentile(95),p99:percentile(99),overBudget:times.filter(ms=>ms>1000/60).length,maxRows,visited:seen.size,linearMemoryMiB:e.memory.buffer.byteLength/(1024*1024)})
  }
  click(600)
  let idle = 1
  while (idle<=120 && e.frame(1/60)) ++idle
  assert.ok(idle<=120, 'Still animating two seconds after pause')
  assert.equal(e.frame(1/60), 0)
  console.log(name,'idle after',idle,'frame(s)')
}
