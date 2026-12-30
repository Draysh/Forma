// Browser adapter. All geometry, component state and rendering come from Rust.
const canvas = document.querySelector('canvas')
const bare=document.documentElement.classList.contains('bare')
const context = canvas.getContext('2d', {alpha:bare})
const controls = document.querySelector('#controls')
const results=document.createElement('div')
results.id='command-results'
results.setAttribute('role','listbox')
results.setAttribute('aria-label','Search results')
results.style.inset='0'
const announcement = document.createElement('span')
announcement.setAttribute('role','status')
Object.assign(announcement.style,{position:'absolute',width:'1px',height:'1px',overflow:'hidden',clipPath:'inset(50%)',top:0})
controls.after(announcement)
const status = document.querySelector('#status')
const reduce = matchMedia('(prefers-reduced-motion: reduce)')
const decoder = new TextDecoder()
const bytes = async () => (await fetch('./forma.wasm?v=__FORMA_BUILD__')).arrayBuffer()
let engine
try {
  const {instance} = await WebAssembly.instantiate(await bytes())
  engine = instance.exports
} catch (error) {
  status.textContent = 'Could not load Moonrise. Check WebAssembly support and reload.'
  throw error
}
const {measure, event: send} = engine
function editor(){return measure(9)===107||measure(9)===109}
const params = new URLSearchParams(location.search)
const classic = params.has('classic-library') || document.body.hasAttribute('data-classic-library')
function view(){
  const url = new URLSearchParams(location.search)
  if(url.has('moonrise')||document.body.hasAttribute('data-moonrise'))return 110
  if(url.has('cutroom')||document.body.hasAttribute('data-cutroom'))return 109
  if(url.has('system')||document.body.hasAttribute('data-system'))return 108
  if(url.has('reel')||document.body.hasAttribute('data-reel'))return 107
  if(url.has('postcards')||document.body.hasAttribute('data-postcards'))return 106
  if(url.has('nightfall')||document.body.hasAttribute('data-nightfall'))return 105
  if(url.has('theme')||document.body.hasAttribute('data-theme'))return 104
  if(url.has('accent')||document.body.hasAttribute('data-accent'))return 103
  if(url.has('quiet')||document.body.hasAttribute('data-quiet'))return 102
  if(url.has('focus')||document.body.hasAttribute('data-focus'))return 101
  if(url.has('volume')||document.body.hasAttribute('data-volume'))return 100
  if(url.has('spring')||document.body.hasAttribute('data-spring'))return 0
  if(url.has('library')||url.has('classic-library')||url.has('moonrise-library')){
    const section=url.get('library')||url.get('classic-library')||url.get('moonrise-library')
    return 5+Math.max(0,Math.min(94,parseInt(section,10)||0))
  }
  if (document.body.hasAttribute('data-components') || url.has('components')) return 4
  if (document.body.hasAttribute('data-controls') || url.has('controls')) return 3
  if (document.body.hasAttribute('data-materials') || url.has('materials')) return 2
  if(document.body.hasAttribute('data-keyboard')||url.has('keyboard'))return 1
  return 5+Number(document.body.dataset.library||0)
}
const tile = params.get('tile')
const start = view()
const coutureWorkspace = id => [100,101,102,105,106,107,109].includes(id) && !params.has('classic-workspace')
// A lake tile with the components route is a scene control, not the editor.
const moonLibrary = !classic && ((start>=5 && start<100) || start===1 || (start===4 && tile===null))
const showcase = new URLSearchParams(location.search).has('showcase') && window.parent!==window
const embedded = (tile!==null || showcase) && window.parent!==window
// A full studio inside the gallery shares the palette, but keeps its own
// navigation and keyboard shortcuts. Only tiles strip the studio chrome.
const themed = embedded || (window.parent!==window && new URLSearchParams(location.search).has('follow'))
const nightDock = bare && tile==='1' && view()===103
const libraryTile = embedded && tile!==null && view()>=5 && view()<100
let lastScene, lastHeight, lastSlider
function tell(data){if(themed)parent.postMessage({forma:true,...data},location.origin)}
const responses=['fluid','balanced','precise']
const designOptions=[
  ['density','compact','standard','spacious'],
  ['type','small','regular','large'],
  ['corners','crisp','natural','round'],
  ['optics','clear','balanced','frosted'],
  ['playful','off','on']
]
function loadAppearance(){
  const url = new URLSearchParams(location.search)
  // An explicit query overrides the standalone document's default finish.
  const frosted=document.body.hasAttribute('data-glass')&&!document.body.hasAttribute('data-liquid')
  const finish=url.get('glass')??(coutureWorkspace(view())?'solid':frosted?'':'liquid')
  if(finish==='solid')send(18,0,0,0)
  else send(19,+(finish==='liquid'),0,0)
  const ink=url.get('ink'), preset=url.get('preset')
  if(ink&&/^[0-9a-f]{6}$/i.test(ink))send(25,parseInt(ink,16),0,0)
  else send(27,/^[0-7]$/.test(preset)?Number(preset):0,0,0)
  const response=responses.indexOf(url.get('response'))
  send(26,response<0?1:response,0,0)
  send(28,+(!nightDock&&url.has('light')),0,0)
  designOptions.forEach(([key,...choices],i)=>{
    const choice=choices.indexOf(url.get(key))
    send(32,i,choice<0?1:choice,0)
  })
}
function appearance(){
  return [measure(17),measure(17)<0?measure(19):0,measure(13),measure(14),measure(18),measure(7),...designOptions.map((_,i)=>measure(21+i))]
}
function saveAppearance(){
  if(location.protocol==='file:'||pointer!==null)return
  const next=appearance()
  if(next.every((v,i)=>v===savedAppearance[i]))return
  const [ink,preset,glass,liquid,response,light,...design]=next
  if(themed && (ink!==savedAppearance[0]||preset!==savedAppearance[1]||(!embedded&&light!==savedAppearance[5]))){
    tell({ink,preset,light:!!light})
  }
  savedAppearance=next
  const url=new URL(location.href)
  const param=(name,value)=>value==null?url.searchParams.delete(name):url.searchParams.set(name,value)
  param('ink',ink<0?null:ink.toString(16).padStart(6,'0'))
  param('preset',preset||null)
  param('glass',glass?(liquid?'liquid':''):'solid')
  param('response',response===1?null:responses[response])
  param('light',light?'':null)
  designOptions.forEach(([key,...choices],i)=>param(key,design[i]===1?null:choices[design[i]]))
  history.replaceState(null,'',url)
}
function sceneKey(){return engine.snapshot().toString(16).padStart(14,'0')}
const defaultScene=sceneKey()
let savedScene=defaultScene
function loadScene(){
  if(view()!==105)return
  const scene=new URLSearchParams(location.search).get('layers')||defaultScene
  if(/^[a-f0-9]{14}$/i.test(scene)&&scene!==sceneKey())engine.restore_snapshot(BigInt('0x'+scene))
  savedScene=sceneKey()
}
function saveScene(){
  if(location.protocol==='file:'||measure(9)!==105)return
  const scene=sceneKey()
  if(scene===savedScene)return
  const url=new URL(location.href)
  if(scene===defaultScene)url.searchParams.delete('layers')
  else url.searchParams.set('layers',scene)
  history.replaceState(null,'',url)
  savedScene=scene
}
loadScene()
loadAppearance()
let savedAppearance=appearance()
const playerFirst = document.body.hasAttribute('data-player') || new URLSearchParams(location.search).has('player')
send(13,start,+playerFirst,+coutureWorkspace(start))
if(view()===109&&(document.body.hasAttribute('data-clips')||new URLSearchParams(location.search).has('clips')))send(7,831,0,0)
if(view()===109&&(document.body.hasAttribute('data-mixer')||new URLSearchParams(location.search).has('mixer')))send(7,817,0,0)
if(view()===109&&(document.body.hasAttribute('data-inspector')||new URLSearchParams(location.search).has('inspector')))send(7,822,0,0)
if(themed) {

  addEventListener('message', e=>{
    if(e.origin!==location.origin||e.source!==parent||!e.data?.forma)return
    if(typeof e.data.key==='string' && /^[asdf]$/.test(e.data.key)) {
      const id=engine.shortcut(e.data.key.codePointAt(0))
      if(id)dispatch(e.data.down?4:5,id)
    }
    if(responses.includes(e.data.response)){
      send(26,responses.indexOf(e.data.response),+(e.data.demo===true),0)
      request()
    }
    if(typeof e.data.tint==='string' && /^[a-f0-9]{6}$/i.test(e.data.tint)){
      const {preset}=e.data
      if(Number.isInteger(preset)&&preset>=0&&preset<8)send(27,preset,0,0)
      else send(25,parseInt(e.data.tint,16),0,0)
      send(28,+(!nightDock&&!!e.data.light),0,0)
      savedAppearance=appearance()
      request()
    }
  })
}
const initialCommands=new URLSearchParams(location.search).has('commands')||document.body.hasAttribute('data-commands')

let restoreFocus=initialCommands
window.addEventListener('popstate',()=>{
  loadScene()
  loadAppearance()
  savedAppearance=appearance()
  dispatch(13,view(),+playerFirst,+coutureWorkspace(view()))
})
const read = (at, length) => decoder.decode(new Uint8Array(engine.memory.buffer, at, length))
const profileKey='forma.moonrise.v1'
const systemLight=matchMedia('(prefers-color-scheme: light)')
function loadProfile(){
  if(embedded || (measure(9)!==110&&!moonLibrary))return
  send(38,+systemLight.matches,0,0)
  try{
    const raw=localStorage.getItem(profileKey)
    if(!raw||raw.length>8192)return
    const data=new TextEncoder().encode(raw)
    if(data.length>8192)return
    new Uint8Array(engine.memory.buffer,engine.import_ptr(),data.length).set(data)
    engine.moonrise_restore(data.length)
  }catch{ /* Local storage may be disabled. */ }
}
loadProfile()
if(moonLibrary){
  // Apply the shared profile before isolating a sample or opening a dialog.
  send(39,start>=5?start-5:0,1,0)
  if(embedded || ['ink','preset','glass','light','response',...designOptions.map(([key])=>key)].some(key=>params.has(key)))loadAppearance()
  savedAppearance=appearance()
  if(start<5)send(13,start,0,0)
}
if(embedded && tile!==null)send(33,Number(tile),+bare,0)
if(initialCommands)send(22,0,0,0)
// The initial route has already opened. Discard its pending scroll-to-top
// before the first pointer event, which may be on a control below the fold.
if(moonLibrary||measure(9)===110)measure(3)
systemLight.addEventListener('change',()=>{
  if(!embedded && (measure(9)===110||moonLibrary))dispatch(38,+systemLight.matches)
})
function saveProfile(){
  const ptr=engine.moonrise_save()
  if(!ptr)return
  const json=read(ptr,engine.meta_len())
  try{
    if(json)localStorage.setItem(profileKey,json)
    else localStorage.removeItem(profileKey)
  }catch{
    engine.file_result(0)
    console.warn('Moonrise settings will only apply for this session.')
  }
}
const workspaceKey='forma.cutroom.layout.v1'
function layoutSnapshot(){return read(engine.workspace_layout(),engine.meta_len())}
try{
  const raw=localStorage.getItem(workspaceKey)
  if(raw&&raw.length<=256){
    const data=new TextEncoder().encode(raw)
    if(data.length<=256){
      const offset=engine.edit_buffer()
      new Uint8Array(engine.memory.buffer,offset,data.length).set(data)
      engine.workspace_restore(data.length)
    }
  }
}catch{ /* Storage can be blocked in an embedded or offline document. */ }
let previousLayout=layoutSnapshot()
function saveWorkspace(){
  if(measure(9)!==109||pointer!==null)return
  const next=layoutSnapshot()
  if(next===previousLayout)return
  previousLayout=next
  try{localStorage.setItem(workspaceKey,next)}catch{ /* Keep the session usable. */ }
}
let lastTime = 0, pending = 0, timeout, previous = '', regions = []
let busy = false, output = -1
function request() {
  if(timeout){clearTimeout(timeout);timeout=0;busy=true}
  if (!pending) pending = requestAnimationFrame(draw)
}
// An invisible semantic mirror keeps tab order and screen-reader labels in
// the browser without implementing or drawing a second set of controls.
function readField(el) {
  if(document.activeElement!==el||el.composing)return
  const toChars=i=>Array.from(el.value.slice(0,i)).length
  const a=toChars(el.selectionStart), b=toChars(el.selectionEnd)
  const reverse=el.selectionDirection==='backward'
  const encoded=new TextEncoder().encode(el.value)
  if(encoded.length>256)return
  const at=engine.edit_buffer()
  new Uint8Array(engine.memory.buffer,at,encoded.length).set(encoded)
  engine.edit(+el.id.slice(8),encoded.length,reverse?b:a,reverse?a:b)
  request()
}
function semantics() {
  const data = read(engine.describe(), engine.meta_len())
  if (data === previous) return
  previous = data
  const commands=measure(16)
  const overlay=measure(12)
  const catalogDialog=overlay===4600||overlay===4700
  if(commands||overlay===403||measure(20)||catalogDialog){
    controls.setAttribute('role','dialog')
    controls.setAttribute('aria-label',commands?'Commands':catalogDialog?(overlay===4700?'Export settings':'Preset confirmation'):({540:'Palette',517:'Record shortcut',508:'More actions',690:'Clip actions',826:'Peak level'}[measure(20)]??'Reset layers?'))
    controls.setAttribute('aria-modal','true')
  }else if(controls.hasAttribute('aria-modal')){
    for(const attr of ['role','aria-label','aria-modal'])controls.removeAttribute(attr)
  }
  const search=commands||measure(20)===540
  let selected='',query,highlight
  regions = []
  const active = new Set()
  const options = new Set()
  function place(parent,items,el){
    const expected=parent.children[items.size]
    items.add(el)
    if(expected!==el)parent.insertBefore(el,expected||null)
  }
  for (const line of data.trim().split('\n')) {
    const [key, kind, name, x,y,w,h, value,min,max,...content] = line.split('|')
    const [role,state='Ready']=kind.split(':')
    const id = Number(key)
    const option=role==='choice'&&content[0]?.startsWith('option=')?content.shift().slice(7).split('/'):null
    const continuous=role==='slider'&&content[0]?.startsWith('step=')
    if(continuous)content.shift()
    const pageSteps=continuous&&content[0]?.startsWith('pageSteps=')?Number(content.shift().slice(10)):10
    const detail=role==='text'?'':content.join('|')
    if(detail&&role!=='slider'&&id===measure(10)&&!commands&&!measure(20))selected=detail
    regions.push({id,role,x:+x,y:+y,w:+w,h:+h})
    // Visible slots recycle. A result keeps its DOM identity while moving to
    // a different slot, and always dispatches to the slot it occupies now.
    const domId=option?'result-'+(commands?'main-':'palette-')+(option[2]??option[0]):'control-'+key
    let el = document.getElementById(domId)
    if(el&&el.dataset.kind!==role){el.remove();el=null}
    if (!el) {
      el = document.createElement(role==='slider'||role==='text'?'input':'button')
      el.id = domId
      el.dataset.kind=role
      if(role==='text'){
        el.type='text'
        el.autocomplete='off'
        el.spellcheck=false
        el.style.fontSize='17px'
        // The IME owns the DOM value and selection until it commits. Only
        // marked text travels to the preview during composition.
        el.addEventListener('compositionstart',()=>{el.composing=true})
        el.addEventListener('compositionupdate',e=>{
          const bytes=new TextEncoder().encode(e.data||'')
          if(bytes.length>256)return
          const at=engine.edit_buffer()
          new Uint8Array(engine.memory.buffer,at,bytes.length).set(bytes)
          engine.preedit(id,bytes.length)
          request()
        })
        el.addEventListener('compositionend',()=>{
          el.composing=false
          engine.preedit(id,0)
          el.dataset.snapshot=''
          previous=''
          readField(el)
          request()
        })
        el.oninput=el.onkeyup=()=>readField(el)
        // While dragging, the canvas owns the selection. A queued select
        // event from the previous frame must not overwrite newer positions.
        el.onselect=()=>{if(pointer===null)readField(el)}
      } else if (role==='wheel') {
        el.setAttribute('role','spinbutton')
        // Only the two digit columns take a vertical gesture. The rest of
        // the page, including the illustration, stays scrollable on touch.
        Object.assign(el.style,{pointerEvents:'auto',touchAction:'none',cursor:'ns-resize'})
        connectPointer(el)
        el.onwheel=e=>{
          if(showcase||e.ctrlKey||e.metaKey||!e.deltaY)return
          e.preventDefault()
          dispatch(20,id,e.deltaY/(e.deltaMode===0?80:e.deltaMode===1?3:1))
        }
        el.onkeydown=e=>{
          if(e.ctrlKey||e.metaKey||e.altKey)return
          if(/^[0-9]$/.test(e.key)){
            e.preventDefault()
            if(!e.repeat){engine.digit(+e.key,performance.now()/1000);request()}
            return
          }
          const amount={ArrowUp:1,ArrowRight:1,ArrowDown:-1,ArrowLeft:-1,Home:-100000,End:100000}[e.key]
          if(!amount)return
          e.preventDefault()
          dispatch(21,id,amount)
        }
      } else if (role==='slider') {
        el.type='range'
        // Reserve only the Moonrise tracks for dragging. Pointer capture
        // alone cannot stop a diagonal swipe from turning into a page pan.
        if(moonLibrary||measure(9)===110){
          Object.assign(el.style,{pointerEvents:'auto',touchAction:'none',cursor:'ew-resize'})
          connectPointer(el)
        }
        el.oninput=()=>{dispatch(37,id,el.valueAsNumber);drawNow()}
      } else {
        el.onclick=e=>{
          if(!el.isConnected||el.disabled)return
          if(editor())send(30,0,+e.shiftKey,+(e.ctrlKey||e.metaKey))
          dispatch(36,+el.dataset.hit)
        }
      }
      el.onfocus=()=>dispatch(6,+el.dataset.hit)
      el.onblur=()=>{
        cancelHeld(+el.dataset.hit)
        if(measure(10)===+el.dataset.hit)dispatch(6,0)
      }
    }
    el.dataset.hit=key
    // Keep the focus sequence aligned with dynamic screen changes.
    if(option){
      if(!active.has(results))place(controls,active,results)
      place(results,options,el)
      if(+value===1)highlight=el
    }else place(controls,active,el)
    if(search&&role==='text')query=el
    if (el.dataset.snapshot===line) continue
    el.dataset.snapshot=line
    el.setAttribute('aria-label',name)
    const detailAttribute=role==='slider'?'aria-valuetext':'aria-description'
    if(detail)el.setAttribute(detailAttribute,detail)
    else el.removeAttribute(detailAttribute)
    el.disabled=['Disabled','Loading','ReadOnly'].includes(state)
    if(el.disabled)cancelHeld(id)
    if(role==='text'){el.readOnly=state==='ReadOnly';el.inputMode=id===518?'numeric':'text'}
    el.setAttribute('aria-busy',String(state==='Loading'))
    el.setAttribute('aria-invalid',String(state==='Invalid'))
    if(role==='text'&&!el.composing){
      el.maxLength=+value
      const contents=content.join('|')
      if(el.value!==contents)el.value=contents
      if(document.activeElement===el){
        const chars=Array.from(contents)
        const anchor=chars.slice(0,+min).join('').length,caret=chars.slice(0,+max).join('').length
        const a=Math.min(anchor,caret),b=Math.max(anchor,caret)
        const direction=anchor>caret?'backward':'forward'
        if(el.selectionStart!==a||el.selectionEnd!==b||(a!==b&&el.selectionDirection!==direction)){
          el.setSelectionRange(a,b,direction)
        }
      }
    }
    if(role==='dropdown')el.setAttribute('aria-expanded',String(+value===1))
    if(role==='checkbox'){el.setAttribute('role','checkbox');el.setAttribute('aria-checked',String(+value===1))}
    if(role==='wheel'){
      el.setAttribute('aria-valuemin',min)
      el.setAttribute('aria-valuemax',max)
      el.setAttribute('aria-valuenow',value)
    }
    if(role==='slider'){
      el.step=continuous?'any':'1'
      el.min=min;el.max=max;el.value=value
      // Only the primary range drives the library's live code sample.
      if(libraryTile && regions.find(r=>r.role==='slider').id===id && lastSlider!==value){
        lastSlider=value
        tell({slider:Number(value),sliderId:id})
      }
      el.onkeydown=e=>{
        if(e.ctrlKey||e.altKey||e.metaKey||e.isComposing)return
        const by=({ArrowLeft:-1,ArrowRight:1,ArrowDown:-1,ArrowUp:1,Home:-100000,End:100000,PageDown:-pageSteps,PageUp:pageSteps})[e.key]
        if(!by)return
        e.preventDefault()
        e.stopPropagation()
        dispatch(21,id,by)
        // The next repeat reads the last rendered value in the shared engine.
        drawNow()
      }
    }
    if(role==='switch'){el.setAttribute('role','switch');el.setAttribute('aria-checked',String(+value===1))}
    if(option){
      el.tabIndex=-1
      el.style.position='absolute'
      el.setAttribute('role','option')
      el.setAttribute('aria-selected',String(+value===1))
      el.setAttribute('aria-posinset',option[0])
      el.setAttribute('aria-setsize',option[1])
    }else if(role==='choice')el.setAttribute('aria-pressed',String(+value===1))
    Object.assign(el.style,{left:x+'px',top:y+'px',width:w+'px',height:h+'px'})
  }
  // Keep the query in the tab order, even while the selected result scrolls.
  // Paging and close buttons remain keyboard reachable alongside it.
  if(query){
    if(!active.has(results))place(controls,active,results)
    query.setAttribute('role','combobox')
    query.setAttribute('aria-autocomplete','list')
    query.setAttribute('aria-controls',results.id)
    query.setAttribute('aria-expanded','true')
    if(highlight)query.setAttribute('aria-activedescendant',highlight.id)
    else query.removeAttribute('aria-activedescendant')
    if(!options.size)selected='No matches'
  }
  for(const el of [...results.children])if(!options.has(el))el.remove()
  for(const el of [...controls.children])if(!active.has(el)){
    if(el!==results)cancelHeld(+el.dataset.hit)
    el.remove()
  }
  if(announcement.textContent!==selected)announcement.textContent=selected
}
// Read the engine's mix only when playback starts, seeks or changes.
let contextAudio,sourceAudio,mixRevision=0
function syncAudio(){
  const rev=engine.reel_audio(0)
  if(rev===mixRevision)return
  mixRevision=rev
  sourceAudio?.stop()
  sourceAudio=null
  if(!rev)return
  try{
    contextAudio??=new AudioContext()
    if(contextAudio.state==='suspended')contextAudio.resume().catch(()=>dispatch(31))
    const rate=engine.reel_audio(5),length=engine.reel_audio(2)
    const buffer=contextAudio.createBuffer(1,length,rate)
    const ptr=engine.reel_audio(1)
    buffer.copyToChannel(new Float32Array(engine.memory.buffer,ptr,length),0)
    sourceAudio=contextAudio.createBufferSource()
    sourceAudio.buffer=buffer
    sourceAudio.loop=!!engine.reel_audio(4)
    sourceAudio.connect(contextAudio.destination)
    sourceAudio.start(0,engine.reel_audio(3)/rate)
  }catch{send(31,0,0,0)}
}
function draw(time) {
  pending=0
  const dt=busy ? Math.max(0,(time-lastTime)/1000) : 1/120
  lastTime=time
  if(measure(12)||measure(16)||measure(9)>=106){
    const vp=window.visualViewport
    send(16,0,vp?.pageTop??window.scrollY,vp?.height??window.innerHeight)
  }
  engine.clock(performance.now()/1000)
  busy=!!engine.frame(dt)
  syncAudio()
  files()
  saveAppearance()
  saveScene()
  saveWorkspace()
  if(measure(9)===100 && window.parent!==window && location.protocol!=='file:' && output!==measure(15)){
    output=measure(15)
    window.parent.postMessage({type:'forma-volume',level:output},location.origin)
  }
  const title=measure(16)?'Commands · Moonrise':measure(9)===110?'Appearance · Moonrise':measure(9)===109?'Cutroom · Moonrise':measure(9)===108?'Design system · Moonrise':measure(9)===107?'Reel · Moonrise':measure(9)===106?'Postcards · Moonrise':measure(9)===105?'Nightfall · Moonrise':measure(9)===104?'Theme studio · Moonrise':measure(9)===103?'Accent mixer · Moonrise':measure(9)===102?'Quiet hours · Moonrise':measure(9)===101?'Focus · Moonrise':measure(9)===100?'Volume · Moonrise':measure(9)>=5?'Component library · Moonrise':measure(9)===4?'Components · Moonrise':measure(9)===3?'Controls · Moonrise':measure(9)===2?'Materials · Moonrise':measure(9)?'Keyboard · Moonrise':'Moonrise · Rust interaction studio'
  if (document.title!==title) document.title=title
  const width=measure(0), height=measure(1)
  if(canvas.width!==width||canvas.height!==height){canvas.width=width;canvas.height=height}
  canvas.style.height=measure(2)+'px'
  const pixels=new Uint8ClampedArray(engine.memory.buffer,engine.bitmap(),width*height*4)
  // Tiny-skia uses premultiplied RGBA. Keep its retained image intact.
  const rgba=bare?pixels.slice():pixels
  if(bare)for(let i=3;i<rgba.length;i+=4){
    const a=rgba[i]
    if(!a||a===255)continue
    for(let j=i-3;j<i;j++)rgba[j]*=255/a
  }
  context.putImageData(new ImageData(rgba,width,height),0,0)
  if(showcase && lastHeight!==measure(2)){
    lastHeight=measure(2)
    tell({height:Math.ceil(lastHeight)})
  }
  if(bare && tile==='1'){
    const state=measure(9)===103 ? {moon:measure(26),lit:!!measure(27)} : {effects:measure(28)}
    const key=JSON.stringify(state)
    if(key!==lastScene){lastScene=key;tell(state)}
  }
  semantics()
  if(restoreFocus){
    restoreFocus=false
    document.getElementById('control-'+measure(10))?.focus({preventScroll:true})
  }
  if(!bare)document.body.style.backgroundColor=measure(7)?'#f7f5ef':'#060607'
  if(busy) request()
  else if(measure(5)>0) timeout=setTimeout(()=>{busy=true;request()},measure(5)*1000+15)
}
// Browser file handles stay here. Preset validation and PNG encoding live in Rust.
function files(){
  if(measure(9)===110)saveProfile()
  else if(measure(9)!==106&&!editor())return
  const kind=engine.file_request()
  if(kind===1){
    const picker=document.createElement('input')
    picker.type='file'
    picker.accept='.json,application/json'
    picker.onchange=async()=>{
      const file=picker.files[0]
      if(!file)return
      try{
        if(file.size>8192)engine.import_preset(8193)
        else{
          const bytes=new Uint8Array(await file.arrayBuffer())
          new Uint8Array(engine.memory.buffer,engine.import_ptr(),8192).set(bytes)
          engine.import_preset(bytes.length)
        }
      }catch{engine.file_result(0)}
      request()
    }
    picker.click()
  }else if(kind){
    try{
      const link=document.createElement('a')
      link.download=read(engine.file_data(0),engine.file_data(1))
      const data=new Uint8Array(engine.memory.buffer,engine.file_data(2),engine.file_data(3))
      link.href=URL.createObjectURL(new Blob([data],{type:kind===4?'audio/wav':kind===3?'image/png':'application/json'}))
      link.click()
      setTimeout(()=>URL.revokeObjectURL(link.href),30000)
      engine.file_result(1)
    }catch{engine.file_result(0)}
    request()
  }
}
canvas.addEventListener('contextmenu',e=>{
  const box=canvas.getBoundingClientRect()
  if(engine.postcard_context(e.clientX-box.left,e.clientY-box.top)){
    e.preventDefault()
    restoreFocus=true
    request()
  }
})
function drawNow(){
  if(pending)cancelAnimationFrame(pending)
  if(timeout){clearTimeout(timeout);timeout=0}
  busy=false
  draw(performance.now())
}
function dispatch(kind,id=0,x=0,y=0){
  const before=measure(9)
  const modal=measure(12),commands=measure(16),post=measure(20)
  engine.clock(performance.now()/1000)
  const oldFocus=measure(10)
  send(kind,id,x,y)
  if(before!==110&&measure(9)===110)loadProfile()
  if((kind===5||kind===36||kind===9||kind===15)&&measure(10)&&measure(10)!==oldFocus)restoreFocus=true
  syncAudio()
  files()
  const changed=commands!==measure(16)||post!==measure(20)
  if(changed)restoreFocus=true
  if(commands&&!measure(16)&&kind!==13&&location.protocol!=='file:'){
    const url=new URL(location.href)
    url.searchParams.delete('commands')
    history.replaceState(null,'',url)
  }

  if(embedded && before!==measure(9)){
    tell({open:measure(9)})
    return
  }
  if (before!==measure(9) && kind!==13 && location.protocol!=='file:'){
    const url=new URL(location.href)
    url.searchParams.delete('moonrise')
    url.searchParams.delete('layers')
    savedScene=defaultScene
    url.searchParams.delete('system')
    url.searchParams.delete('cutroom')
    url.searchParams.delete('clips')
    url.searchParams.delete('mixer')
    url.searchParams.delete('inspector')
    url.searchParams.delete('reel')
    url.searchParams.delete('postcards')
    url.searchParams.delete('nightfall')
    url.searchParams.delete('theme')
    url.searchParams.delete('accent')
    url.searchParams.delete('quiet')
    url.searchParams.delete('focus')
    url.searchParams.delete('volume')
    url.searchParams.delete('components')
    url.searchParams.delete('keyboard')
    url.searchParams.delete('materials')
    url.searchParams.delete('controls')
    url.searchParams.delete('library')
    if(measure(9)===110)url.searchParams.set('moonrise','')
    else if(measure(9)===109)url.searchParams.set('cutroom','')
    else if(measure(9)===108)url.searchParams.set('system','')
    else if(measure(9)===107)url.searchParams.set('reel','')
    else if(measure(9)===106)url.searchParams.set('postcards','')
    else if(measure(9)===105)url.searchParams.set('nightfall','')
    else if(measure(9)===104)url.searchParams.set('theme','')
    else if(measure(9)===103)url.searchParams.set('accent','')
    else if(measure(9)===102)url.searchParams.set('quiet','')
    else if(measure(9)===101)url.searchParams.set('focus','')
    else if(measure(9)===100)url.searchParams.set('volume','')
    else if(measure(9)>=5)url.searchParams.set('library',measure(9)-5)
    else if(measure(9))url.searchParams.set(['','keyboard','materials','controls','components'][measure(9)],'')
    history.pushState(null,'',url)
  }
  const top=measure(3)
  if(changed){
    // Present the new controls and focus the real input in this event so
    // fast typing works even before the next animation frame.
    drawNow()
  }
  if(top>=0) scrollTo({top,behavior:measure(4)||before!==measure(9)?'instant':'smooth'})
  const length=measure(6)
  if(length){
    const text=read(engine.clipboard(),length)
    send(12,0,0,0)
    const result=ok=>{send(10,+ok,0,0);request()}
    navigator.clipboard?.writeText(text).then(()=>result(true)).catch(()=>{prompt('Copy code',text);result(false)})
    if(!navigator.clipboard){prompt('Copy code',text);result(false)}
  }
  request()
  if(modal!==measure(12))semanticsAfterFrame()
}
function resize(){engine.resize(canvas.parentNode.clientWidth,devicePixelRatio,+reduce.matches,showcase?0:window.innerHeight);request()}
let pointer=null, hovered=0
function point(e,phase){
  if(!e.isPrimary || (pointer!==null && e.pointerId!==pointer))return
  const box=canvas.getBoundingClientRect()
  const x=e.clientX-box.left,y=e.clientY-box.top
  const zone=regions.findLast(r=>x>=r.x&&x<r.x+r.w&&y>=r.y&&y<r.y+r.h)
  canvas.style.cursor=zone?.role==='slider'?'ew-resize':zone?.role==='text'?'text':zone?'pointer':'default'
  if(phase===0&&pointer===null&&hovered===zone?.id&&!measure(29)&&!(zone&&measure(13)&&measure(14)&&!measure(4)))return
  hovered=zone?.id
  if(phase===1){
    // The browser's default mousedown would blur the input we focus below.
    // Keep an already focused field connected while repositioning its caret.
    if(zone?.role==='text'||zone?.role==='slider')e.preventDefault()
    else if(!measure(16))document.activeElement?.blur()
    else e.preventDefault()
  }
  if(editor()&&phase===1)send(30,0,+e.shiftKey,+(e.ctrlKey||e.metaKey))
  dispatch(phase,0,x,y)
  if(phase===1&&zone?.role==='slider'){
    const el=document.getElementById('control-'+zone.id)
    if(el&&!el.disabled){
      el.focus({preventScroll:true})
      // Another click on an already focused range does not emit focus.
      if(measure(10)!==zone.id)dispatch(6,zone.id)
    }
  }
  if(phase===1&&zone?.role==='text'&&measure(10)===zone.id){
    const el=document.getElementById('control-'+zone.id)
    el.focus({preventScroll:true})
    el.dataset.snapshot=''
    previous=''
    semantics()
  }
}
function connectPointer(target){
  target.onpointerdown=e=>{
    if(e.button!==0||!e.isPrimary)return
    if(target!==canvas)e.preventDefault()
    pointer=e.pointerId
    target.setPointerCapture(pointer)
    point(e,1)
  }
  target.onpointermove=e=>point(e,0)
  target.onpointerleave=e=>{if(pointer===null)point(e,0)}
  target.onpointerup=e=>{
    if(e.pointerId!==pointer)return
    point(e,2)
    if(target!==canvas&&measure(10)===+target.id.slice(8))target.focus({preventScroll:true})
    pointer=null
    // Ranges get their accessible value from the rendered hit list. Rebuild
    // it now so a fast arrow press starts at the actual release position.
    if(document.activeElement?.type==='range')drawNow()
    else if(document.activeElement?.type==='text')semantics()
  }
  target.onlostpointercapture=target.onpointercancel=e=>{
    if(e.pointerId===pointer){pointer=null;dispatch(3)}
  }
}
connectPointer(canvas)
canvas.addEventListener('wheel',e=>{
  if(showcase||e.ctrlKey||e.metaKey||!e.deltaY)return
  if(!measure(16)){
    if(measure(9)!==105&&!editor())return
    const box=canvas.getBoundingClientRect()
    const delta=e.deltaY*(e.deltaMode===0?1:e.deltaMode===1?16:innerHeight)
    engine.clock(performance.now()/1000)
    const rest=engine.scroll_layers(e.clientX-box.left,e.clientY-box.top,delta)
    if(Math.abs(rest-delta)>0.001){
      e.preventDefault()
      if(rest)window.scrollBy(0,rest)
      request()
    }
    return
  }
  e.preventDefault()
  dispatch(24,0,e.deltaY/(e.deltaMode===0?80:e.deltaMode===1?3:1))
},{passive:false})
function semanticsAfterFrame(){
  const target=measure(10)
  requestAnimationFrame(()=>document.getElementById('control-'+target)?.focus({preventScroll:true}))
}
const held=new Map()
function cancelHeld(id){
  for(const [code,pressed] of held){
    if(pressed!==id)continue
    held.delete(code)
    send(35,id,0,0)
    request()
  }
}
function cycleFocus(reverse){
  const items=Array.from(controls.children).filter(el=>el.tabIndex>=0&&!el.disabled)
  if(!items.length)return
  const idx=items.indexOf(document.activeElement)
  // After opening a dialog or removing the focused item, Shift+Tab
  // enters at the last available control, just as Tab enters at the first.
  const next=reverse?(idx<=0?items.length-1:idx-1):(idx+1)%items.length
  items[next].focus({preventScroll:true})
}
window.addEventListener('keydown',e=>{
  if(e.defaultPrevented||e.isComposing||e.target.composing)return
  // Let the range handle navigation before the editor's seek shortcuts.
  if(e.target.type==='range'&&/^(Arrow(Left|Right|Up|Down)|Home|End|PageUp|PageDown)$/.test(e.key))return
  // Focused actions take precedence over global playback shortcuts.
  if((e.key===' '||e.key==='Enter')&&e.target.tagName==='BUTTON'&&controls.contains(e.target)){
    if(e.ctrlKey||e.altKey||e.metaKey)return
    e.preventDefault()
    if(!e.repeat&&!held.has(e.code)&&!e.target.disabled){
      const id=+e.target.dataset.hit
      held.set(e.code,id)
      dispatch(4,id)
    }
    return
  }
  if([690,826].includes(measure(20))&&!measure(16)){
    if(e.key==='Escape'){e.preventDefault();dispatch(9);return}
    if(['Tab','ArrowDown','ArrowUp'].includes(e.key)){
      e.preventDefault()
      cycleFocus(e.shiftKey||e.key==='ArrowUp')
      return
    }
    if(!['Enter',' '].includes(e.key))return
  }
  if(editor()&&!measure(16)&&!e.altKey&&e.target.type!=='text'){
    const code={ArrowLeft:8592,ArrowRight:8594,ArrowUp:8593,ArrowDown:8595,PageUp:8670,PageDown:8671,Home:8676,End:8677}[e.key]??(e.key.length===1?e.key.codePointAt(0):0)
    if(code&&(!e.repeat||code>255)&&engine.reel_key(code,+(e.metaKey||e.ctrlKey),+e.shiftKey)){
      e.preventDefault()
      syncAudio()
      files()
      restoreFocus=!!measure(10)
      request()
      return
    }
    if(e.key===' '&&e.repeat){e.preventDefault();return}
    // Let the shared command menu handle / and Ctrl or Command + K.
    if(e.key.length===1&&!['g','l',' ','/','k'].includes(e.key.toLowerCase()))return
  }
  if((measure(12)>=1000||editor()&&measure(20))&&!measure(16)&&e.key==='Tab'){
    e.preventDefault()
    cycleFocus(e.shiftKey)
    return
  }
  if(measure(9)===106&&!measure(16)){
    const modal=measure(20)
    if(modal&&e.target.type==='text'&&e.key==='Enter'){e.preventDefault();if(!e.repeat)dispatch(15,+e.target.id.slice(8));return}
    if(modal&&e.key==='Escape'){e.preventDefault();dispatch(9);return}
    if(modal&&e.key==='Tab'){
      e.preventDefault()
      cycleFocus(e.shiftKey)
      return
    }
    const code={ArrowUp:8593,ArrowDown:8595}[e.key]??(e.key.length===1?e.key.codePointAt(0):0)
    if(code&&!e.altKey&&(!e.repeat||code>255)&&engine.postcard_key(code,+(e.metaKey||e.ctrlKey),+e.shiftKey,+(e.location===3))){
      e.preventDefault()
      restoreFocus=modal!==measure(20)||code>255
      if(e.target.type==="text"&&code>255)semantics()
      files()
      request()
      return
    }
    if(modal&&e.target.type!=='text'&&!['Enter',' '].includes(e.key))return
    if(e.target.type!=='text'&&e.key.length===1&&!['g','l',' '].includes(e.key.toLowerCase()))return
  }
  if(measure(9)===105 && !measure(16) && !measure(12) && (e.ctrlKey||e.metaKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase()==='s'){
    e.preventDefault()
    if(!e.repeat)dispatch(29)
    return
  }
  if(((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k') ||
      (e.key==='/'&&!e.ctrlKey&&!e.metaKey&&e.target.type!=='text'&&!measure(16))){
    e.preventDefault()
    if(embedded)tell({search:true})
    else if(!e.repeat)dispatch(22)
    return
  }
  if(measure(16)){
    if(e.key==='Escape'){e.preventDefault();dispatch(9);return}
    const input=controls.querySelector('input[type=text]')
    if(e.key==='Tab'){
      e.preventDefault()
      cycleFocus(e.shiftKey)
      return
    }
    const amount={ArrowUp:-1,ArrowDown:1,PageUp:-5,PageDown:5}[e.key]
    if(amount){
      e.preventDefault()
      input?.focus({preventScroll:true})
      dispatch(Math.abs(amount)===1?23:24,0,amount)
      return
    }
    if(e.key==='Enter'&&e.target===input){
      e.preventDefault()
      if(!e.repeat)dispatch(15,+input.id.slice(8))
      return
    }
    if(e.target.type==='text'||!['Enter',' '].includes(e.key))return
  }
  if(measure(12)===403 && !['Tab','Escape','Enter',' '].includes(e.key))return
  if(measure(12)&&e.key==='Tab'){
    e.preventDefault()
    const ids=[measure(12)+1,measure(12)+2]
    const current=Number(e.target.id?.slice(8))
    document.getElementById('control-'+(ids[0]===current?ids[1]:ids[0]))?.focus()
    return
  }
  if(e.ctrlKey||e.altKey||e.metaKey)return
  if(e.target.type==='text'){
    if(e.isComposing||e.target.composing)return
    if(measure(9)>=5&&(e.key==='ArrowUp'||e.key==='ArrowDown')){
      // A quick keyup can arrive before the first frame and re-send the old number.
      dispatch(17,+e.target.id.slice(8),e.key==='ArrowUp'?1:-1)
      semantics()
    }
    if(e.key==='Enter'&&measure(9)>=5)dispatch(15,+e.target.id.slice(8))
    if(e.key==='Escape'||e.key==='Enter'){e.preventDefault();e.target.blur()}
    return
  }
  if(!embedded&&['g','l'].includes(e.key.toLowerCase())&&!e.repeat){
    if(e.key.toLowerCase()==='l')dispatch(19,1-measure(13)*measure(14))
    else dispatch(18,1-measure(13))
    return
  }
  if(e.key==='Escape'||(e.key==='Tab'&&measure(11))){
    const menu=measure(11)
    dispatch(9)
    if(menu)document.getElementById('control-'+menu)?.focus({preventScroll:true})
    return
  }
  if((e.key==='ArrowDown'||e.key==='ArrowUp')&&(e.target.hasAttribute?.('aria-expanded')||measure(11))){
    e.preventDefault()
    dispatch(14,0,e.key==='ArrowDown'?1:-1)
    semanticsAfterFrame()
    return
  }
  if(!measure(16)&&measure(9)===4&&e.key.length===1&&e.key!==' ')return
  const id=e.key.length===1?engine.shortcut(e.key.codePointAt(0)):0
  if(id){e.preventDefault();if(!e.repeat){held.set(e.code,id);dispatch(4,id)}}
})
window.addEventListener('keyup',e=>{
  if(held.has(e.code)){
    e.preventDefault()
    const menu=measure(11)
    const id=held.get(e.code)
    held.delete(e.code)
    dispatch(5,id)
    if(menu&&!measure(11))semanticsAfterFrame()
  }
})
window.addEventListener('blur',()=>{
  for(const id of held.values())cancelHeld(id)
  pointer=null
  dispatch(measure(16)?3:34)
})
document.addEventListener('visibilitychange',()=>{
  if(!document.hidden)return
  for(const id of held.values())cancelHeld(id)
  if(!measure(16))dispatch(11)
})
window.addEventListener('scroll',()=>{if(measure(12)||measure(16)||measure(9)>=106)request()},{passive:true})
for(const event of ['resize','scroll']){
  window.visualViewport?.addEventListener(event,()=>{if(measure(16)||measure(12)||measure(20))request()},{passive:true})
}
window.addEventListener('resize',resize)
reduce.addEventListener('change',resize)
new ResizeObserver(resize).observe(canvas.parentNode)
status.textContent=''
resize()
