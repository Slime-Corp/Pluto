// The Library: what an agent can draw, then what was drawn. A kind opens its empty sheets and one sentence to complete.
const {kinds,art,sizes,called}=MAKE
// The owner's order on the phone for the first five, then from the most to the least likely in a hand.
const FIRST=['image','document','sheets','slides','prototype','mobile','website','poster','icon','diagram','motion','dashboard','email','desktop','three','hud','scene']
const KINDS=[...kinds].sort((a,b)=>FIRST.indexOf(a.id)-FIRST.indexOf(b.id))
const SHOW=[['all','All'],['design','Designs'],['page','Pages'],['doc','Documents']]
const LOOKS=['its own look','the look of Pluto','the look of uwui','the look of Opium'],MANY=['one direction','three directions']
const FORMS={wide:'wide',square:'square',tall:'page'}
// A picture is asked of a model like any other, with its effort; its maker's own tool then draws it.
const FOUR=['Low','Medium','High','Extra High'],THREE=FOUR.slice(0,3)
const MAKERS=[['GPT Image','openai','Codex',{'GPT-6.3 Astra':FOUR,'GPT-6.2 Sol':FOUR,'GPT-6 Luna':FOUR}],['Nano Banana','provider-gemini','Antigravity',{'Gemini Helium':FOUR,'Gemini Neon':FOUR,'Gemini Carbon':THREE,'Gemini Hydrogen':FOUR}],['Grok Imagine','provider-grok','Grok Build',{'Grok 4.7':FOUR,'Grok 4.6':FOUR}]]
const maker=()=>MAKERS.find(m=>m[0]===val('Draw images with',MAKERS[0][0])),drawModel={}
const drawer=()=>drawModel[maker()[0]]||Object.keys(maker()[3])[0]
const drawing=()=>route.id==='make-image'||route.page==='piece'&&piece()?.drawing?.k.id==='image'
const chosen={look:LOOKS[0],many:MANY[0],form:'wide'}
const piece=()=>ARTS.find(a=>a.id===route.id)
const sheetOf=ref=>`<div class="pg" data-page="${ref}"></div>`
const directionOf=a=>a.dirs?route.dir||a.kept||a.dirs[0][0]:a.id
const newest=a=>`${a.dirs?a.kept||a.dirs[0][0]:a.id}@${a.vs.length}`
function mountPages(){
 for(const el of all('[data-page]')){
  const [css,html,run]=PAGES(el.dataset.page),root=el.attachShadow({mode:'open'})
  root.innerHTML=`<style>${css}</style>${html}`
  run?.(root)
 }
}
const keptAs=a=>a.drawing?`<small>${mark('works')}Drawing</small>`:`<small><span class="clip">${a.kind}</span><time>${age(a)}</time></small>`
const tile=a=>btn('piece:'+a.id,`<span class="thumb${a.drawing?' empty':''}" aria-hidden="true" inert>${a.drawing?art(a.drawing.k):sheetOf(newest(a))}</span><b class="clip">${esc(a.title)}</b>${keptAs(a)}`,'keptpage',a.title+', '+(a.drawing?'drawing':a.kind))
const artRow=a=>btn('piece:'+a.id,icon(a.icon)+`<div class="grow"><b>${esc(a.title)}</b><span>${a.drawing?'Drawing':a.kind}</span></div><time>${age(a)}</time>`,'entry'+(a.id===route.id?' selected':''))
function library(){
 const show=route.filter||'all',list=ARTS.filter(a=>show==='all'||a.is===show)
 const make=join(KINDS,k=>btn('make:'+k.id,`<i>${art(k)}</i><span>${k.name}</span>`,'kind'))
 return `<header>${sideButton()}<h1>Library</h1>${counter()}</header><main class="library"><section class="make"><header><h2>Make something new</h2><button type="button" data-act="allkinds" aria-expanded="${!!route.all}">${route.all?'One row':'All '+KINDS.length}${icon(route.all?'chevron-up':'chevron-down')}</button></header><div class="${route.all?'everykind':'kinds'}">${make}</div></section><div class="tabs">${join(SHOW,([k,name])=>tabBtn('filter:'+k,name,k===show))}${ib('search','search','Find in the Library')}</div><div class="keptpages">${join(list,tile)}</div></main>`
}
// One page, whole. What is written under it goes to the chat or the thread that made it.
function piecePage(){
 const a=piece(),bar=`<header>${sideButton()}${back()}<div class="grow"><strong class="clip">${esc(a.title)}</strong><small><span class="clip">${a.kind}</span></small></div>`
 if(a.drawing)return `${bar}${counter()}</header><main class="drawing">${join(sent[a.id].slice(0,1),spoken)}${stand(a.drawing.k,a.drawing.n)}<p class="calm" role="status">${mark('works')}${a.line}</p>${join(sent[a.id].slice(1),spoken)}</main>${composer()}`
 const d=directionOf(a),v=route.version||a.vs.length
 const dirs=a.dirs?`<div class="dirs">${join(a.dirs,([id,name])=>btn('dir:'+id,name+(a.kept===id?icon('check'):''),d===id?'selected':''))}${a.kept===d?'':btn('keep:'+d,'Keep','keepit','Keep this direction')}</div>`:''
 const old=v===a.vs.length?'':`<div class="older"><span class="grow">Version ${v}, ${a.vs[v-1][0].toLowerCase()}</span>${btn('restore:'+v,'Restore','keepit')}</div>`
 return `${bar}${ib('about','ellipsis','Versions and more')}</header>${dirs}${old}<main class="leaf"><div>${sheetOf(d+'@'+v)}</div></main>${composer()}`
}
function about(){
 const a=piece(),v=route.version||a.vs.length,from=byId(a.from)
 const line=(act,i,name,more)=>btn(act,icon(i)+`<div class="grow">${name}${more?`<small>${esc(more)}</small>`:''}</div>`,'option')
 sheet(esc(a.title),line('open:'+a.from,from.project?'code-xml':'message-circle',from.project?'Open its thread':'Open its chat',from.title)+line('buildin','hammer','Build it in a project')+line('later','external-link','Share')+`<h3 class="day">Versions</h3>`+join(a.vs.map(([note,at],i)=>[i+1,note,at]).reverse(),([n,note,at])=>`<button type="button" class="option" role="radio" aria-checked="${n===v}" data-act="version:${n}"><div class="grow">${note}<small>Version ${n}, ${age({at})}</small></div>${n===v?icon('check'):''}</button>`))
}
const stand=(k,n)=>`<div class="stand ${k.shape}" aria-hidden="true">${art(k).repeat(n)}</div>`
const kindNow=()=>{const k=KINDS.find(k=>'make-'+k.id===route.id);return k.id==='image'?{...k,shape:FORMS[chosen.form]}:k}
// A word keeps the comma that follows it on its line.
const word=(what,say,after='')=>`<span class="held">${btn('word:'+what,esc(say),'word')}${after}</span>`
const sizeOf=k=>chosen[k.id]||sizes(k)[0]
function makePage(){
 const k=kindNow(),image=k.id==='image',n=chosen.many===MANY[1]?3:1
 const many=image?chosen.many.replace('direction','version'):chosen.many
 const said=image?`A ${word('form',chosen.form)} image, with ${word('look',chosen.look,',')} in ${word('many',many)}`:`${called(k)} for ${word('size',sizeOf(k),',')} with ${word('look',chosen.look,',')} in ${word('many',many)}`
 return `<header>${sideButton()}${back()}<h1>${k.name}</h1>${counter()}</header><main class="making">${stand(k,n)}<p class="said">${said}</p>${k.rule?`<p class="calm">${k.rule}</p>`:''}</main>${composer()}`
}
function drawIt(title){
 const k=kindNow(),n=chosen.many===MANY[1]?3:1,image=k.id==='image'
 const a={id:'piece'+(++serial),title,kind:k.name,icon:'panels-top-left',is:['document','email'].includes(k.id)?'doc':'design',at:Date.now(),drawing:{k,n},line:`Drawing ${n===3?'three':'one'} ${image?'version':'direction'}${n===3?'s':''} with ${image?maker()[0]:AGENTS[model()][0]}`}
 efforts[a.id]=efforts[key()];fast[a.id]=fast[key()]
 ARTS.unshift(a);return a
}
const pickOne=(title,what,list,now)=>sheet(title,join(list,v=>`<button type="button" class="option" role="radio" aria-checked="${v===now}" data-act="chosen:${what}:${esc(v)}"><span class="grow">${v[0].toUpperCase()+v.slice(1)}</span>${v===now?icon('check'):''}</button>`))
const libraryActs={
 make:id=>{go({page:'make',id:'make-'+id})},
 allkinds:()=>change('all',!route.all),
 piece:id=>{if(route.id===id)return closeSheet();const next={page:'piece',id};if(route.page==='piece'){route=next;draw()}else go(next)},
 dir:v=>{route.dir=v;draw()},
 keep:v=>{const a=piece();a.kept=v;route.dir=v;draw($('main').scrollTop);toast(a.dirs.find(d=>d[0]===v)[1]+' is kept. The others stay here.')},
 about,
 version:v=>{route.version=Number(v);draw()},
 // Nothing is taken away: the old one comes back as the newest.
 restore:v=>{const a=piece();a.vs.push(['Version '+v+', restored',Date.now(),a.vs[v-1][2]||Number(v)]);route.version=null;draw();toast('Version '+v+' is back, as version '+a.vs.length)},
 buildin:()=>sheet('Build it in',join(Object.keys(PROJECTS),p=>btn('buildit:'+p,projectName(p),'option pick'))),
 buildit:p=>{const a=piece();if(tab!=='list')place('list');go({page:'new',kind:'code',project:p});write(`Build “${a.title}” from the Library, as it is drawn.`)},
 word:what=>{
  const k=kindNow()
  if(what==='size')return pickOne('For',k.id,sizes(k),sizeOf(k))
  if(what==='look')return pickOne('With','look',LOOKS,chosen.look)
  if(what==='form')return pickOne('Form','form',Object.keys(FORMS),chosen.form)
  pickOne('In','many',MANY,chosen.many)
 },
 chosen:(what,v)=>{chosen[what]=v;draw()},
 drawBy:(m,name)=>{chose['Draw images with']=m;drawModel[m]=name;freshField();closeSheet()}
}
