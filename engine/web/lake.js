// Studio owns the controls. This illustration only receives light, position and tint.
function random(seed) {
  return () => (seed = (Math.imul(seed,1664525)+1013904223)>>>0)/4294967296
}

function fit(canvas,w,h){
  if(canvas.width!==w)canvas.width=w
  if(canvas.height!==h)canvas.height=h
}

function palette(hex){
  const rgb=hex.match(/../g).map(c=>parseInt(c,16))
  const peak=Math.max(...rgb)
  const channels=peak<170?rgb.map(c=>c+(170-peak)*(.45+.55*c/(peak||1))):rgb
  return (gain,white=0,alpha=1)=>'rgba('+channels.map(c=>Math.round(c*gain+white)).join(',')+','+alpha+')'
}

// A fixed plate of turbulent lunar relief. Use the same grain at every accent.
let relief
function plate(){
  if(relief)return relief
  const rand=random(132)
  relief=document.createElement('canvas')
  fit(relief,768,768)
  const p=relief.getContext('2d')
  p.fillStyle='#777'
  p.fillRect(0,0,768,768)
  const cells=document.createElement('canvas')
  p.imageSmoothingQuality='high'
  for(const size of [6,14,30,64,126,256,512,768]){
    fit(cells,size,size)
    const q=cells.getContext('2d')
    const layer=q.createImageData(size,size)
    for(let i=0;i<layer.data.length;i+=4){
      const value=rand()*255
      layer.data[i]=layer.data[i+1]=layer.data[i+2]=value
      layer.data[i+3]=255
    }
    q.putImageData(layer,0,0)
    p.globalAlpha=size===768?.24:.27
    p.drawImage(cells,0,0,768,768)
  }
  p.globalAlpha=1
  for(let i=0;i<1800;i++){
    const x=rand()*2-1,y=rand()*2-1,z=Math.sqrt(1-x*x-y*y)
    if(!z)continue
    const radius=.45+rand()**7*11
    p.save()
    p.translate(384+x*384,384+y*384)
    p.rotate(Math.atan2(y,x))
    p.scale(z,1)
    p.fillStyle='#10101040'
    p.beginPath()
    p.arc(0,0,radius,0,Math.PI*2)
    p.fill()
    p.strokeStyle='#ffffff6b'
    p.lineWidth=.85
    p.beginPath()
    const angle=Math.atan2(y,x)+.68
    p.arc(0,0,radius,-angle-.96,-angle+.96)
    p.stroke()
    p.restore()
  }
  return relief
}

function disc(canvas,size,color,lit){
  fit(canvas,size,size)
  const p=canvas.getContext('2d')
  p.save()
  const r=size/2
  p.scale(r,r)
  p.translate(1,1)
  p.beginPath()
  p.arc(0,0,1,0,2*Math.PI)
  p.clip()
  const shade=p.createRadialGradient(-.36,.34,0,-.36,.34,1.52)
  for(const [t,gain,white] of [[0,.01,4],[.44,.05,5],[.57,.14,3],[.66,.53,1],[.75,.97,0],[.9,1.2,12],[1,1.45,69]]){
    shade.addColorStop(t,color(gain,white))
  }
  p.fillStyle=shade
  p.fillRect(-1,-1,2,2)
  p.globalCompositeOperation='overlay'
  p.drawImage(plate(),-1,-1,2,2)
  p.drawImage(plate(),-1,-1,2,2)
  p.globalCompositeOperation='source-over'
  const rim=p.createRadialGradient(0,0,.81,0,0,1)
  rim.addColorStop(0,color(.9,10,0))
  rim.addColorStop(.85,color(1,10,lit?.15:0))
  rim.addColorStop(1,color(1,50,lit?.88:.06))
  p.fillStyle=rim
  p.fillRect(-1,-1,2,2)
  if(lit){
    const edge=p.createLinearGradient(-.7,.7,.7,-.7)
    edge.addColorStop(0,color(.65,0,.12))
    edge.addColorStop(.7,color(1,64,.55))
    edge.addColorStop(1,color(.65,207))
    p.strokeStyle=edge
    p.lineWidth=7/size
    p.stroke()
  }
  p.restore()
}

// Each fold is a family of long warp threads. Their spacing tightens where
// the fabric turns away from the light. Composite once, then slide the moon behind it.
function silk(canvas,w,h,color,hero,mobile,reflection){
  fit(canvas,w,h)
  const p=canvas.getContext('2d'),rand=random(17)
  p.clearRect(0,0,w,h)
  const top=mobile?.66:hero?.64:.63
  const start=hero&&!mobile?.29:0
  const width=w*(1-start)
  const paths=[
    [.24,.31,-.27,.065,-.25],
    [.07,-.04,.24,-.09,-.13],
    [.18,.04,.22,-.13,.11],
    [.35,.05,.31,.06,-.035]
  ]
  p.save()
  p.translate(start*w,top*h)
  for(const [index,[a,b,c,d,e]] of paths.entries()){
    const depth=index===0?.73:.45
    const steps=Math.ceil(depth*h)
    const crest=index%2?.43:.57
    const light=p.createLinearGradient(0,0,width,0)
    light.addColorStop(0,color(.1,6,0))
    light.addColorStop(.16,color(.22,13,.44))
    light.addColorStop(crest-.1,color(.45,11,.81))
    light.addColorStop(crest,color(.97,64))
    light.addColorStop(crest+.15,color(.59,20,.75))
    light.addColorStop(1,color(.92,27,.87))
    function curve(t){
      p.beginPath()
      p.moveTo(0,h*(a+t))
      p.bezierCurveTo(width*.24,h*(b+t*.52),width*.43,h*(c+t*1.38),width*.67,h*(d+t*.61))
      p.bezierCurveTo(width*.79,h*(d+(d-c)*.5+t*.22),width*.9,h*(e+t*1.22),width,h*(e+t*.76))
    }
    curve(0)
    p.lineTo(width,h)
    p.lineTo(0,h)
    p.fillStyle='#060607'
    p.fill()
    p.strokeStyle=light
    for(let i=0;i<steps;i++){
      const t=depth*i/steps
      const peak=(x,s)=>Math.exp(-Math.abs(t-x)*s)
      const shine=.64*peak(.012,64)+.28*peak(.058,49)+.092*peak(.18,22)
      p.globalAlpha=(reflection?1:.15)*(i===0?1:shine*(.5+rand()*.65))
      p.lineWidth=i===0?1.25:1.75
      curve(t)
      p.stroke()
    }
    p.globalAlpha=1
  }
  p.restore()
  const fade=p.createLinearGradient(0,top*h,0,h)
  fade.addColorStop(0,'#06060700')
  fade.addColorStop(1,'#060607')
  p.fillStyle=fade
  p.fillRect(0,top*h,w,h)
}

function backdrop(p,w,h,{tint,moon,lit,effects},layout,cache){
  const {hero,mobile,footer}=layout
  const color=palette(tint)
  const r=mobile?Math.min(w*.365,h*.34):hero?Math.min(w*.222,h*.332):h*.31
  const mx=w*(hero&&!mobile?.738:.5)
  const my=h*((footer?.64:mobile?.52:hero?.46:.49)+(64-moon)*(footer?.00075:.00345))
  const size=Math.ceil(2*r)
  const key=[size,tint,lit].join('/')
  if(cache.key!==key){
    disc(cache.moon,size,color,lit)
    cache.key=key
  }
  const silkKey=[w,h,tint,mobile,effects&2].join('/')
  if(cache.silkKey!==silkKey){
    silk(cache.silk,w,h,color,hero,mobile,effects&2)
    cache.silkKey=silkKey
  }
  p.fillStyle='#060607'
  p.fillRect(0,0,w,h)
  if(lit){
    const glow=p.createRadialGradient(mx,my,r*.95,mx,my,r*1.85)
    for(const [t,gain] of [[0,.54],[.075,.23],[.3,.085],[1,0]])glow.addColorStop(t,color(.96,0,gain))
    p.fillStyle=glow
    p.fillRect(0,0,w,h)
  }
  const rand=random(11)
  for(let i=0; i<138 && (effects&1); i++){
    const x=rand(),y=rand()*.67,s=rand()
    if(hero&&!mobile&&x<.49)continue
    p.fillStyle=color(.05,214,.17+.5*s)
    p.beginPath()
    p.arc(x*w,y*h,(.35+.65*s)*Math.min(1.75,h/660),0,Math.PI*2)
    p.fill()
  }
  p.globalAlpha=lit?1:.73
  p.drawImage(cache.moon,mx-r,my-r,2*r,2*r)
  p.globalAlpha=1
  p.drawImage(cache.silk,0,0)
}
export function landscape(root,tint){
  const cache={moon:document.createElement('canvas'),silk:document.createElement('canvas')}
  const scene=root.querySelector('.scene'),sky=root.querySelector('.sky')
  const reduce=matchMedia('(prefers-reduced-motion: reduce)')
  const hero=root.matches('.panorama'),footer=root.matches('.horizon')
  const state={moon:64,lit:true,effects:3,tint}
  const rand=random(42)
  const lights=Array.from({length:12},()=>[rand(),.05+rand()*.42,rand()*6.28])
  let visible=false,timer,frame
  function animate(){
    clearTimeout(timer)
    const w=sky.width,h=sky.height,p=sky.getContext('2d')
    p.clearRect(0,0,w,h)
    if(!visible||document.hidden||!(state.effects&1))return
    const t=reduce.matches?0:performance.now()/1000
    p.fillStyle='#ffe9b7'
    for(const [x,y,a] of lights){
      p.globalAlpha=.64+.34*Math.sin(a+2*t)
      const X=(hero&&w>700?.45+.55*x:x)*w+Math.sin(t*.44+a)*4,Y=y*h+Math.sin(t*.7+a)*3
      p.beginPath()
      p.arc(X,Y,.8,0,2*Math.PI)
      p.fill()
    }
    if(!reduce.matches)timer=setTimeout(animate,80)
  }
  function draw(){
    frame=null
    if(!visible||document.hidden)return
    const {width,height}=root.getBoundingClientRect()
    if(!width||!height)return
    const scale=Math.min(devicePixelRatio,2400/width,1600/height)
    fit(scene,Math.round(width*scale),Math.round(height*scale))
    fit(sky,Math.round(width),Math.round(height))
    backdrop(scene.getContext('2d'),scene.width,scene.height,state,{hero,footer,mobile:hero&&width<=700},cache)
    animate()
  }
  function request(){
    if(!frame&&visible&&!document.hidden)frame=requestAnimationFrame(draw)
  }
  const resize=new ResizeObserver(request)
  const observer=new IntersectionObserver(([entry])=>{
    visible=entry.isIntersecting
    if(visible)request()
    else{
      clearTimeout(timer)
      // Release the two backing stores while this landscape is offscreen.
      cache.key=''
      cache.silkKey=''
      cache.moon.width=cache.silk.width=0
    }
  })
  observer.observe(root);resize.observe(root)
  reduce.addEventListener('change',animate)
  document.addEventListener('visibilitychange',request)
  return {
    update(data){
      let repaint=false
      for(const key of ['tint','moon','lit','effects']){
        if(data[key]!==undefined&&data[key]!==state[key]){
          state[key]=data[key];repaint=true
        }
      }
      if(repaint)request()
    },
    close(){
      visible=false
      clearTimeout(timer)
      cancelAnimationFrame(frame)
      resize.disconnect();observer.disconnect()
      reduce.removeEventListener('change',animate)
      document.removeEventListener('visibilitychange',request)
    }
  }
}
