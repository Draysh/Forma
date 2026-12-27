import {landscape} from './lake.js?v=__FORMA_BUILD__'

const $ = s=>document.querySelector(s)
const $$ = s=>Array.from(document.querySelectorAll(s))
const escape = s=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const icons={
  search:'<circle cx="10.5" cy="10.5" r="7.5"/><path d="m16 16 5 5"/>',
  arrow:'<path d="M4 12h16m-7-7 7 7-7 7"/>',
  back:'<path d="M20 12H4m7-7-7 7 7 7"/>',
  open:'<path d="M6 18 18 6M6 6h12v12"/>',
  code:'<path d="m6 7-5 5 5 5m12-10 5 5-5 5m-4-14-4 18"/>',
  down:'<path d="m6 9 6 6 6-6"/>',
  up:'<path d="M12 20V4m-7 7 7-7 7 7"/>',
  sun:'<circle cx="12" cy="12" r="4.3"/><path d="M12 1v2m0 18v2M1 12h2m18 0h2M4.2 4.2l1.5 1.5m12.6 12.6 1.5 1.5m0-15.6-1.5 1.5M5.7 18.3l-1.5 1.5"/>',
  moon:'<path d="M20.9 14.2A9.4 9.4 0 0 1 9.8 3.1a9 9 0 1 0 11.1 11.1Z"/>',
  copy:'<rect x="8" y="8" width="12" height="13" rx="2.5"/><path d="M15 5V4a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2"/>',
  menu:'<path d="M3 8h18M3 16h18"/>',
  download:'<path d="M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4"/>',
  book:'<path d="M3 5q5-2 9 1 4-3 9-1v14q-5-2-9 1-4-3-9-1ZM12 6v14"/>',
  mark:'<path stroke="none" fill="currentColor" d="M0 0h24v8H8v4h8v4H8v8H0z"/><path stroke="none" fill="var(--accent)" d="M20 12h4v4h-4z"/>'
}
const icon = name=>`<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[name]}</svg>`
$$('[data-icon]').forEach(n=>n.innerHTML=icon(n.dataset.icon))
const examples=[
  ['reel','Reel','Trim a filmstrip, mix eight audio tracks and export a WAV.'],
  ['postcards','Postcards','Edit a pixel landscape with a resizable sidebar, tags and undo.'],
  ['system','Design system','Tune the density, typography, corners and refraction.'],
  ['focus','Focus timer','Start a countdown over a lake, a skyline or rolling dunes.'],
  ['nightfall','Nightfall','Light up the city with seven layers of scene controls.'],
  ['quiet','Quiet hours','Set a schedule with time wheels and a 12-hour dial.'],
  ['accent','Accent mixer','Tap the bottle, choose a swatch or mix a custom hex color.'],
  ['theme','Theme studio','See motion and materials together and copy the Rust settings.'],
  ['components','Preset editor','Type, edit tags and try the kitten’s checkboxes.'],
  ['keyboard','Keyboard','Press A, S, D or F and adjust how the keys return.'],
  ['materials','Material study','Compare the same controls in three finishes.'],
  ['controls','Control study','Try the different spring responses side by side.'],
]
const extra=[
  ['Filmstrip & trim handles','reel','timeline seek playhead trim video transport playback controls'],
  ['Audio waveform','reel','audio offset mixer mute solo gain zoom media_action'],
  ['Clip grid','reel','clipgrid thumbnail selection virtualized clip tile'],
  ['Split pane','postcards','splitpane sidebar navigation rail resizable'],
  ['Action menu','postcards','action_menu hotkey shortcut tooltip icon_button'],
  ['Tag editor','postcards','integerfield tag_chip chip history undo toast presets'],
  ['Layer list','nightfall','scrollarea scroll layers overlay draft'],
  ['Dropdown','components','dropdown menu select waveform'],
  ['Kitten','components','pet cat companion checkbox'],
  ['Precise volume & mute','volume','toggle gain sound'],
  ['Command menu','commands','command_menu command palette search'],
  ['Spring editor','motion','motion graph spring damping stiffness'],
]
const palette=['ada7ff','80d7ff','86e6bb','d5ec76','ffaf80','ff9fc4','f4f4f4']
const names=['Iris','Ice','Mint','Lime','Peach','Rose','Neutral']
let tint='ada7ff',light=false
try{
  const c=localStorage.getItem('forma-accent')
  if(/^[a-f0-9]{6}$/.test(c))tint=c
  light=localStorage.getItem('forma-scheme')==='light'
}catch{}
const post=(frame,data)=>frame.contentWindow?.postMessage({forma:true,...data},location.origin)
function applyTheme(){
  document.documentElement.dataset.theme=light?'light':'dark'
  document.documentElement.style.setProperty('--accent','#'+tint)
  $('#light').innerHTML=icon(light?'moon':'sun')
  $('#light').setAttribute('aria-pressed',light)
  $('#custom').value='#'+tint
  $$('#swatches button').forEach((el,i)=>el.setAttribute('aria-pressed',palette[i]===tint))
  $$('iframe[data-tile]').forEach(f=>post(f,{tint,light}))
  try{localStorage.setItem('forma-accent',tint);localStorage.setItem('forma-scheme',light?'light':'dark')}catch{}
}
$('#light').onclick=()=>{light=!light;applyTheme()}
$('#swatches').innerHTML=palette.map((v,i)=>`<button style="--swatch:#${v}" title="${names[i]}" aria-label="${names[i]}"></button>`).join('')
$$('#swatches button').forEach((b,i)=>b.onclick=()=>{tint=palette[i];applyTheme()})
$('#custom').oninput=e=>{tint=e.target.value.slice(1);applyTheme()}
function pop(target){
  const show=target&&!$(target).matches('[aria-expanded=true]')
  $('#accent').setAttribute('aria-expanded',!!show&&target==='#accent')
  $('#colors').hidden=$('#accent').getAttribute('aria-expanded')==='false'
  $('#menu').setAttribute('aria-expanded',!!show&&target==='#menu')
  $('nav').classList.toggle('visible',$('#menu').matches('[aria-expanded=true]'))
}
$('#accent').onclick=()=>pop('#accent')
$('#menu').onclick=()=>pop('#menu')
document.addEventListener('click',e=>{if(!e.target.closest('#accent,#menu,#colors')||e.target.closest('a'))pop()})
$('#top').onclick=()=>scrollTo(0,0)
applyTheme()

// The wordmark is drawn on a common square grid. The last square is the
// same detached accent as the F in the navigation.
function wordmark(){
  const letters=[
    ['000011111','000111111','001111111','001110000','001110000','111111110','111111110','111111110','001110000','001110000','001110000','001110000','001110000','001110000','001110000'],
    ['0011111100','0111111110','1111111111','1110000111','1110000111','1110000111','1110000111','1111111111','0111111110','0011111100'],
    ['11101111','11111111','11111111','11110000','11100000','11100000','11100000','11100000','11100000','11100000'],
    ['111011100111110','111111111111111','111111111111111','111000111000111','111000111000111','111000111000111','111000111000111','111000111000111','111000111000111','111000111000111'],
    ['0111111100','0111111110','0111111111','0000000111','0011111111','0111111111','1110000111','1111111111','1111111111','0111110111']
  ]
  let left=0,d=''
  for(const rows of letters){
    rows.forEach((s,j)=>[...s].forEach((v,i)=>{if(+v)d+='M'+(left+i)+' '+(15-rows.length+j)+'h.79v.79h-.79Z'}))
    left+=rows[0].length+1
  }
  return `<svg viewBox="0 0 ${left+2.8} 14.8" fill="currentColor" aria-hidden="true"><path d="${d}"/><path fill="var(--accent)" d="M${left} 12h2.8v2.8h-2.8z"/></svg>`
}
const main=$('main'), search=$('#find'), input=$('#find input')
const slug=s=>s.toLowerCase().replace(/[^a-z0-9]+/g,'-').replace(/-$/,'')
let groups=[], items=[], cleanup, toastTimer
function toast(text){
  clearTimeout(toastTimer)
  $('#toast').textContent=text
  toastTimer=setTimeout(()=>$('#toast').textContent='',1900)
}
const url=(view)=>`studio.html?v=__FORMA_BUILD__&${view}&glass=liquid&ink=${tint}${light?'&light':''}`
function frame(query,title,height=200){
  return `<iframe data-tile src="${url(query)}" title="${escape(title)}" height="${height}" loading="lazy"></iframe>`
}
function cover([id,title,copy]){
  return `<a class="example" href="#/examples/${id}"><div class="cover"><img loading="lazy" src="covers/${id}.png?v=__FORMA_BUILD__" alt="" width="840" height="540"></div><h3>${title} ${icon('open')}</h3><p>${copy}</p></a>`
}
const btn=(to,title,name,style='')=>`<a class="btn ${style}" href="${to}">${title} ${icon(name)}</a>`
function home(){
  const count=items.length
  const keys=items.find(i=>i.slug==='keycaps')
  const samples=[['Keycaps','keyboard','library='+keys.section+'&tile='+keys.i],['Accent mixer','accent','accent&tile=0'],['Checkboxes','components','components&tile=0']]
  main.innerHTML=`
    <section class="hero"><canvas aria-hidden="true"></canvas>
      <div class="wrap"><div class="intro">
        <h1 aria-label="Forma">${wordmark()}</h1>
        <p>UI components for web and desktop.<br><span>Built in Rust.</span></p>
        <div class="buttons">${btn('#/components','Browse components','arrow')}${btn('#/guide','Get started','book','soft')}</div>
      </div></div>
    </section>
    <div class="wrap home">
      <section><div class="heading"><h2>Playground</h2><a href="#/components">All ${count} components ${icon('arrow')}</a></div>
        <div class="grid featured">${samples.map(([name,id,query])=>`<article><a class="caption" href="#/examples/${id}">${name} ${icon('open')}</a>${frame(query,name,202)}</article>`).join('')}</div>
      </section>
      <section><div class="heading"><h2>Examples</h2><a href="#/examples">All examples ${icon('arrow')}</a></div>
        <div class="grid">${examples.slice(0,3).map(cover).join('')}</div>
      </section>
      <section class="end"><h2>Build with Forma<span>.</span></h2><div class="buttons">${btn('#/guide','Get started','arrow')}${btn('forma-sdk.zip?v=__FORMA_BUILD__','Download SDK','download','soft')}</div></section>
    </div>`
  cleanup=landscape($('.hero canvas'))
}
function glyph(rows){
  let d=''
  rows?.forEach((bits,y)=>{for(let x=0;x<9;x++)if(bits&(256>>x))d+='M'+x+' '+y+'h1v1h-1Z'})
  return `<svg width="18" height="18" viewBox="0 0 9 9" fill="currentColor" aria-hidden="true"><path d="${d}"/></svg>`
}
function code(text){
  const html=escape(text).replace(/(&quot;.*?&quot;)|\b(use|fn|mut|let|pub|true|false)\b|\b([A-Z]\w*|\d+)\b/g,
    (match,str,keyword)=>`<span class="${str?'str':keyword?'kw':'type'}">${match}</span>`)
  return `<div class="snippet"><button class="copy" aria-label="Copy code">${icon('copy')} Copy</button><pre><code>${html}</code></pre></div>`
}
function sample(item){
  const {title,section,i,note,code:rust,path}=item
  const height=section===4?274:section===6?238:204
  return `<article class="sample" id="sample-${i}">
    <div class="caption"><a href="${path}">${escape(title)}</a><button aria-expanded="false" aria-label="Show code for ${escape(title)}">${icon('code')} Code</button></div>
    ${frame('library='+section+'&tile='+i,title,height)}
    <div class="source" hidden><p>${escape(note)}</p>${code(rust)}</div>
  </article>`
}
function catalog(section,detail){
  const current=groups.find(g=>g.slug===section)||groups[0]
  const item=current.items.find(it=>it.slug===detail)
  const next=groups[(current.id+1)%groups.length]
  const categories=groups.map(g=>`<a href="#/components/${g.slug}" ${g===current?'aria-current="page"':''}>${glyph(g.icon)}${g.title}<small>${g.items.length}</small></a>`).join('')
  main.innerHTML=`<div class="wrap catalog">
    <aside><button id="filter">${icon('search')} Find a component</button>${categories}</aside>
    <div class="collection"><div class="crumb"><a href="#/components">Components</a> / ${item?`<a href="#/components/${current.slug}">${current.title}</a> /`:'  '+items.length+' examples'}</div>
    <h1>${escape(item?.title||current.title)}<span>.</span></h1>
    <label class="picker">${glyph(current.icon)} Category <select>${groups.map(g=>`<option value="${g.slug}" ${g===current?'selected':''}>${g.title}</option>`).join('')}</select>${icon("down")}</label>
    <div class="samples ${item?'single':''}">${item?sample(item):current.items.map(sample).join('')}</div>
    <div class="next">${item?`<a href="#/components/${current.slug}">${icon('back')} All ${current.title.toLowerCase()}</a>`:''}<a href="#/components/${next.slug}">Next · ${next.title} ${icon('arrow')}</a></div>
    <details class="extended"><summary>Desktop and media controls</summary><p>Try these controls in a complete example.</p><div>${extra.map(([title,path])=>`<a href="#/examples/${path}">${title} ${icon('arrow')}</a>`).join('')}</div></details>
    </div></div>`
  $('#filter').onclick=openSearch
  $('.picker select').onchange=e=>location.hash='/components/'+e.target.value
  $$('.sample .caption button').forEach(b=>b.onclick=()=>{
    const source=b.closest('.sample').querySelector('.source')
    source.hidden=!source.hidden
    b.setAttribute('aria-expanded',!source.hidden)
    b.innerHTML=icon('code')+(source.hidden?' Code':' Hide')
  })
  if(item) $('.caption button').click()
  return item?.title||current.title
}
const studies=[...examples,['motion','Spring editor'],['commands','Command menu'],['volume','Volume & mute']]
function gallery(name){
  const app=studies.find(([id])=>id===name)
  if(app){
    const link=url(name==='commands'?'library=12&commands':name)
    main.innerHTML=`<div class="app"><div class="appbar"><a href="#/examples">${icon('back')} Examples</a><span>${app[1]}</span><a href="${link}" target="_blank" rel="noopener">Open full screen ${icon('open')}</a></div>
      <iframe title="${app[1]}" src="${link}"></iframe></div>`
    return app[1]
  }
  main.innerHTML=`<div class="wrap gallery"><h1>Examples<span>.</span></h1><p>Explore complete interfaces built from Forma controls.</p><div class="grid">${examples.map(cover).join('')}</div>
    <div class="buttons">${btn('#/examples/volume','Volume embed','open','soft')}${btn('#/examples/commands','Command menu','open','soft')}${btn('#/examples/motion','Spring studio','open','soft')}</div></div>`
  return 'Examples'
}
// Display the SDK guide from the same document shipped with the source.
// Inline text is escaped before applying the small set of markup used there.
let chapters=[]
function chapterBody(text){
  const inline=s=>escape(s).replace(/\[([^\]]+)\]\(([^)]+)\)/g,'<span title="$2">$1</span>')
    .replace(/`([^`]+)`/g,'<code>$1</code>').replace(/\*\*(.+?)\*\*/g,'<b>$1</b>')
  return text.split(/```[^\n]*\n([\s\S]*?)```/g).map((part,i)=>{
    if(i%2)return code(part.trimEnd())
    return part.trim().split(/\n\n+/).map(block=>{
      if(!block)return ''
      const lines=block.split('\n')
      if(block.startsWith('| '))return '<table>'+lines.filter((_,i)=>i!==1).map((row,i)=>{
        const tag=i?'td':'th'
        return '<tr>'+row.slice(1,-1).split('|').map(cell=>'<'+tag+'>'+inline(cell.trim())+'</'+tag+'>').join('')+'</tr>'
      }).join('')+'</table>'
      if(/^(-|1\.) /.test(block)){
        const tag=block.startsWith('-')?'ul':'ol'
        return '<'+tag+'>'+lines.map(s=>'<li>'+inline(s.replace(/^(-|\d+\.) /,''))+'</li>').join('')+'</'+tag+'>'
      }
      return '<p>'+inline(block)+'</p>'
    }).join('')
  }).join('')
}
function api(kind){
  const page=chapters.find(c=>c.id===kind)||chapters[0]
  const links=chapters.map(c=>`<a href="#/guide/${c.id}" ${c===page?'aria-current="page"':''}>${c.name}</a>`).join('')
  main.innerHTML=`<div class="wrap catalog docs">
    <aside><a href="#/guide">${icon('back')} Get started</a>${links}</aside>
    <div class="guide"><a class="crumb" href="#/guide">Guide</a>
    <h1>${page.name}<span>.</span></h1>
    <label class="picker">Chapter<select>${chapters.map(c=>`<option value="${c.id}" ${c===page?'selected':''}>${c.name}</option>`).join('')}</select>${icon('down')}</label>
    ${chapterBody(page.text)}
    <div class="buttons">${btn('forma-sdk.zip?v=__FORMA_BUILD__','Download SDK','download','soft')}${btn('#/components','Components','arrow','soft')}</div></div></div>`
  $('.picker select').onchange=e=>location.hash='/guide/'+e.target.value
  return page.name
}
function guide(){
  main.innerHTML=`<div class="wrap guide"><h1>Get started<span>.</span></h1>
  <p>Forma is a Rust library for drawing interactive controls on a shared surface. The same code runs in a native window, a Qt Quick item or a browser canvas.</p>
  <div class="buttons">${btn('forma-sdk.zip?v=__FORMA_BUILD__','Download SDK','download')}${btn('#/guide/shared-engine-apis','API guide','arrow','soft')}</div>
  <h2>Run the studio</h2><p>Extract the SDK into a fresh folder and open a terminal there. Install Rust and Cargo. On Linux, install the ALSA development package for the audio example.</p>
  ${code('cd engine\ncargo run --locked --release -p forma-studio -- --library --liquid')}
  <h2>Add Forma to a project</h2><p>Keep the extracted engine and its assets together. In your app’s Cargo.toml, set the path relative to the manifest.</p>
  ${code('[dependencies]\nforma-engine = { path = "../engine" }')}
  <h2>Draw a control</h2><p>Keep Controls, Fonts and the application model alive across frames. Assign each control a stable ID. A volume slider returns an Action::Set when its value changes.</p>
  ${frame('library=3&tile=0','Try the Precise slider',180)}
  ${code(items.find(i=>i.section===3&&i.i===0).code)}
  <p>Call ui.begin with elapsed seconds, draw into a Canvas, then call ui.finish. Send pointer coordinates in logical pixels and apply actions to your model. The SDK includes a complete example in <code>engine/examples/preferences.rs</code>.</p>
  <h2>Choose a host</h2>
  <h3>Desktop</h3><p>See <code>studio/src/main.rs</code> for event delivery, display scaling and presentation. The Qt Quick adapter in <code>qt/</code> shows two independent panels with text editing and accessibility. Run <code>./qt/check.sh</code> on Linux with Qt 6 Quick and Test installed.</p>
  <h3>Web</h3><p>From the engine folder, install the WebAssembly target and build the static site. The build uses Python 3.11 or newer and the native example renderer. Open the local address printed by the server.</p>
  ${code('rustup target add wasm32-unknown-unknown\n./build-web.sh\npython3 -m http.server 8080 --bind 127.0.0.1 --directory site')}
  <h2>Make it yours</h2><p>Choose an accent, tune the glass, and copy your settings as Rust. Keep the included MIT license and third-party notices when redistributing.</p>
  <div class="buttons">${btn('#/examples/system','Design system','arrow')}${btn('#/components','Components','arrow','soft')}</div></div>`
}
function route(){
  cleanup?.();cleanup=null
  const [page,kind,detail]=location.hash.replace(/^#\/?/,'').split('/')
  let title
  pop();search.close()
  document.body.classList.toggle('landing',!page)
  document.body.classList.toggle('immersive',page==='examples'&&studies.some(([id])=>id===kind))
  $$('nav a').forEach(a=>a.toggleAttribute('data-current',a.hash==='#/'+page))
  if(page==='components')title=catalog(kind,detail)
  else if(page==='examples')title=gallery(kind)
  else if(page==='guide'&&kind)title=api(kind)
  else if(page==='guide'){title='Get started';guide()}
  else home()
  document.title=title?title+' · Forma':'Forma — UI components for web and desktop'
  scrollTo(0,0)
}
main.addEventListener('click',async e=>{
  const button=e.target.closest('.copy')
  if(!button)return
  const text=button.nextElementSibling.textContent
  try{await navigator.clipboard.writeText(text);toast('Code copied')}
  catch{const selection=getSelection();selection.selectAllChildren(button.nextElementSibling);toast('Code selected · Press Ctrl+C to copy')}
})
const results=$('#matches')
let selected=0
function filter(){
  const q=input.value.toLowerCase().trim().replace(/^(controls|canvas)::/,'')
  const rows=[...items.map(t=>[t.title,groups[t.section].title,t.path,t.method]),...chapters.map(c=>[c.name,'API guide','#/guide/'+c.id,'rust api']),...extra.map(([t,k,d])=>[t,'In context','#/examples/'+k,d]),...examples.map(([k,t,d])=>[t,'Examples','#/examples/'+k,d]),['Get started','Guide','#/guide','install sdk setup']]
  const hits=rows.filter(([t,g,,m])=>(t+' '+g+' '+m+' '+m.replaceAll('_',' ')).toLowerCase().includes(q))
  hits.sort((a,b)=>Number(b[0].toLowerCase().startsWith(q))-Number(a[0].toLowerCase().startsWith(q)))
  results.innerHTML=hits.map(([title,group,path])=>`<a href="${path}">${escape(title)} <small>${group}</small></a>`).join('')||'<p>No results. Try “slider” or “Reel”.</p>'
  results.scrollTop=0;selected=0
  results.firstElementChild.setAttribute('data-active','')
}
function openSearch(){pop();input.value='';filter();search.showModal();input.focus()}
$('#search').onclick=openSearch
$('#find button').onclick=()=>search.close()
search.onclick=e=>{if(e.target===search||e.target.closest('a'))search.close()}
input.oninput=filter
input.onkeydown=e=>{
  const links=$$('#matches a')
  if(!links.length || e.isComposing)return
  if(e.key==='Enter'){e.preventDefault();links[selected].click()}
  if(!['ArrowDown','ArrowUp'].includes(e.key))return
  e.preventDefault()
  links[selected].removeAttribute('data-active')
  selected=(selected+(e.key==='ArrowDown'?1:-1)+links.length)%links.length
  links[selected].setAttribute('data-active','')
  links[selected].scrollIntoView({block:'nearest'})
}
addEventListener('keydown',e=>{
  if(e.key==='Escape')pop()
  if(search.open||e.target.matches('input,select,textarea'))return
  if((e.key.toLowerCase()==='k'&&(e.ctrlKey||e.metaKey))||e.key==='/'){e.preventDefault();openSearch()}
})
for(const event of ['keydown','keyup'])addEventListener(event,e=>{
  if(event==='keydown' && (search.open||e.ctrlKey||e.metaKey||e.altKey||e.repeat||e.target.matches('input,textarea')))return
  const key=e.key.toLowerCase(),frame=$('.featured iframe')
  if(frame&&['a','s','d','f'].includes(key))post(frame,{key,down:event==='keydown'})
})
addEventListener('message',e=>{
  if(e.origin!==location.origin||!e.data?.forma||!$$('iframe[data-tile]').some(f=>f.contentWindow===e.source))return
  const {ink,preset,open,search}=e.data
  if(search)openSearch()
  if(open!=null){
    const target={0:'motion',1:'keyboard',2:'materials',3:'controls',101:'focus',102:'quiet',103:'accent'}[open]
    if(target)location.hash='/examples/'+target
  }
  if(Number.isInteger(ink)){
    const c=ink<0?palette[preset]:ink.toString(16).padStart(6,'0')
    if(c&&c!==tint){tint=c;applyTheme()}
  }
})
try{
  const [index,docs]=await Promise.all([fetch('catalog.json?v=__FORMA_BUILD__'),fetch('LIBRARY.md?v=__FORMA_BUILD__')])
  groups=await index.json()
  chapters=(await docs.text()).split('## Live examples')[0].split(/^## /m).slice(1).map(section=>{
    const [name,...lines]=section.split('\n')
    return {name,id:slug(name),text:lines.join('\n')}
  })
  groups.forEach((g,section)=>{
    g.slug=slug(g.title);g.id=section
    g.items.forEach((it,i)=>{
      it.i=i;it.section=section;it.slug=slug(it.title)
      it.path='#/components/'+g.slug+'/'+it.slug
      items.push(it)
    })
  })
  $('.skip').onclick=e=>{e.preventDefault();main.focus()}
  addEventListener('hashchange',route)
  route()
  landscape($('footer canvas'),true)
}catch(error){
  console.error(error)
  main.innerHTML='<div class="wrap guide"><h1>Forma</h1><p>The catalog could not be loaded. Serve the complete site over HTTP and reload.</p><a href="studio.html?v=__FORMA_BUILD__&library&glass=liquid">Open the studio</a></div>'
}
