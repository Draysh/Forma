// A small, integer-grid landscape for the two page banners. Cache the scenery,
// then only animate the stars, water, fireflies and tail while in view.
const clamp = t => Math.max(0, Math.min(1, t))
const ease = t => clamp(t)**2 * (3 - 2*clamp(t))
const mix = (a,b,t) => a.map((n,i)=>Math.round(n+(b[i]-n)*clamp(t)))
const rgb = a => 'rgb('+a.join(',')+')'
function random(seed) {
  return () => ((seed = (Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
}
function scene(canvas, footer) {
  const box=canvas.getBoundingClientRect()
  const mobile=!footer && box.width<740
  const factor=mobile?2:box.width>1750?4:3
  const w=canvas.width=Math.ceil(box.width/factor), h=canvas.height=Math.ceil(box.height/factor)
  const dst=canvas.getContext('2d',{alpha:false}), base=document.createElement('canvas')
  base.width=w; base.height=h
  const bg=base.getContext('2d',{alpha:false})
  const rand=random(743), pick=n=>Math.floor(rand()*n)
  const fog=[10,10,14], night='#0a0a0e'
  const mx=Math.floor(w*(footer?.33:mobile?.62:.726))
  const level=Math.floor(h*(mobile?.80:footer?.66:.69))
  const my=level-Math.round(Math.min(w*.186,footer?h*.36:mobile?h*.216:h*.31))
  const moon=Math.max(9,Math.round(Math.min(w*.073,h*(mobile?.064:footer?.104:.105))))
  const stars=[],water=[],bugs=[]
  const rect=(x,y,width,height,color,c=bg)=>{
    c.fillStyle=color;c.fillRect(Math.floor(x),Math.floor(y),Math.floor(width),Math.floor(height))
  }
  const dot=(x,y,color,c=bg)=>rect(x,y,1,1,color,c)
  function circle(x,y,r,col){
    for(let i=-r;i<=r;i++){
      const n=Math.floor(Math.sqrt(r*r-i*i+.2*r))
      rect(x-n,y+i,n*2+1,1,col)
    }
  }
  const sky=[[0,fog],[.22,[20,20,46]],[.44,[48,45,103]],[.62,[98,86,174]],[.77,[178,129,192]],[.92,[250,166,163]],[1,[255,196,161]]]
  const top=mobile?my-(level-my)*1.94:0
  for(let y=0;y<level;y++){
    const a=clamp((y-top)/(level-top))
    const i=sky.findIndex(([end],i)=>i&&end>=a), [from,c]=sky[i-1],[to,d]=sky[i]
    const row=mix(c,d,(a-from)/(to-from))
    for(let x=0;x<w;x++){
      const z=((x-mx)/(moon*2.7))**2+((y-my)/(moon*2.4))**2
      const glow=Math.exp(-z)*.27+Math.exp(-z*3)*.33
      const shade=(rand()-.5)*3+(x%2===y%2?1:-1)
      dot(x,y,rgb(mix(row,[255,213,181],glow).map(n=>Math.max(0,n+Math.round(shade)))))
    }
  }
  for(let n=0;n<w*h/165;n++){
    const x=pick(w),y=pick(my+moon)
    if((x-mx)**2+(y-my)**2<(moon+4)**2)continue
    bg.globalAlpha=.12+rand()*.383
    dot(x,y,pick(2)?'#ecd8ff':'#b8bdff')
    if(pick(7)===0)stars.push([x,y,rand()*6,pick(12)===0])
  }
  bg.globalAlpha=1
  // Small lunar seas and a bright rim, all clipped to a true pixel circle.
  circle(mx,my,moon,'#fff6d8')
  for(let n=0;n<65;n++){
    const x=pick(2*moon)-moon,y=pick(2*moon)-moon
    const radius=pick(4)
    if(Math.hypot(x,y)+radius<moon-.5 && x-y*0.4<moon*.55){
      bg.globalAlpha=.17+rand()*.32
      circle(mx+x,my+y,radius,'#f8d3ad')
    }
  }
  bg.globalAlpha=1
  // Thin, wind-stretched cloud banks.
  function cloud(x,y,length,size){
    for(let i=0;i<length;i++){
      const p=i/length
      const depth=Math.floor((.7+Math.sin(p*15)*.27+Math.sin(p*40)*.1)*size*Math.sin(Math.PI*p)**.7)
      if(!depth)continue
      const j=y-depth+Math.floor(p*2)
      rect(x+i,j,1,depth,'#64539f')
      rect(x+i,j+depth*.52,1,Math.ceil(depth*.46),'#a16daf')
      if(depth<2||pick(6))dot(x+i,j+depth-1,'#e994ac')
    }
    for(let i=0;i<10;i++)rect(x+pick(length)-8,y+pick(4),2+pick(14),1,pick(2)?'#ffb6b2':'#d484ac')
  }
  for(let i=0;i<26;i++){
    bg.globalAlpha=.22+rand()*.45
    const y=level-Math.floor((level-my)*(.18+rand()*.64))
    const x=pick(w)-33,len=16+pick(62),height=2+pick(9)
    if(x>mx+moon || x+len<mx-moon || y-height>my+moon*.75)cloud(x,y,len,height)
  }
  bg.globalAlpha=.72
  cloud(mx+moon*.52,my+moon*.82,Math.floor(moon*3.4),3)
  bg.globalAlpha=1
  const pine=(x,y,n,col)=>{
    rect(x,y-n,1,n,col)
    for(let j=2;j<n*.94;j++){
      const b=Math.floor((.11+.078*((j%5)/5))*j+rand()*1.1)
      rect(x-b,y-n+j,2*b+1,1,col)
      if(j%3===0){dot(x-b-1,y-n+j+1,col);dot(x+b+1,y-n+j+1,col)}
    }
  }
  // Each ridge has a different silhouette, with light catching the western faces.
  for(let layer=0;layer<4;layer++){
    const col=['#875c9c','#5a458a','#352e68','#201d45'][layer]
    const light=['#cb81a2','#955f9d','#584787','#322e5f'][layer]
    let noise=0,previous=level
    for(let x=0;x<w;x++){
      noise=noise*.91+rand()*1.45-.725
      const dx=(x-mx)/moon
      const slope=Math.min(1,Math.abs(dx)/5.5)
      const wave=Math.sin(dx*1.72+layer*2.35)+.44*Math.sin(dx*4.25+layer*4.9)+.25*Math.cos(dx*8+layer)
      const high=moon*((.78-layer*.21)+slope*(.92+Math.cos(dx*1.27+layer*1.73)*.57)+wave*.25)
      const y=Math.min(level-1,Math.round(level-high+noise))
      rect(x,y,1,level-y,col)
      if(layer<3&&y<previous)rect(x,y,1,1+pick(3),light)
      if(layer===3&&pick(3))pine(x,y+3,pick(7)+3,col)
      previous=y
    }
  }
  // Shallow, broken reflections under a few lights on the far shore.
  for(let i=0;i<22;i++){
    const x=mx-moon*3+pick(moon*6)
    if(Math.abs(x-mx)>moon)dot(x,level-2-pick(2),'#ffbc99')
  }
  for(let y=level;y<h;y++){
    const t=(y-level)/(h-level)
    bg.globalAlpha=1
    rect(0,y,w,1,rgb(mix([81,67,134],[22,21,52],Math.sqrt(t))))
    for(let i=0;i<w/6;i++){
      const x=pick(w),sw=1+pick(5+t*10),dx=(x-mx)/moon
      const f=clamp(1.3-Math.abs(dx)*.8)*(1-t*.55)
      bg.globalAlpha=.12+rand()*.38
      rect(x,y,sw,1,pick(3)?rgb(mix([55,47,105],[208,124,165],f)):'#251e53')
    }
    for(let n=0;n<5;n++){
      const x=mx+(rand()-.5)*(1.7+t*2)*moon
      const len=1+pick(moon*.48)
      bg.globalAlpha=rand()*(1-t)*.72
      rect(x,y,len,1,'#ffc399')
      if(n===0||n===1)water.push([x,y,len,rand()*6])
    }
  }
  bg.globalAlpha=1
  // Shallow banks taper toward the lake. Break up the reflection on each
  // side with little horizontal runs rather than a vertical cut at the tip.
  function bank(side,limit,depth,height,color){
    for(let i=0;i<limit;i++){
      const t=1-i/limit, x=side===1?i:w-1-i
      const floor=level+Math.floor(depth+t*7+Math.sin(i*.14)*1.1)
      const n=Math.floor((Math.sin(t*9)*3+Math.sin(t*30)*1.8+height*t+3)*ease(t*7))
      rect(x,floor-n,1,n+1,color)
      if(!pick(3))pine(x,floor-n,Math.floor((4+pick(12))*ease(t*6)),color)
      if(pick(4)===1)rect(x-pick(3),floor+pick(4),2+pick(6),1,color)
    }
  }
  bank(1,mx-moon*1.6,2,27,'#171733')
  bank(-1,w-mx-moon*1.8,5,21,'#171733')
  bank(1,mx-moon*2.7,9,25,'#101026')
  const near=mx-moon*(mobile?1.9:footer?3.5:2.55)
  for(let x=0;x<near;x++){
    const t=1-x/near
    const floor=level+Math.floor((h-level+4)-Math.pow(t,.75)*(h-level)*1.5+Math.sin(t*27)*3+rand()*1.7)
    rect(x,floor,1,h-floor,night)
    if(pick(4)===0)pine(x,floor+1,Math.floor((9+pick(50))*ease(t*4)),night)
    if(pick(5)===0)rect(x,floor,5+pick(6),1,night)
  }
  // Foreground, a lookout with wildflowers and a small companion.
  const ledge=mobile?level+Math.floor(moon*1.8):Math.floor(level+(h-level)*.53)
  const catX=mobile?Math.min(w-29,mx+moon*1.9):Math.min(w-36,mx+Math.round(w*(footer?.28:.119)))
  const edge=Math.round(catX-24)
  for(let x=edge;x<w;x++){
    const d=x-edge
    const y=ledge+(d<6?Math.floor((6-d)*.75):d<36?0:Math.round(Math.sin(d*.18)*2-0.09*(d-38)))
    rect(x,y,1,h-y,night)
    rect(x,y,1,pick(4)+1,'#302652')
    if(pick(4))dot(x,y,'#8364a1')
    if(!pick(4))rect(x,y+3,1,1+pick(6),'#1c1b33')
    if(d>35||d<14){
      const size=pick(6)
      rect(x,y-size,1,size,'#322b57')
      if(pick(5)===0){dot(x,y-size-1,pick(2)?'#d5acfc':'#e184b0');dot(x-1,y-size,'#9565ac')}
      if(pick(7)===1)bugs.push([x,y-size-pick(19),rand()*6])
    }
  }
  for(let i=0;i<Math.floor((w-catX)*.27);i++){
    const x=Math.floor(w-rand()*Math.max(1,w-catX-30))
    pine(x,ledge,15+pick(18)+Math.round((x-catX-30)*.31),night)
  }
  for(let i=0;i<8;i++)pine(w-1-pick(22),ledge,Math.round(h*.19)+pick(h*.32),night)
  if(footer){
    // A lit little boathouse at the end of the journey.
    const bx=Math.min(w-28,Math.round(catX)+32),by=ledge-2
    rect(bx-14,by-17,28,21,night)
    rect(bx+7,by-30,4,10,night)
    for(let j=0;j<15;j++){
      rect(bx-j-2,by-30+j,5+2*j,1,night)
      rect(bx-j-2,by-30+j,3,1,'#b8809e')
    }
    for(const x of [-10,3])for(let i=0;i<2;i++)for(let j=0;j<2;j++)
      rect(bx+x+i*4,by-14+j*5,3,4,j?'#ffb17a':'#ffe6ad')
    rect(bx-2,by-21,5,3,'#ffb17a')
  }
  // Hand-pixelled cat looking across the water. Each ear is three steps.
  const coat=['#978bd2','#c9bcf5','#fff5e0','#f4e3e3','#574785']
  const rows=[
    ' 3       3 ',' 33     33 ',' 343333334 ',' 344444441 ','34444444441','34444444441',
    ' 444444441 ','  3444441  ','  5555555  ','  3444441  ',' 344444441 ',' 344444441 ',
    ' 344444441 ','34444444441','34444444441',' 211111112 ']
  const cx=Math.floor(catX),cy=ledge-rows.length
  rows.forEach((s,j)=>[...s].forEach((a,i)=>{if(+a)dot(cx+i-5,cy+j,coat[a-1])}))
  rect(cx-5,cy+8,9,1,'#e99193');rect(cx-8,cy+9,4,1,'#ffc09e');rect(cx-10,cy+10,3,1,'#ec8d91')
  // Leave quiet space behind the type, with the brightest stars peeking through.
  const data=bg.getImageData(0,0,w,h), pix=data.data
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    const t=mobile?ease((y-top)/((level-top)*.72)):ease((x/w-.255)/.31)
    const f=(footer?1:t)*ease((y-(footer?0:15))/(h*(footer?.32:.25)))*ease((h-1-y)/(h*.115))
    const k=4*(y*w+x)
    for(let j=0;j<3;j++)pix[k+j]=fog[j]+(pix[k+j]-fog[j])*f
  }
  bg.putImageData(data,0,0)
  return time=>{
    dst.drawImage(base,0,0)
    for(const [x,y,a,big] of stars){
      const v=.5+.5*Math.sin(time*1.4+a)
      dst.globalAlpha=(.15+v*.78)*(y<h*.15?.08:x<mx*.67?.27:1)
      if(big&&v>.68){
        rect(x-1,y,3,1,'#dad1ff',dst);rect(x,y-1,1,3,'#dad1ff',dst)
      }
      dot(x,y,'#fff9e2',dst)
    }
    for(const [x,y,len,a] of water){
      const t=(y-level)/(h-level)
      dst.globalAlpha=(.5+.45*Math.sin(time*2.3+a))*(1-t)**1.4
      rect(x+Math.sin(a+time)*2,y,len,1,'#fff7ca',dst)
    }
    for(const [x,y,a] of bugs){
      if(footer&&x<cx+53)continue
      dst.globalAlpha=.55+.45*Math.sin(a+time*2)
      dot(x+Math.sin(time+a)*2,y+Math.cos(time*.7+a)*3,'#ffdea2',dst)
    }
    dst.globalAlpha=1
    for(let i=0;i<13;i++){
      const y=ledge-2+(i<6?0:Math.round(Math.sin((i-6)*.45+time*2)*(i-5)*.24))
      rect(cx+3+i,y,1,2,i>9?coat[1]:coat[3],dst)
    }
    const progress=(time+4)%11
    if(progress<1&&!footer){
      for(let j=0;j<16;j++){
        dst.globalAlpha=(1-j/16)**2*Math.sin(progress*Math.PI)
        dot(mx-39-progress*66+j,my-40+progress*28-j*.42,'#fff5ef',dst)
      }
      dst.globalAlpha=1
    }
  }
}
export function landscape(canvas,footer=false){
  let timer,paint,visible=false
  const reduce=matchMedia('(prefers-reduced-motion: reduce)')
  function schedule(){
    clearInterval(timer)
    if(!visible||document.hidden)return
    if(!paint)paint=scene(canvas,footer)
    paint(0)
    if(!reduce.matches)timer=setInterval(()=>paint(performance.now()/1000),1000/12)
  }
  const size=new ResizeObserver(()=>{paint=null;schedule()})
  const observer=new IntersectionObserver(([entry])=>{visible=entry.isIntersecting;schedule()})
  size.observe(canvas);observer.observe(canvas)
  document.addEventListener('visibilitychange',schedule)
  reduce.addEventListener('change',schedule)
  return ()=>{
    clearInterval(timer);size.disconnect();observer.disconnect()
    document.removeEventListener('visibilitychange',schedule);reduce.removeEventListener('change',schedule)
  }
}
