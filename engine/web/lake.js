// The scene and its overlay share normalized coordinates. Only the small
// effects layer repaints while the shoreline is on screen.
function random(seed) {
  return () => ((seed = (Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
}

function moonSprite(){
  const sprite=document.createElement('canvas')
  sprite.width=sprite.height=49
  const p=sprite.getContext('2d'), rand=random(13)
  const craters=Array.from({length:42},()=>[rand()*48,rand()*48,1+rand()*4])
  for(let y=0;y<49;y++)for(let x=0;x<49;x++){
    const r=Math.hypot(x-24,y-24)
    if(r>24.4)continue
    const crater=craters.some(([a,b,s])=>Math.hypot(x-a,y-b)<s)
    p.fillStyle=r>23?'#fff9e4':crater?(rand()<.7?'#ffe5c5':'#fff0d3'):'#fff7dd'
    p.fillRect(x,y,1,1)
  }
  return sprite
}

// Isolate the lit windows and their reflection. Keep the cabin's roof,
// shoreline and the surrounding forest intact when the switch is off.
function windows(img,mask,footer){
  const w=mask.width=img.naturalWidth,h=mask.height=img.naturalHeight
  const p=mask.getContext('2d')
  const x=Math.floor(w*(footer?.13:.116)),y=Math.floor(h*(footer?.438:.494))
  const height=h*(footer?.52:.36)
  p.drawImage(img,x,y,w*.085,height,x,y,w*.085,height)
  const area=p.getImageData(x,y,w*.085,height)
  const data=area.data
  for(let i=0;i<data.length;i+=4){
    const warm=Math.min(1,Math.max(0,(data[i]-data[i+2]+24)/36))
    data[i]=29;data[i+1]=25;data[i+2]=56
    data[i+3]=255*warm
  }
  p.putImageData(area,x,y)
}

function cabin(root,footer=false){
  const img=root.querySelector('img'),mask=root.querySelector('.windows')
  const load=()=>windows(img,mask,footer)
  if(img.complete&&img.naturalWidth)load()
  else img.addEventListener('load',load,{once:true})
  return {
    light(lit){mask.style.opacity=lit?0:1},
    close(){img.removeEventListener('load',load);mask.style.opacity=0}
  }
}

// The small preview shows the same state when the controls are below the lake.
export function landscape(root,horizon,pond){
  const scenes=[scene(root,horizon),scene(pond)]
  return {
    update(state){for(const view of scenes)view.update(state)},
    close(){for(const view of scenes)view.close()}
  }
}

function scene(root,horizon){
  const moon=moonSprite(),rand=random(42)
  const cabins=[cabin(root)]
  if(horizon)cabins.push(cabin(horizon,true))
  const canvas=root.querySelector('.sky'),p=canvas.getContext('2d')
  const reduce=matchMedia('(prefers-reduced-motion: reduce)')
  const glints=Array.from({length:395},()=>[rand()-.5,rand(),rand()*6.28,rand()])
  const stars=Array.from({length:65},()=>[rand(),rand()*.32,rand()*6.28])
  const flies=Array.from({length:34},()=>[rand(),.55+rand()*.34,rand()*6.28])
  let visible=false,timer,altitude=64,effects=3
  function paint(){
    clearTimeout(timer)
    if(!visible||document.hidden)return
    const t=reduce.matches?0:performance.now()/1000
    const w=canvas.width,h=canvas.height, r=Math.round(w*.045)
    const y=.419-.0012*altitude-.000065*Math.max(0,altitude-64)**2
    // The short panorama crops the upper sky. Keep the moon inside the crop.
    const mx=Math.round(w*.85),my=Math.round(h*(horizon?y:.33+(y-.29)*.62))
    p.clearRect(0,0,w,h)
    p.imageSmoothingEnabled=false
    p.shadowColor='#ffbf9b'
    p.shadowBlur=r*.9
    p.drawImage(moon,mx-r,my-r,r*2,r*2)
    p.shadowBlur=0
    if(effects&2){
      p.save()
      p.translate(.737*w,h*.62)
      p.scale(1,2.4)
      const glow=p.createRadialGradient(0,0,0,0,0,r*1.6)
      glow.addColorStop(0,'#ffb38688')
      glow.addColorStop(1,'#ff895500')
      p.fillStyle=glow
      p.fillRect(-2*r,0,r*4,r*2)
      p.restore()
    }
    if(effects&2)for(const [x,y,a,l] of glints){
      const f=Math.sin(2*t+a)
      const center=1-Math.abs(x)*2
      p.fillStyle=center>.66?'#fff5cd':center>.33?'#ffcd92':'#ffb097'
      p.globalAlpha=(.84+.16*f)*(1-y)*(.25+.75*center)*(.65+l*.35)
      const dx=x*r*(1.4+y*2.6)+f*1.6
      p.fillRect(Math.round(.737*w+dx-l*5),Math.round(h*(.619+y*y*.32)),1+Math.round(l*10),l>.78?2:1)
    }
    for(const [x,y,a] of stars){
      if(y<.103||x>.31&&x<.69&&y>.148)continue
      const f=Math.sin(t*1.3+a)
      p.globalAlpha=.5+.4*f
      p.fillStyle='#eee3ff'
      const X=Math.round(x*w),Y=Math.round(y*h)
      p.fillRect(X,Y,1,1)
      if(f>.94){p.fillRect(X-1,Y,3,1);p.fillRect(X,Y-1,1,3)}
    }
    if(effects&1)for(const [x,y,a] of flies){
      p.fillStyle='#ffdf86'
      p.globalAlpha=.6+.4*Math.sin(a+2*t)
      const X=Math.round(x*w+Math.sin(t*.44+a)*4),Y=Math.round(y*h+Math.sin(t*.7+a)*3)
      p.fillRect(X,Y,1,1)
      p.globalAlpha*=.15
      p.fillRect(X-1,Y-1,3,3)
    }
    p.globalAlpha=1
    if(!reduce.matches)timer=setTimeout(paint,65)
  }
  const resize=new ResizeObserver(([entry])=>{
    const {width,height}=entry.contentRect
    if(!width||!height)return
    canvas.width=Math.max(300,Math.round(width/2))
    canvas.height=Math.round(canvas.width*height/width)||1
    paint()
  })
  const observer=new IntersectionObserver(([entry])=>{visible=entry.isIntersecting;paint()})
  observer.observe(root);resize.observe(canvas)
  reduce.addEventListener('change',paint)
  document.addEventListener('visibilitychange',paint)
  return {
    update(state){
      if(Number.isFinite(state.moon)){
        altitude=state.moon
        cabins.forEach(c=>c.light(state.lit))
      }
      if(Number.isInteger(state.effects))effects=state.effects
      paint()
    },
    close(){
      visible=false
      clearTimeout(timer)
      resize.disconnect();observer.disconnect()
      reduce.removeEventListener('change',paint)
      document.removeEventListener('visibilitychange',paint)
      cabins.forEach(c=>c.close())
    }
  }
}
