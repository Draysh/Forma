import {mountReference} from './reference.js?v=__FORMA_BUILD__'
import {iconMatch,searchIndex,lookup,spotlights} from './discovery.js?v=__FORMA_BUILD__'
import families from './icons.js?v=__FORMA_BUILD__'
import {landscape} from './lake.js?v=__FORMA_BUILD__'

const $ = s=>document.querySelector(s)
const $$ = s=>Array.from(document.querySelectorAll(s))
const escape = s=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const marks=new Map(families.flatMap(({icons})=>icons.map(mark=>[mark.name,mark])))
const iconNames={search:'Search',play:'Play',picture:'Hills',fluid:'Fluid',balanced:'Balanced',precise:'Precise',
  arrow:'ArrowRight',back:'ArrowLeft',open:'Open',code:'Brackets',down:'Down',up:'ArrowUp',sun:'Sun',moon:'Moon',
  copy:'Copy',menu:'MenuBars',download:'Download',book:'Book'}
function icon(name){
  if(name==='mark')return `<svg width="24" height="24" viewBox="0 0 24 24" aria-hidden="true"><path stroke="none" fill="currentColor" d="M0 0h24v8H8v4h8v4H8v8H0z"/><path stroke="none" fill="var(--accent)" d="M20 12h4v4h-4z"/></svg>`
  return glyph(marks.get(iconNames[name]||name))
}
$$('[data-icon]').forEach(n=>n.innerHTML=icon(n.dataset.icon))
const examples=[
  ['cutroom','Cutroom','Press C to show a clip in Cinema and Esc to bring the editor back.'],
  ['clips','Clip library','Browse scenes, scrub previews and undo changes to starred clips.'],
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
let tint='ada7ff',light=false,response='balanced'
try{
  const c=localStorage.getItem('forma-accent')
  if(/^[a-f0-9]{6}$/.test(c))tint=c
  light=localStorage.getItem('forma-scheme')==='light'
}catch{}
const post=(frame,data)=>frame.contentWindow?.postMessage({forma:true,...data},location.origin)
function applyTheme(){
  document.documentElement.dataset.theme=light?'light':'dark'
  const css=document.documentElement.style
  css.setProperty('--accent','#'+tint)
  // Keep the requested accent for art and controls. Lift only dark link
  // colors so custom shades still read on the dark navigation and panels.
  const rgb=tint.match(/../g).map(c=>parseInt(c,16))
  const luminance=channels=>channels.reduce((sum,c,i)=>{
    const v=c/255
    return sum+[.2126,.7152,.0722][i]*(v<=.04045?v/12.92:((v+.055)/1.055)**2.4)
  },0)
  let link=rgb
  for(let i=1;luminance(link)<.27&&i<=10;i++)link=rgb.map(c=>Math.round(c+(255-c)*i/10))
  css.setProperty('--dark-link','rgb('+link.join(' ')+')')
  css.setProperty('--selection-ink',light?'white':'#0a0a0e')
  $('#light').innerHTML=icon(light?'moon':'sun')
  $('#light').setAttribute('aria-pressed',light)
  $('#custom').value='#'+tint
  $$('.tints button').forEach((el,i)=>el.setAttribute('aria-pressed',palette[i]===tint))
  $$('#swatches button').forEach((el,i)=>el.setAttribute('aria-pressed',palette[i]===tint))
  $$('iframe[data-tile]').forEach(f=>post(f,themeFor(f)))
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
  if(show&&target==='#menu')$('nav a').focus()
  if(show&&target==='#accent')$('#swatches button[aria-pressed=true],#custom').focus()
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
let groups=[], items=[], indexRows=[], cleanup, toastTimer
function toast(text){
  clearTimeout(toastTimer)
  $('#toast').textContent=text
  toastTimer=setTimeout(()=>$('#toast').textContent='',1900)
}
const url=(view,scheme=light)=>`studio.html?v=__FORMA_BUILD__&${view}&glass=liquid&ink=${tint}${scheme?'&light':''}`
// Lazy frames may load after a theme change or receive a new spring response.
main.addEventListener('load',e=>{
  if(e.target.matches('iframe[data-tile]'))post(e.target,themeFor(e.target))
},true)
function frame(query,title,height=200,scheme=light){
  return `<iframe data-tile src="${url(query,scheme)}" title="${escape(title)}" height="${height}" loading="lazy"></iframe>`
}
function cover([id,title,copy]){
  return `<a class="example" href="#/examples/${id}"><div class="cover"><img loading="lazy" src="covers/${id}.png?v=__FORMA_BUILD__" alt="" width="840" height="540"></div><h3>${title} ${icon('open')}</h3><p>${copy}</p></a>`
}
const btn=(to,title,name,style='')=>`<a class="btn ${style}" href="${to}">${title} ${icon(name)}</a>`
const themeFor=f=>({tint,light:f.dataset.scheme ? f.dataset.scheme==='light' : !f.closest('.dock')&&light,response})
function segments(id,name,options,selected=0){
  return `<div class="segments" role="group" id="${id}" aria-label="${name}">
    ${options.map(([label,symbol],i)=>`<button aria-pressed="${i===selected}">${symbol?icon(symbol):''}${label}</button>`).join('')}
  </div>`
}
function bindGroup(id,change){
  const buttons=$$('#'+id+' button')
  buttons.forEach((b,index)=>b.onclick=()=>{
    if(b.getAttribute('aria-pressed')==='true')return
    buttons.forEach(el=>el.setAttribute('aria-pressed',el===b))
    change(index)
  })
}
function home(){
  const examplesHere=['reel','postcards','nightfall'].map(id=>examples.find(entry=>entry[0]===id))
  const samples=['keycaps','text-field','slider'].map(slug=>items.find(i=>i.slug===slug))
  const sample=i=>frame(`library=${samples[i].section}&tile=${samples[i].i}&bare`,samples[i].title,112)
  const demo=i=>{
    const [id,title]=examplesHere[i]
    return frame(id+'&showcase',title+' interactive example',700)
  }
  const descriptions=['Trim a clip and play back the mix.','Edit a landscape and try undo.','Switch on the city lights, layer by layer.']
  const actions=i=>`${descriptions[i]} <a href="#/examples/${examplesHere[i][0]}">Open ${examplesHere[i][1]} ${icon('open')}</a>`
  const recipe=`use forma_engine::*;

fn lake(
    ui: &mut Controls,
    p: &mut Canvas<'_>,
    moon: f32, lit: bool,
) {
    let a = rect(24., 16., 240., 40.);
    let b = rect(24., 72., 200., 48.);
    ui.precise_slider(p, 358, a,
        "Moon height", (0., 100.), moon);
    ui.toggle(p, 359, b,
        "Cabin lights", lit);
}`
  main.innerHTML=`
    <section class="hero">
      <div class="panorama" aria-hidden="true">
        <img src="shore.png?v=__FORMA_BUILD__" fetchpriority="high" alt="">
        <canvas class="windows"></canvas><canvas class="sky"></canvas>
      </div>
      <div class="intro">
        <h1 aria-label="Forma">${wordmark()}</h1>
        <p>One Rust UI library for desktop and web.</p>
        <div class="buttons">${btn('#/components','Browse components','arrow')}${btn('#/guide','Get started','open','soft')}</div>
      </div>
      <div class="dock">
        ${frame('accent&tile=1&bare','Moon height, cabin lights and accent color',100,false)}
        <button id="show-code">${icon('code')} View code</button>
      </div>
      <dialog id="scene-code" aria-label="Lake controls in Rust">
        <div class="heading"><h3>Lake controls</h3><button>Close</button></div>
        <p>These controls draw the slider and switch. <a href="https://github.com/Draysh/Forma/blob/main/engine/web/lake.js">See how they change the landscape ${icon('open')}</a></p>
        ${code(recipe)}
        <a href="#/guide">Set up Forma ${icon('arrow')}</a>
      </dialog>
    </section>
    <div class="wrap home">
      <section class="explore" aria-labelledby="explore-heading">
        <div class="heading"><h2 id="explore-heading">Explore components</h2><a href="#/components">All ${items.length} ${icon('arrow')}</a></div>
        <div class="trial">
          ${segments('samples','Component preview',[['Buttons'],['Inputs'],['Sliders']])}
          <div class="playground">
            <div class="featured">${sample(0)}</div>
            <a class="try-link" href="${samples[0].path}">Explore keycaps ${icon('arrow')}</a>
          </div>
          <div class="effects">
            <div class="pond" aria-hidden="true"><img src="shore.png?v=__FORMA_BUILD__" alt=""><canvas class="windows"></canvas><canvas class="sky"></canvas></div>
            ${frame('components&tile=1&bare','Lake effects and kitten',112)}
          </div>
        </div>
      </section>
      <section class="showroom">
        <div class="split">
          <h2>See it in <br>action<span>.</span></h2>
          <div class="choose">
            ${segments('studies','Live example',[['Reel','play'],['Postcards','picture'],['Nightfall','moon']])}
            <p aria-live="polite">${actions(0)}</p>
          </div>
        </div>
        <div class="stage">${demo(0)}</div>
      </section>
      <section class="split customize">
        <div>
          <h2>Make it yours<span>.</span></h2>
          <p>Pick a color and a spring response.<br>Tap the bottle to mix a new shade.</p>
          <div class="choices">
            <div class="tints" role="group" aria-label="Accent color">
              ${palette.slice(0,6).map((v,i)=>`<button style="--swatch:#${v}" aria-pressed="${v===tint}" aria-label="${names[i]}" title="${names[i]}"></button>`).join('')}
            </div>
            ${segments('response','Spring response',[['Fluid','fluid'],['Balanced','balanced'],['Precise','precise']],['fluid','balanced','precise'].indexOf(response))}
          </div>
        </div>
        <div class="bottle">${frame('accent&tile=2&bare','Mix a new accent color',316)}</div>
      </section>
      <section class="split install">
        <div>
          <h2>One library.<br>Two platforms<span>.</span></h2>
          <p>Write your controls once in Rust. Run them natively on desktop and in the browser with WebAssembly.</p>
          <div class="buttons">${btn('#/guide','Get started','arrow')}${btn('forma-sdk.zip?v=__FORMA_BUILD__','Download SDK','download','soft')}</div>
        </div>
        <div class="source-preview"><b>${icon('code')} lake.rs</b>${code(recipe)}</div>
      </section>
    </div>`

  const lake=landscape($('.panorama'),$('.horizon'),$('.pond'))
  const dialog=$('#scene-code')
  $('#show-code').onclick=()=>dialog.showModal()
  $('#scene-code button').onclick=()=>dialog.close()
  bindGroup('samples',i=>{
    $('.featured').innerHTML=sample(i)
    $('.try-link').href=samples[i].path
    $('.try-link').innerHTML='Explore '+escape(samples[i].title.toLowerCase())+' '+icon('arrow')
  })
  bindGroup('studies',i=>{
    $('.stage').innerHTML=demo(i)
    $('.choose p').innerHTML=actions(i)
  })
  $$('.tints button').forEach((el,i)=>el.onclick=()=>{tint=palette[i];applyTheme()})
  bindGroup('response',i=>{
    response=['fluid','balanced','precise'][i]
    $$('iframe[data-tile]').forEach(f=>post(f,{response,demo:!!f.closest('.bottle')}))
  })
  function update(e){
    if(e.origin!==location.origin||!e.data?.forma)return
    if(e.source===$('.stage iframe').contentWindow){
      if(e.data.height>=300&&e.data.height<=4096)$('.stage iframe').height=e.data.height
    }else if(e.source===$('.dock iframe').contentWindow||e.source===$('.effects iframe').contentWindow){
      lake.update(e.data)
    }
  }
  addEventListener('message',update)
  const reveal=new IntersectionObserver(entries=>{
    for(const entry of entries)if(entry.isIntersecting){
      entry.target.classList.add('arrived')
      reveal.unobserve(entry.target)
    }
  },{rootMargin:'0px 0px -5%'})
  $$('.home section,.stage,.horizon').forEach(el=>reveal.observe(el))
  cleanup=()=>{
    lake.close()
    reveal.disconnect()
    $('.horizon').classList.remove('arrived')
    removeEventListener('message',update)

  }
}
function pixelPath(rows,inset=0){
  const n=rows.length
  let d=''
  rows.forEach((bits,y)=>{for(let x=0;x<n;x++)if(bits&(1<<(n-1-x)))d+='M'+(x-inset)+' '+(y-inset)+'h1v1h-1Z'})
  return d
}
function glyph(mark,pitch=2,classic=false){
  if(!mark)return ''
  if(mark.vector&&!classic){
    const {fill,stroke,width}=mark.vector
    const px=9*pitch
    return `<svg class="symbol" width="${px}" height="${px}" viewBox="0 0 18 18" aria-hidden="true"><g>${fill?`<path fill="currentColor" d="${fill}"/>`:''}${stroke?`<path fill="none" stroke="currentColor" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round" d="${stroke}"/>`:''}</g></svg>`
  }
  const rows=mark.rows||mark
  const n=rows.length,d=pixelPath(rows)
  if(n===16)pitch/=2
  return `<svg class="pixel" style="width:${pitch*n}px;height:${pitch*n}px" viewBox="0 0 ${n} ${n}" shape-rendering="crispEdges" fill="currentColor" aria-hidden="true"><path d="${d}"/></svg>`
}
function code(text){
  const html=escape(text).replace(/(&quot;.*?&quot;)|\b(use|fn|mut|let|pub|true|false)\b|\b([A-Z]\w*|\d+)\b/g,
    (match,str,keyword)=>`<span class="${str?'str':keyword?'kw':'type'}">${match}</span>`)
  return `<div class="snippet"><button class="copy" aria-label="Copy code">${icon('copy')} Copy</button><pre><code>${html}</code></pre></div>`
}
function sample(item){
  const {section,i,note,code:rust,path}=item
  const title=displayTitle(item)
  const height=section===4?274:section===6?238:204
  return `<article class="sample" id="sample-${i}">
    <div class="caption"><a href="${path}">${escape(title)}</a><button aria-expanded="false" aria-label="Show code for ${escape(title)}">${icon('code')} Code</button></div>
    ${frame('library='+section+'&tile='+i,title,height)}
    <div class="source" hidden><p>${escape(note)}</p>${code(rust)}</div>
  </article>`
}
function iconLibrary(requested){
  const root=$('#icon-library')
  root.innerHTML=`
    <div class="icon-tools">
      <label>${icon('search')}<input type="search" aria-label="Filter icons" placeholder="Find an icon…" autocomplete="off"></label>
      <output aria-live="polite"></output>
    </div>
    <div class="icon-options">
      <div role="group" aria-label="Icon style" class="icon-modes">
        <button data-style="default" aria-pressed="true">Default</button>
        <button data-style="pixel" aria-pressed="false">Pixel</button>
      </div>
      <div role="group" aria-label="Icon preview" class="icon-modes">
        <button data-mode="large" aria-pressed="true">Large</button>
        <button data-mode="actual" aria-pressed="false">Actual size</button>
        <button data-mode="inverse" aria-pressed="false">Inverted</button>
      </div>
    </div>
    <p id="glyph-hint"></p>
    ${families.map(({family,icons})=>`<section><div class="family-heading"><h2>${family}</h2><button class="replay" aria-label="Replay ${family} animations">${icon('play')} Replay</button></div><div class="icon-grid">
      ${icons.map(({name,rows})=>`<button data-glyph="${name}" title="Copy Glyph::${name}" aria-label="Copy Glyph::${name}">
        <span class="ink-pair"></span>
        <span>${name.replace(/([a-z])([A-Z])/g,'$1 $2')}</span>
      </button>`).join('')}
    </div></section>`).join('')}
    <p hidden>No icons found. Try a name like Pencil or a group like Sound.</p>`
  const styles=root.querySelectorAll('[data-style]')
  function useStyle(pixel){
    for(const option of styles)option.setAttribute('aria-pressed',String((option.dataset.style==='pixel')===pixel))
    for(const b of root.querySelectorAll('[data-glyph]')){
      const mark=marks.get(b.dataset.glyph)
      b.querySelector('.ink-pair').innerHTML=`<span>${glyph(mark,4,pixel)}</span><span>${glyph(mark,2,pixel)}</span>`
    }
    $('#glyph-hint').textContent=(pixel?'Use Canvas::pixel_frame for the original pixel set.':'Use Canvas::glyph for smooth controls and pixel illustrations.')+' Select an icon to copy its Rust name.'
  }
  for(const option of styles)option.onclick=()=>useStyle(option.dataset.style==='pixel')
  useStyle(false)
  const field=root.querySelector('input')
  if(marks.has(requested))field.value=requested
  const modes=root.querySelectorAll('[data-mode]')
  for(const mode of modes)mode.onclick=()=>{
    root.dataset.preview=mode.dataset.mode
    for(const option of modes)option.setAttribute('aria-pressed',String(option===mode))
  }
  const sections=[...root.querySelectorAll('section')]
  // Only the clock lives here. The exact poses come from Glyph::motion_frame.
  const reduced=matchMedia('(prefers-reduced-motion: reduce)')
  const running=new Map()
  function play(button,delay=0,hover=false){
    if(reduced.matches)return
    const previous=running.get(button)
    if(previous){
      if(hover)return
      cancelAnimationFrame(previous)
    }
    const {icons,stepMs}=families[sections.indexOf(button.closest('section'))]
    const {frames,rows,inset,vector}=icons.find(g=>g.name===button.dataset.glyph)
    const paths=button.querySelectorAll('.pixel path'), shapes=button.querySelectorAll('.symbol g')
    const start=performance.now()+delay
    let last=-1
    function draw(now){
      const step=Math.max(0,Math.floor((now-start)/stepMs))
      const done=reduced.matches||step>frames.length||button.hidden||!root.isConnected||
        (hover&&step===0&&!button.matches(':hover'))
      if(shapes.length){
        const identity=[1,0,0,1,0,0]
        const from=vector.poses[step-1]||identity, to=vector.poses[step]||identity
        const progress=Math.max(0,(now-start)/stepMs-step)
        const pose=from.map((v,i)=>v+(to[i]-v)*progress)
        for(const shape of shapes){
          if(done)shape.removeAttribute('transform')
          else shape.setAttribute('transform','matrix('+pose.join(' ')+')')
        }
      }
      if(paths.length&&(done||last!==step)){
        const d=done||!step?pixelPath(rows):pixelPath(frames[step-1],inset)
        for(const path of paths)path.setAttribute('d',d)
        last=step
      }
      if(done)running.delete(button)
      else running.set(button,requestAnimationFrame(draw))
    }
    draw(performance.now())
  }
  for(const b of root.querySelectorAll('[data-glyph]')){
    b.onpointerenter=e=>{if(e.pointerType==='mouse')play(b,85,true)}
    b.onfocus=()=>{if(b.matches(':focus-visible'))play(b)}
  }
  for(const section of sections){
    section.querySelector('.replay').onclick=()=>{
      section.querySelectorAll('[data-glyph]:not([hidden])').forEach((b,i)=>play(b,i*80))
    }
  }
  function refine(){
    const term=field.value.trim()
    let count=0
    for(const section of sections){
      const family=section.querySelector('h2').textContent.toLowerCase()
      const start=count
      for(const b of section.querySelectorAll('[data-glyph]')){
        b.hidden=!iconMatch(b.dataset.glyph,family,term)
        if(!b.hidden)count++
      }
      section.hidden=start===count
    }
    root.querySelector('output').textContent=count+(count===1?' icon':' icons')
    root.lastElementChild.hidden=count>0
  }
  field.oninput=refine
  refine()
  if(marks.has(requested))root.querySelector('[data-glyph="'+requested+'"]').classList.add('found')
  root.onclick=async e=>{
    const b=e.target.closest('button[data-glyph]')
    if(!b)return
    play(b)
    const name='Glyph::'+b.dataset.glyph
    try{await navigator.clipboard.writeText(name);toast(name+' copied')}
    catch{window.prompt('Copy the Rust name',name)}
  }
}
const ranked=['basics','actions','inputs','selection','sliders','pickers','navigation','overlays','feedback','media','motion','data','charts','planning','instruments','assistant','developer']
const groupMark=g=>glyph(marks.get(g.iconName)||g.icon)
const displayTitle=t=>t.slug==='pixel-icons'?'Icons':t.title
const exampleBy=id=>examples.find(([key])=>key===id)
function directory(ordered){
  const featured=['slider','button-icon-button','time-picker','pixel-icons'].map(slug=>items.find(t=>t.slug===slug))
  return `<div class="directory">
    <p>Try any of the ${items.length} live controls, inspect its behavior and copy the Rust.</p>
    <div class="quick-picks">${featured.map((t,i)=>`<a href="${t.path}">${icon(['Precise','Play','Sunrise','Pencil'][i])}${displayTitle(t)}</a>`).join('')}</div>
    <div class="directory-groups">
      ${ordered.map(g=>`<section>
        <h2><a href="#/components/${g.slug}">${groupMark(g)}${g.title}${icon('arrow')}</a></h2>
        ${g.items.map(t=>`<a href="${t.path}">${displayTitle(t)}</a>`).join('')}
      </section>`).join('')}
    </div>
    </div>`
}
function sectionPage(g){
  const [slug,tip,id]=spotlights[g.slug]
  const lead=g.items.find(it=>it.slug===slug)
  const rest=g.items.filter(it=>it!==lead)
  const [,,description]=exampleBy(id)
  const next=ranked[(ranked.indexOf(g.slug)+1)%ranked.length]
  return `<div class="spotlight">
    <div><h2><a href="${lead.path}">${displayTitle(lead)}</a></h2>
    <p>${tip}</p><a class="try-link" href="${lead.path}">View reference ${icon('arrow')}</a></div>
    ${frame('library='+g.id+'&tile='+lead.i,displayTitle(lead),g.id===4?274:g.id===6?238:208)}
  </div>
  <div class="samples">${rest.map(sample).join('')}
    <a class="context" href="#/examples/${id}">
      <img src="covers/${id}.png?v=__FORMA_BUILD__" loading="lazy" alt="">
      <strong>Open ${exampleBy(id)[1]} ${icon('open')}</strong>
      <span>${description}</span></a>
  </div>
  <div class="next"><a href="#/components">${icon('back')} All components</a><a href="#/components/${next}">Next · ${groups.find(c=>c.slug===next).title} ${icon('arrow')}</a></div>`
}
function catalog(section,detail,requested){
  const ordered=ranked.map(slug=>groups.find(g=>g.slug===slug))
  const current=ordered.find(g=>g.slug===section)
  const item=current?.items.find(it=>it.slug===detail)
  const showIcons=item?.slug==='pixel-icons'
  const title=item?displayTitle(item):current?.title||'Components'
  const categories=ordered.map(g=>`<a href="#/components/${g.slug}" ${g===current?'aria-current="page"':''}>${groupMark(g)}${g.title}<small>${g.items.length}</small></a>`).join('')
  main.innerHTML=`<div class="wrap catalog">
    <aside aria-label="Component categories"><button id="filter">${icon('search')} Find a component</button>
    <a href="#/components" ${!current?'aria-current="page"':''}>${icon('Grid')}All components<small>${items.length}</small></a>${categories}</aside>
    <div class="collection">
      ${current?`<div class="crumb"><a href="#/components">Components</a> / ${item?`<a href="#/components/${current.slug}">${current.title}</a>`:current.items.length+' previews'}</div>`:''}
      <h1>${escape(title)}<span>.</span></h1>
      <label class="picker">${current?groupMark(current):icon('Grid')} Category <select><option value="">All components</option>${ordered.map(g=>`<option value="${g.slug}" ${g===current?'selected':''}>${g.title}</option>`).join('')}</select>${icon("down")}</label>
      ${showIcons?'<div id="icon-library"></div><h2 class="live-icons">Try the Rust controls</h2>':''}
      ${item?'<div id="reference"></div>':current?sectionPage(current):directory(ordered)}
      ${item?'':`<details class="extended"><summary>Desktop and media controls</summary><p>Try these controls in a complete example.</p><div>${extra.map(([title,path])=>`<a href="#/examples/${path}">${title} ${icon('arrow')}</a>`).join('')}</div></details>`}
    </div></div>`
  $('#filter').onclick=openSearch
  $('.picker select').onchange=e=>location.hash='/components'+(e.target.value?'/'+e.target.value:'')
  $$('.sample .caption button').forEach(b=>b.onclick=()=>{
    const source=b.closest('.sample').querySelector('.source')
    source.hidden=!source.hidden
    b.setAttribute('aria-expanded',!source.hidden)
    b.innerHTML=icon('code')+(source.hidden?' Code':' Hide')
  })
  if(showIcons)iconLibrary(requested)
  if(item)cleanup=mountReference($('#reference'),{item,items,groups,url,code,escape,toast,icon,post,themeFor,showIcons})
  return title
}
const studies=[...examples,['motion','Spring editor'],['commands','Command menu'],['volume','Volume & mute']]
function gallery(name){
  const app=studies.find(([id])=>id===name)
  if(app){
    const link=url(name==='commands'?'library=12&commands':name==='clips'?'cutroom&player&clips':name==='cutroom'?'cutroom&player':name)
    main.innerHTML=`<div class="app"><div class="appbar"><a href="#/examples">${icon('back')} Examples</a><span>${app[1]}</span><a href="${link}" target="_blank" rel="noopener">Open full screen ${icon('open')}</a></div>
      <iframe title="${app[1]}" src="${link}"></iframe></div>`
    return app[1]
  }
  const sections=[
    ['Start here',['cutroom','accent','focus']],
    ['Pictures and sound',['postcards','nightfall','reel','clips']],
    ['Design and interaction',['system','theme','components','keyboard','materials','controls','quiet']]
  ]
  main.innerHTML=`<div class="wrap gallery"><h1>Examples<span>.</span></h1>
    <p>Explore complete interfaces built from Forma controls.</p>
    ${sections.map(([title,ids],i)=>`<section><h2>${title}</h2><div class="grid ${i===0?'showcase':i===1?'pictures':''}">${ids.map(id=>cover(exampleBy(id))).join('')}</div></section>`).join('')}
    <h2>More tools</h2>
    <div class="buttons">${btn('#/examples/volume','Volume embed','open','soft')}${btn('#/examples/commands','Command menu','open','soft')}${btn('#/examples/motion','Spring studio','open','soft')}</div></div>`
  return 'Examples'
}
// Display the SDK guide from the same document shipped with the source.
// Inline text is escaped before applying the small set of markup used there.
let chapters=[]
function chapterBody(text){
  const inline=s=>escape(s).replace(/\[([^\]]+)\]\(([^)]+)\)/g,(_,label,path)=>{
    const href=path.startsWith('https://')?path:'https://github.com/Draysh/Forma/blob/main/engine/'+path
    return `<a href="${href}">${label}</a>`
  })
    .replace(/`([^`]+)`/g,'<code>$1</code>').replace(/\*\*(.+?)\*\*/g,'<b>$1</b>')
  return text.split(/```[^\n]*\n([\s\S]*?)```/g).map((part,i)=>{
    if(i%2)return code(part.trimEnd())
    return part.trim().split(/\n\n+/).map(block=>{
      if(!block)return ''
      const lines=block.split('\n')
      if(block.startsWith('### '))return '<h2>'+inline(block.slice(4))+'</h2>'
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
  const example={'media-tools':'cutroom','desktop-components':'postcards','application-foundations':'nightfall',
    'design-system':'system','apply-a-theme':'theme','mix-an-accent':'accent','command-menu':'commands',
    'pick-a-time':'quiet','compose-a-timer':'focus','use-the-controls-in-a-project':'components',
    'volume-and-mute':'volume','shared-engine-apis':'controls'}
  const study=studies.find(([id])=>id===example[page.id])
  const links=chapters.map(c=>`<a href="#/guide/${c.id}" ${c===page?'aria-current="page"':''}>${c.name}</a>`).join('')
  main.innerHTML=`<div class="wrap catalog docs">
    <aside><a href="#/guide">${icon('back')} Get started</a>${links}</aside>
    <div class="guide"><a class="crumb" href="#/guide">Guide</a>
    <h1>${page.name}<span>.</span></h1>
    <label class="picker">Chapter<select>${chapters.map(c=>`<option value="${c.id}" ${c===page?'selected':''}>${c.name}</option>`).join('')}</select>${icon('down')}</label>
    ${study?`<a class="source-link" href="#/examples/${study[0]}">Try ${study[1]} ${icon('open')}</a>`:''}
    ${chapterBody(page.text)}
    <div class="buttons">${btn('forma-sdk.zip?v=__FORMA_BUILD__','Download SDK','download','soft')}${btn('#/components','Components','arrow','soft')}</div></div></div>`
  $('.picker select').onchange=e=>location.hash='/guide/'+e.target.value
  return page.name
}
function guide(){
  const hosts=[
    `<h2>Run your first control</h2><p>Extract the SDK into a folder named <code>forma</code>. Open a terminal there with stable Rust and Cargo installed. On Ubuntu, install <code>pkg-config</code> and <code>libasound2-dev</code> for Studio.</p>
    ${code('cd engine\ncargo run --locked --release -p forma-studio --example first_control')}
    <p>Drag the slider or press an arrow key. The window starts at 64 and redraws while the spring settles.</p>
    <a class="source-link" href="first_control.rs?v=__FORMA_BUILD__" download>Download first_control.rs ${icon('download')}</a>
    <h2>Make a standalone app</h2>
    <p>From <code>forma/engine</code>, create a sibling project and give it the same window and drawing code. These commands use a POSIX shell.</p>
    ${code('cargo new --bin ../../first-forma\ncp studio/examples/first_control.rs ../../first-forma/src/main.rs\ncd ../../first-forma\ncargo add --path ../forma/engine\ncargo add winit@0.30 softbuffer@0.4\ncargo run --release')}
    <p>For an existing Rust app, set the path relative to its Cargo.toml. The window and presentation crates are optional if you already have a host.</p>
    ${code('[dependencies]\nforma-engine = { path = "../forma/engine" }')}`,
    `<h2>Serve the component library</h2><p>Open the extracted SDK folder with stable Rust, Cargo and Python 3.11 or newer installed. On Ubuntu the native renderer also needs <code>pkg-config</code> and <code>libasound2-dev</code>.</p>
    ${code('cd engine\nrustup target add wasm32-unknown-unknown\nsh build-web.sh\npython3 -m http.server 8080 --bind 127.0.0.1 --directory site')}
    <p>Open <code>http://127.0.0.1:8080/</code>. Serve the entire <code>site</code> folder together. See <code>web/embed.html</code> for a volume control that sends level changes to its host.</p>
    ${btn('embed.html','Try the embed','open','soft')}`,
    `<h2>Integrate a Qt Quick item</h2><p>Start in the extracted SDK directory on Linux. Install Rust, a C++ compiler, pkg-config and the Qt 6 Quick and Test development packages.</p>
    ${code('cd engine\nbash qt/check.sh')}
    <p>The check runs the adapter with two independent panels. Use <code>qt/test/panel.rs</code> for your Rust model and <code>qt/forma_item.cpp</code> for keyboard input, display scaling and accessibility.</p>
    ${btn('https://github.com/Draysh/Forma/blob/main/engine/qt/README.md','Qt Quick guide','open','soft')}`
  ]
  main.innerHTML=`<div class="wrap guide"><h1>Get started<span>.</span></h1>
    <p>Draw your first Forma control in a native window, a browser canvas or a Qt Quick item. All three use the same Rust engine.</p>
    <div class="buttons">${btn('forma-sdk.zip?v=__FORMA_BUILD__','Download SDK __FORMA_VERSION__','download')}${btn('#/guide/shared-engine-apis','API guide','arrow','soft')}</div>
    <div class="route-tabs">${segments('start','Choose a platform',[['Desktop'],['Web'],['Qt Quick']])}</div>
    <section class="starter">${hosts[0]}</section>
    <h2>Inside the control</h2>
    ${frame('library=3&tile=0','Try the Precise slider',180)}
    ${code(items.find(i=>i.slug==='slider').code)}
    <p>Keep Controls, Fonts and the model alive between frames. Call <code>ui.begin</code> with elapsed seconds, draw with stable IDs and call <code>ui.finish</code>. Apply actions to your model and redraw while <code>ui.moving</code> is true.</p>
    <h2>Explore the guide</h2><div class="guide-chapters">${chapters.map(c=>`<a href="#/guide/${c.id}">${c.name} ${icon('arrow')}</a>`).join('')}</div>
    <p>Keep the <a href="LICENSE">MIT license</a> and <a href="THIRD_PARTY.txt">third-party notices</a> with your build.</p></div>`
  bindGroup('start',i=>$('.starter').innerHTML=hosts[i])
}
function changelog(){
  main.innerHTML=`<div class="wrap guide changelog"><h1>Changelog<span>.</span></h1>
    <p>SDK __FORMA_VERSION__ · Build <code>__FORMA_BUILD__</code></p>
    <div class="buttons">${btn('forma-sdk.zip?v=__FORMA_BUILD__','Download SDK','download')}${btn('#/guide','Get started','arrow','soft')}</div>
    <h2><a href="#/components/basics/pixel-icons">A new set of controls ${icon('arrow')}</a></h2>
    <p>Play, Pencil and the other functional symbols now use smooth shapes. The illustrations keep their pixel detail. Existing Glyph names still work. Choose Pixel in the gallery or call <code>Canvas::pixel_frame</code> for the original artwork.</p>
    <h2><a href="#/components/sliders/slider">Live references ${icon('arrow')}</a></h2>
    <p>Compare themes, change the preview width, export a PNG and inspect Rust examples. Search understands tasks like “edit” and “color picker” as well as Rust names.</p>
    <h2><a href="#/examples/cutroom">More room for playback ${icon('arrow')}</a></h2>
    <p>Cutroom opens with a single sidebar. Press C for Cinema and Escape to return. Sliders keep keyboard focus after a click.</p>
    <h2><a href="#/examples/accent">Motion and color ${icon('arrow')}</a></h2>
    <p>Switch spring responses on the home page to see the bottle react. Try the lake controls with the small landscape beside them.</p>
    <a class="source-link" href="https://github.com/Draysh/Forma/commits/main/">Commit history ${icon('open')}</a></div>`
}
function route(){
  cleanup?.();cleanup=null
  const [page,kind,detail,requested]=location.hash.replace(/^#\/?/,'').split('/')
  let title
  pop();search.close()
  document.body.classList.toggle('landing',!page)
  document.body.classList.toggle('immersive',page==='examples'&&studies.some(([id])=>id===kind))
  $$('nav a').forEach(a=>a.toggleAttribute('data-current',a.hash==='#/'+page))
  if(page==='components')title=catalog(kind,detail,requested)
  else if(page==='examples')title=gallery(kind)
  else if(page==='guide'&&kind)title=api(kind)
  else if(page==='guide'){title='Get started';guide()}
  else if(page==='changelog'){title='Changelog';changelog()}
  else home()
  document.title=title?title+' · Forma':'Forma — UI components for web and desktop'
  scrollTo(0,0)
  const app=$('.app iframe')
  if(app){
    app.focus({preventScroll:true})
    app.addEventListener('load',()=>{
      if(document.activeElement===document.body||document.activeElement===app)app.focus({preventScroll:true})
    },{once:true})
  }else if(page){
    const target=$('.found')||$('main h1')||main
    if(target.tagName==='H1')target.tabIndex=-1
    target.focus({preventScroll:true})
    if(target.matches('.found'))target.scrollIntoView({block:'center'})
  }
}
main.addEventListener('click',async e=>{
  const button=e.target.closest('.copy')
  if(!button)return
  const text=button.nextElementSibling.textContent
  try{
    await navigator.clipboard.writeText(text)
    toast('Code copied')
    if(button.isConnected){
      button.innerHTML=icon('Done')+' Copied'
      clearTimeout(button.restore)
      button.restore=setTimeout(()=>{button.innerHTML=icon('copy')+' Copy'},1600)
    }
  }
  catch{const selection=getSelection();selection.selectAllChildren(button.nextElementSibling);toast('Code selected · Press Ctrl+C to copy')}
})
const results=$('#matches')
let selected=0
function filter(){
  const hits=lookup(indexRows,input.value)
  results.innerHTML=hits.map(([title,group,path,,mark])=>`<a href="${path}"><span>${mark?icon(mark):''}${escape(title)}</span> <small>${group}</small></a>`).join('')||
    '<p>No results. Try “slider”, “edit” or “Reel”.</p>'
  results.scrollTop=0;selected=0
  results.firstElementChild.setAttribute('data-active','')
  $('#search-summary').textContent=hits.length?hits.length+(hits.length===1?' result. ':' results. ')+hits[0][0]+', '+hits[0][1]:'No results.'
}
function openSearch(){pop();input.value='';filter();search.showModal();input.focus()}
$('#search').onclick=openSearch
$('#find button').onclick=()=>search.close()
search.onclick=e=>{
  const link=e.target.closest('a')
  if(e.target===search||link)search.close()
  if(link&&link.hash===location.hash){e.preventDefault();route()}
}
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
  $('#search-summary').textContent=links[selected].textContent
  links[selected].scrollIntoView({block:'nearest'})
}
addEventListener('keydown',e=>{
  if(e.key==='Escape'){
    const trigger=$('#accent[aria-expanded=true],#menu[aria-expanded=true]')
    pop()
    trigger?.focus()
  }
  if($('dialog[open]')||e.isComposing)return
  if(e.target.matches('input,select,textarea')&&!e.ctrlKey&&!e.metaKey)return
  if((e.key.toLowerCase()==='k'&&(e.ctrlKey||e.metaKey))||e.key==='/'){e.preventDefault();openSearch()}
})
for(const event of ['keydown','keyup'])addEventListener(event,e=>{
  if(event==='keydown' && ($('dialog[open]')||e.ctrlKey||e.metaKey||e.altKey||e.repeat||e.target.matches('input,textarea')))return
  const key=e.key.toLowerCase(),frame=$('.featured iframe')
  if(frame&&['a','s','d','f'].includes(key))post(frame,{key,down:event==='keydown'})
})
addEventListener('message',e=>{
  if(e.origin!==location.origin||!e.data?.forma||!$$('iframe[data-tile]').some(f=>f.contentWindow===e.source))return
  const {ink,preset,open,search}=e.data
  if(search)openSearch()
  if(open!=null){
    if(open>=5&&open<100){location.hash='/components';return}
    const target={0:'motion',1:'keyboard',2:'materials',3:'controls',101:'focus',102:'quiet',103:'accent',104:'theme',105:'nightfall',106:'postcards',107:'reel',108:'system',109:'cutroom'}[open]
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
  indexRows=searchIndex({items,groups,chapters,examples,extra,families})
  $('.skip').onclick=e=>{e.preventDefault();main.focus()}
  addEventListener('hashchange',route)
  route()

}catch(error){
  console.error(error)
  main.innerHTML='<div class="wrap guide"><h1>Forma</h1><p>The catalog could not be loaded. Serve the complete site over HTTP and reload.</p><a href="studio.html?v=__FORMA_BUILD__&library&glass=liquid">Open the studio</a></div>'
}
