// The project of a new thread: their marks side by side, the one in the middle is chosen. The current one starts there,
// with the latest used on both sides. Its name below opens the whole list, for who has many.
const STEP=84
PROJECTS._=['no project',0]
const WHERE=['The project’s folder','Its own worktree'],where=()=>route.where||WHERE[+(val('Where it works','')==='Its own worktree')]
function reelOrder(first){
 const last=p=>Math.max(0,...inProject(p).map(t=>t.at)),rest=Object.keys(PROJECTS).filter(p=>p!==first&&p!=='_').sort((a,b)=>last(b)-last(a))
 return rest.reduce((l,p,i)=>i%2?[p,...l]:[...l,p],[first])
}
const reel=()=>`<div class="reel" role="radiogroup" aria-label="Project">${join(route.order??=reelOrder(route.project),p=>`<button type="button" role="radio" data-act="reel:${p}" aria-checked="${p===route.project}" aria-label="${PROJECTS[p][0]}">${logo(p)}</button>`)}</div>
 <h1>What should we build in</h1>${btn('chooseProject',PROJECTS[route.project][0]+'?'+icon('chevron-down'),'which')}${route.project==='_'?'':btn('where',icon(where()===WHERE[0]?'folder':'git-fork')+where(),'where','Where it works: '+where())}`
function turnReel(){
 const e=$('.reel')
 if(!e)return
 const at=e.scrollLeft/STEP,p=route.order[Math.max(0,Math.min(route.order.length-1,Math.round(at)))]
 Array.from(e.children).forEach((b,i)=>{
  const far=Math.min(1,Math.abs(i-at))
  b.style.setProperty('--near',1-far);b.setAttribute('aria-checked',b.dataset.act==='reel:'+p)
 })
 if(p!==route.project){
  route.project=p
  const name=$('.which');name.firstChild.textContent=PROJECTS[p][0]+'?'
  if(!still.matches)name.animate([{opacity:.2,transform:'translateY(4px)'},{opacity:1,transform:'none'}],{duration:160,easing:'cubic-bezier(.2,0,0,1)'})
 }
}
function setReel(){
 const e=$('.reel')
 if(!e?.offsetWidth)return // hidden with very large text: the name alone chooses
 e.scrollLeft=route.order.indexOf(route.project)*STEP
 turnReel()
 e.addEventListener('scroll',turnReel,{passive:true})
 // A mouse drags it as a finger does.
 e.addEventListener('pointerdown',d=>{
  if(d.pointerType!=='mouse')return
  const from=e.scrollLeft,x=d.clientX
  const move=m=>{if(Math.abs(m.clientX-x)>6){suppress=true;e.style.scrollSnapType='none';e.scrollLeft=from-(m.clientX-x)}}
  addEventListener('pointermove',move)
  addEventListener('pointerup',()=>{
   removeEventListener('pointermove',move)
   if(e.style.scrollSnapType)rollTo(route.project)
  },{once:true})
 })
}
function rollTo(p){
 const e=$('.reel')
 e.scrollTo({left:route.order.indexOf(p)*STEP,behavior:still.matches?'auto':'smooth'})
 setTimeout(()=>e.style.scrollSnapType='',320)
}
