const phone=$('#phone'),app=$('#app'),overlay=$('#overlay')
const args=new URLSearchParams(location.hash.slice(1))
phone.classList.toggle('sized',args.has('w')||args.has('h'))
phone.style.setProperty('--w',(Number(args.get('w'))||393)+'px')
phone.style.setProperty('--h',(Number(args.get('h'))||852)+'px')
document.body.classList.toggle('embed',args.get('embed')==='1')
// A tablet keeps the sidebar beside the page; a phone opens it over.
const wide=()=>phone.clientWidth>=700&&phone.clientHeight>=600
window.addEventListener('hashchange',()=>location.reload())
const created=[],drafts={},sent={},models={},efforts={}
// Each place keeps where it was: its page, the way back, how far it was read, what was unfolded.
const roots={chats:()=>({page:'new',kind:'chat'}),list:()=>wide()?{page:'new',kind:'code',project:'pluto'}:{page:'list'},bot:()=>({page:'bot'}),library:()=>({page:'library'})}
const kept=Object.fromEntries(Object.keys(roots).map(k=>[k,{route:roots[k](),stack:[]}]))
const fold={project:'pluto',all:null}
let tab='chats',{route,stack}=kept[tab],look='Dark',ground='Horizon',noticeTimer,previousFocus,serial=0
const isCode=()=>route.kind==='code'||!!byId(route.id)?.project
const key=()=>route.reply||route.id||(route.page==='new'?'new-'+tab:route.page)
const model=()=>models[key()]||byId(route.id)?.agent||agentOf(val('Model','Opus 5.6'))
const effort=()=>{const e=efforts[key()]||val('Reasoning effort','Medium');return steps().includes(e)?e:'High'}
function toast(s,ms=1900){
 clearTimeout(noticeTimer)
 $('#notice').textContent=s
 noticeTimer=setTimeout(()=>$('#notice').textContent='',ms)
}
// What can be brought back is done at once, and can be undone while the message shows.
let undoing
function undo(s,f){
 toast(s,5000);undoing=f
 $('#notice').insertAdjacentHTML('beforeend',btn('undo','Undo'))
}
function keyboard(){
 return `<aside id="keyboard" aria-hidden="true"><div>${icon('keyboard')}<b>English</b>${icon('chevron-down')}</div>${join(['qwertyuiop','asdfghjkl','↑zxcvbnm⌫'],line=>`<div>${join([...line],l=>`<span data-key="${l}">${l}</span>`)}</div>`)}<div><span data-key="?">?123</span><span data-key=",">,</span><span data-key=" ">space</span><span data-key=".">.</span><span data-key="↵">↵</span></div></aside>`
}
const status=`<div class="status"><time>${clock()}</time><div><i></i><i></i><i></i></div></div>`
const pages={new:conversation,conversation,list:codeList,bot,library,make:makePage,piece:piecePage,waits:requests,settings,cproject:cprojectPage}
function draw(scroll,open){
 const had=app.contains(document.activeElement)&&document.activeElement.closest('[data-act]'),was=had&&[had.dataset.act,had.closest('.request')?.dataset.request]
 closeSheet(false)
 if(dictation&&dictation.key!==key())endDictation(true)
 texts=[]
 app.classList.remove('typing')
 const page=pages[route.page]()+liveLine(),read=wide()&&$('.docked .sidebody')?.scrollTop
 app.classList.toggle('two',wide())
 app.innerHTML=status+(wide()?`<div class="split"><div class="left">${side()}${dock()}</div><div class="pane">${page}</div></div>`:page+(['waits','settings'].includes(route.page)?'':dock()))+keyboard()+'<div class="gesture"></div>'
 if(read)$('.sidebody').scrollTop=read
 resizeInput();setReel();mountPages()
 const main=$('main')
 if(open)main.querySelectorAll('details').forEach((d,i)=>d.open=open.includes(i))
 main.scrollTop=scroll??(route.view||route.page==='settings'?0:sent[key()]?.length||route.page==='bot'?main.scrollHeight:lastAsk(main))
 if($('.request'))guard()
 // The one who listens to the screen, or uses keys, stays on what was pressed.
 if(was)[...app.querySelectorAll('[data-act]')].find(b=>b.dataset.act===was[0]&&b.closest('.request')?.dataset.request===was[1])?.focus({preventScroll:true,focusVisible:false})
}
// A thread opens on its last message, with the end of what came before still in sight.
function lastAsk(main){
 const asked=main.matches('.thread')&&[...main.querySelectorAll('.mine')].at(-1)
 return asked?asked.getBoundingClientRect().top-main.getBoundingClientRect().top-64:0
}
function here(){
 const main=$('main')
 if(main&&route.page==='conversation'&&!route.view)reads[route.id]=main.scrollTop
 return main?{...route,scroll:main.scrollTop,open:Array.from(main.querySelectorAll('details')).flatMap((d,i)=>d.open?[i]:[])}:route
}
function go(next){
 stack.push(here())
 route=next;draw()
}
function enter(to){
 kept[tab]={route:here(),stack}
 tab=to;({route,stack}=kept[tab])
 // What it was on may be gone since.
 if(route.page==='conversation'&&!byId(route.id)){stack=[];route=roots[tab]()}
}
// Another place comes back as it was left. A second press on the same one goes to its start.
function place(to){
 if(to===tab){stack=[];route=roots[tab]();return draw()}
 enter(to);draw(route.scroll,route.open)
}
// A chat that is not kept leaves with the next one.
const dropBrief=id=>{const i=created.findIndex(t=>t.temp&&t.id!==id);if(i>=0)created.splice(i,1)}
// Where each conversation was read, to come back there.
const reads={}
function openItem(id){
 const t=byId(id),to=t.project?'list':'chats'
 here()
 // A chat that is not kept leaves with the next chat, not with a thread one looks at meanwhile.
 if(to==='chats')dropBrief(id)
 const at=t.state==='unread'?undefined:reads[id]
 if(t.state==='unread')t.state='rest'
 if(to!==tab)enter(to)
 // A thread goes back to the list as it was, however many were opened from the sidebar.
 if(to==='list'&&!wide())stack=[stack[0]||(route.page==='list'?here():roots.list())]
 else stack=route.page==='cproject'?[here()]:[]
 route={page:'conversation',id};draw(at)
}
function backStep(){
 if(sheetOpen())return closeSheet()
 if(app.classList.contains('typing'))return document.activeElement.blur()
 if(route.reply){route.reply=null;draw();return}
 if(stack.length){route=stack.pop();draw(route.scroll,route.open)}
 else if(tab!==home())place(home())
}
const home=()=>put()==='chats'?'list':'chats'
function show(screen){
 if(OUT[screen]){draw();return outside(screen)}
 if(screen==='chat'||screen==='write'){openItem('c1');if(screen==='write')$('textarea').focus()}
 else if(screen==='thread')openItem('t1')
 else if(screen==='new'){place('list');start('code')}
 else if(screen==='failed')openItem('t10')
 else if(screen==='loading'){openItem('t1');route.loading=true;draw()}
 else if(screen==='changes'||screen==='pr'){openItem(screen==='pr'?'t12':'t1');go({...route,view:screen})}
 else if(screen==='quiet'){waits=[];go({page:'waits'})}
 else if(screen==='waits')go({page:'waits'})
 else if(screen==='answers'){waits.find(w=>w.id==='w1').unsure=clock();waits.find(w=>w.id==='w2').elsewhere='Allowed on your computer, just now.';go({page:'waits',opened:args.get('one')||'w1'})}
 else if(screen==='settings')go({page:'settings'})
 else if(screen.startsWith('side')){if(screen==='side-code')place('list');openSide()}
 else if(places[screen]&&screen!==tab)place(screen)
 else draw()
}
function setGround(v){ground=v;app.classList.toggle('horizon',v==='Horizon')}
function theme(v){phone.classList.toggle('light',v==='light')}
function start(kind){
 const project=byId(route.id)?.project||route.project||'pluto'
 if(kind==='chat')dropBrief()
 if(kind==='chat'&&tab==='chats'){stack=[];route=roots.chats();draw()}
 else if(wide()&&kind==='code'&&tab==='list'){stack=[];route={page:'new',kind,project};draw()}
 else go({page:'new',kind,project})
 $('textarea')?.focus()
}
function newItem(title,project,named=''){
 const id='draft'+(++serial)
 created.unshift({id,title,day:'Today',at:now,agent:named?agentOf(named):model(),model:named||modelName(),state:'rest',project,line:'Sent',preview:title,proj:route.proj,temp:!project&&brief})
 const from=key();Object.assign(models,{[id]:model()});efforts[id]=effort();variants[id]=variants[from];fast[id]=fast[from]
 if(named){models[id]=agentOf(named);variants[id]=named}
 return id
}
function send(){
 const old=key(),value=$('textarea').value.trim(),files=added[old]?.files||[]
 if(!value&&!files.length)return
 // What needs the computer at once stays written, and is sent later by hand. A message in a conversation waits its turn.
 if(cut()&&(route.reply||['new','make','piece'].includes(route.page)))return toast('Kept here. Send it when your computer answers.',3000)
 const plan=isCode()&&added[old]?.modes.includes('plan'),models0=asked()
 drafts[old]=''
 // Files go with the message, and so do Research and Plan first. Web search stays on.
 if(added[old])added[old]={files:[],modes:added[old].modes.filter(m=>m==='web')}
 if(route.reply){
  const w=waits.find(r=>r.id===route.reply)
  // Answered meanwhile, from its notification or on the computer: what was written is not sent for it.
  if(!w||w.elsewhere){drafts[old]=value;if(files.length)extras().files=files;return toast('It was answered already. What you wrote is still here.',4000)}
  ;(sent[w.thread]??=[]).push(files.length?{you:value,files}:value)
  answer(w,'reply');return
 }
 if(route.page==='new'){
  const name=value||files[0][1],code=isCode(),many=models0?.length>1
  const id=code&&many?models0.map(m=>newItem(name,route.project,m)).reverse().at(-1):newItem(name,code?route.project:null)
  several[old]=null
  if(many&&!code){byId(id).duel=models0;brief=false;route={page:'conversation',id};return draw()}
  if(code)for(const t of created.slice(0,many?models0.length:1))Object.assign(t,{state:'works',line:plan?'Reading, before it proposes a plan':'Reading the project'})
  if(plan)plans(id)
  if(many){openItem(id);return toast(`${models0.length} threads started, one for each model.`)}
  brief=false
  if(code){byId(id).with=files;delete added[old];openItem(id);return}
  added[id]=added[old];delete added[old]
  route={page:'conversation',id}
 }
 if(route.page==='make')route={page:'piece',id:drawIt(value||files[0][1]).id}
 if(route.page==='piece'&&piece().from)openItem(piece().from)
 // What is written beside the changes is read in the thread.
 if(route.view==='changes')route=stack.pop()
 const t=byId(route.id)
 if(changing?.key===old)return changeFrom(t,value)
 if(route.id&&t||route.page==='bot'){
  const busy=t?.state==='works'&&val('A message sent while it works','')==='Waits for its turn'
  if(cut()||busy){(queued[key()]??=[]).push(files.length?{you:value,files}:value);draw();$('main').scrollTop=$('main').scrollHeight;return}
 }
 if(t?.planned&&!t.planned.ok){t.planned=null;t.state='works';t.line='Reading, before it proposes a plan';plans(t.id,true)}
 if(t?.stopped&&t.state==='rest'){t.state='works';t.line=value||files[0][1]}
 ;(sent[key()]??=[]).push(files.length?{you:value,files}:value)
 if(route.page==='bot')botHears(value)
 draw();$('main').scrollTop=$('main').scrollHeight
}
// A message changed: what came after it leaves the conversation, and it goes on from there.
function changeFrom(t,value){
 const k=changing.n,turns=turnsOf(t.id)?.length||1,after=sent[t.id]||[],{upto,asked,state,line,stopped}=t
 drafts[t.id]=changing.had;changing=null
 // The first message of a chat has versions, and each one keeps what came after it.
 if(!t.project&&k===0)return answerAgain(value,modelName())
 if(k===0&&!turnsOf(t.id)){t.asked=value;sent[t.id]=[]}
 else if(k<turns){t.upto=k;sent[t.id]=[value]}
 else sent[t.id]=after.slice(0,k-turns).concat(value)
 if(t.project)Object.assign(t,{state:'works',stopped:false,line:'Reading what you changed',at:Date.now()})
 draw();$('main').scrollTop=$('main').scrollHeight
 undo('It goes on from your change.',()=>{sent[t.id]=after;Object.assign(t,{upto,asked,state,line,stopped});redraw()})
}
function resizeInput(){
 const field=$('textarea')
 if(!field)return
 field.style.height='auto'
 field.style.height=field.scrollHeight+'px'
 const extra=added[key()],ready=!!field.value.trim()||!!extra?.files.length
 $('[data-act="send"]').hidden=!ready
 // Live or Stop leaves its place to Send as soon as there is something to send.
 for(const b of all('[data-act="live"],[data-act="stop"]'))b.hidden=ready
 app.classList.toggle('filled',ready||!!extra?.modes.length)
}
const sheetOpen=()=>!!overlay.firstElementChild&&!overlay.classList.contains('out')
const still=matchMedia('(prefers-reduced-motion:reduce)')
function closeSheet(restore=true){
 if(!sheetOpen())return
 const leaving=overlay.firstElementChild
 app.inert=false
 app.classList.remove('menuopen')
 if(still.matches||leaving.matches('.finder'))overlay.innerHTML=''
 else{overlay.classList.add('out');setTimeout(()=>{if(leaving.isConnected){overlay.innerHTML='';overlay.classList.remove('out')}},170)}
 if(restore&&previousFocus?.isConnected)previousFocus.focus({preventScroll:true})
 previousFocus=null
 $('[data-act="plus"]')?.classList.remove('open')
}
function lay(html){
 if(!sheetOpen())previousFocus=document.activeElement
 app.inert=true
 overlay.classList.remove('out')
 overlay.innerHTML=html
}
function sheet(title,body,style=''){
 lay(`<section class="sheet ${style}" role="dialog" aria-modal="true" aria-label="${esc(title)}"><header><h2>${title}</h2>${ib('close','x','Close')}</header><div class="sheetbody">${body}</div></section>`)
 overlay.querySelector('input,button')?.focus({preventScroll:true})
}
function openSide(){
 lay(side())
 $('.side .selected')?.scrollIntoView({block:'center'})
 $('.side [data-act=close]').focus({preventScroll:true})
}
function refold(change){
 change()
 const y=$('.sidebody').scrollTop
 $('.side').outerHTML=side();$('.side').style.animation='none'
 if(sheetOpen()&&!$('#overlay .side'))closeSheet(false)
 $('.sidebody').scrollTop=y
 $('.side .expanded')?.scrollIntoView({block:'nearest'})
}
function sheetKeys(){
 const input=$('.sheet input'),box=$('.sheet')
 box.insertAdjacentHTML('beforeend',keyboard().replace('id="keyboard"','class="searchKeys"'))
 box.addEventListener('focusin',e=>box.classList.toggle('typing',e.target.matches('input,textarea')))
 box.addEventListener('focusout',()=>box.classList.remove('typing'))
 // A search opens ready to be written in.
 if(box.matches('.finder'))input.focus({preventScroll:true})
 return input
}
function finder(){
 sheet('Search',`<input aria-label="Search" placeholder="${tab==='library'?'Find in the Library':'Search conversations'}"><div id="results"></div>`,'finder')
 const input=sheetKeys()
 input.oninput=()=>{
  const q=input.value.toLowerCase().trim()
  if(tab==='library')return $('#results').innerHTML=join(ARTS.filter(a=>flat(a.title+' '+a.kind).includes(flat(q))),artRow)||'<p>Nothing here has that name.</p>'
  $('#results').innerHTML=findAll(q)
 }
 input.oninput()
}
function copyText(value){
 const field=document.createElement('textarea')
 field.value=value;field.style.cssText='position:fixed;opacity:0;top:0'
 document.body.append(field);field.select()
 const ok=document.execCommand('copy');field.remove()
 toast(ok?'Copied':'Copy unavailable.')
}
// What Pluto writes in the field goes after what was there: a draft is never lost.
const write=value=>{const had=drafts[key()]?.trimEnd();setField(had?had+'\n'+value:value)}
function setField(value){
 closeSheet(false)
 const f=$('textarea')
 if(!f)return toast('End the live conversation first.')
 f.value=value;drafts[key()]=value;f.focus();f.setSelectionRange(value.length,value.length);resizeInput()
}
function change(prop,value,scroll=0){
 route[prop]=value;draw(scroll)
}
function handle(e){
 if(e.target===overlay||e.target.closest('.peek')&&!e.target.closest('button'))return closeSheet()
 const b=e.target.closest('button')
 if(!b)return
 const [a,v,j]=b.dataset.act.split(':')
 if(b.closest('.request'))return decide(e,b,a,v,j)
 if(cut()&&!FREE.has(a)&&!(['turn','preferred'].includes(a)&&HERE.includes(route.section)))return refused()
 const pos=$('main').scrollTop
 if(memoryActs[a])return memoryActs[a](v,j)
 if(settingsActs[a])return settingsActs[a](v,j)
 if(linkActs[a])return linkActs[a](v,j)
 if(libraryActs[a])return libraryActs[a](v,j)
 if(botActs[a])return botActs[a](v,j)
 if(plusActs[a])return plusActs[a](v)
 if(pickActs[a])return pickActs[a](v,j)
 if(crewActs[a])return crewActs[a](v,j)
 if(outsideActs[a])return outsideActs[a](v,j)
 switch(a){
  case 'back':return backStep()
  case 'close':return closeSheet()
  case 'place':return place(v)
  case 'side':return openSide()
  case 'fold':return refold(()=>{fold.project=fold.project===v?null:v;fold.all=null})
  case 'foldall':return refold(()=>fold.all=fold.all===v?null:v)
  case 'settings':return go({page:'settings'})
  case 'section':return go({page:'settings',section:v})
  case 'look':look=v;theme(v==='System'?(matchMedia('(prefers-color-scheme:light)').matches?'light':'dark'):v.toLowerCase());return draw(pos)
  case 'ground':setGround(v);return draw(pos)
  case 'undo':toast('');return undoing()
  case 'naps':case 'relock':{
   const turn=()=>a==='naps'?fold.naps=!fold.naps:unlocked=false
   return b.closest('.side')?refold(turn):(turn(),draw(pos))
  }
  case 'threadMenu':heldRow={id:route.id};sure='';return sheet('This thread',`<div class="acts">${rowActs(route.id)}</div>`)
  case 'dropChange':{const had=changing.had;changing=null;return setField(had)}
  case 'where':return sheet('Where it works',radios(WHERE,where(),'whereAt'))
  case 'whereAt':route.where=WHERE[v];return draw(pos)
  case 'projectNew':sheet('New project',`<label>Its name, or the address of a repository<input id="projectName" autocomplete="off" spellcheck="false" placeholder="my-project"></label><p class="note">A name starts an empty folder on your computer. An address is cloned there.</p>${btn('projectMake','Add it','primary wide')}`);sheetKeys();return $('#projectName').focus()
  case 'projectMake':{
   const name=$('#projectName').value.trim().replace(/\/$/,'').split('/').at(-1).replace(/\.git$/,'')
   if(!name)return $('#projectName').focus()
   if(refused())return
   const id='p'+(++serial);PROJECTS[id]=[esc(name),210];route.project=id;delete route.order;draw();return $('textarea').focus()
  }
  case 'waits':return go({page:'waits'})
  case 'unfold':return unfold(v)
  case 'open':return openItem(v)
  case 'toggle':{
   const closed=route.closed||[]
   return change('closed',closed.includes(v)?closed.filter(x=>x!==v):[...closed,v],pos)
  }
  case 'search':return finder()
  case 'filter':return change('filter',v)
  case 'findFile':return findFile()
  case 'toFile':return toFile(Number(v))
  case 'new':return start(v)
  case 'reel':return rollTo(v)
  case 'chooseProject':return sheet('Project',join(realProjects().concat('_'),p=>{
   const busy=inProject(p).filter(t=>t.state!=='rest')
   return btn('selectProject:'+p,projectName(p)+`<span class="cluster">${join(busy,t=>mark(t.state))}</span>`+(p===route.project?icon('check'):''),'option pick')
  })+btn('projectNew',icon('folder-plus')+'New project','option pick'))
  case 'selectProject':delete route.order;change('project',v);return $('textarea').focus()
  case 'stop':case 'resume':{
   if(refused())return
   const t=byId(route.id),stop=a==='stop'
   if(stop)t.was=t.line
   Object.assign(t,{stopped:stop,state:stop?'rest':'works',line:stop?'Stopped by you':t.was})
   draw(pos)
   const next=$(`[data-act="${stop?'resume':'stop'}"]`)
   return next?next.focus({preventScroll:true,focusVisible:false}):toast('Stopped.')
  }
  case 'changes':return route.view==='changes'?closeSheet():go({...route,view:'changes'})
  case 'work':return work(Number(v))
  case 'sources':return sheet('Sources',join(CHAT.sources,([publisher,title,site,date,note],i)=>`<section class="citation"><small>${i+1} · ${publisher} · ${date}</small><h3>${title}</h3><p>${note}</p><small>${site}</small></section>`))
  case 'select':return sheet('Select text',`<div class="prose pickable">${all('article[data-message]')[v].querySelector('.prose').innerHTML}</div>`)
  case 'codecopy':return copyText(b.closest('.snippet').querySelector('pre').textContent)
  case 'copy':case 'retry':case 'quote':case 'edit':case 'change':case 'changeCopy':{
   const content=all('article[data-message]'),idx=Number(v)
   const source=a==='retry'?content.slice(0,idx).reverse().find(el=>el.classList.contains('mine')):content[idx]
   const value=source?.querySelector('.prose').innerText||byId(route.id)?.title||''
   if(a==='copy'){closeSheet(false);return copyText(value)}
   const t=route.id&&route.page==='conversation'&&byId(route.id),n=content.slice(0,idx).filter(el=>el.classList.contains('mine')).length
   if(a==='edit'&&t?.project)return sheet('Change it, from before this message',btn('change:'+v,icon('undo-2')+'<div class="grow">Here<small>What came after leaves the thread, and its files go back</small></div>','option')+btn('changeCopy:'+v,icon('git-fork')+'<div class="grow">In a copy<small>This thread stays as it is</small></div>','option'))
   if(a==='edit'&&t||a==='change'||a==='changeCopy'){
    if(a==='changeCopy')crewActs.copyOf(t.id)
    changing={key:route.id,n,had:drafts[key()]||''};draw();return setField(value)
   }
   if(a==='retry'&&t&&!t.project&&n===1&&(TALKS[t.like||t.id]||(t.like||t.id)==='c1'))return sheet('Answer again with',join(offered(),([,m])=>btn('againWith:'+m,markOf(m)+`<span class="grow">${m}</span>`+(m===modelName()?icon('check'):''),'option')))
   return write(a==='quote'?'> '+value+'\n':value)
  }
  case 'dictate':return dictate()
  case 'dictateDrop':endDictation(false);return redraw()
  case 'dictateKeep':endDictation(true);return redraw()
  case 'aloud':{
   const mine=reading={key:key()};setTimeout(()=>{if(reading===mine){reading=null;if(!sheetOpen())redraw()}},9000);closeSheet(false);return redraw()
  }
  case 'quiet':reading=null;return redraw()
  case 'copyHere':return crewActs.copyOf(route.id)
  case 'live':return refused()||startLive()
  case 'mute':return mute()
  case 'hang':return hang()
  case 'liveBack':return liveBack()
  case 'send':return send()
 }
}
let down,hold,held,suppress=false
// The second press of a double one (300 ms on Android) falls on nothing but the same button: never on what took its place.
let pressed={t:-1e4}
const TWICE=350,twice=(e,b)=>performance.now()-pressed.t<TWICE&&Math.hypot(e.clientX-pressed.x,e.clientY-pressed.y)<24&&!!b&&b.dataset.act!==pressed.act
function letGo(){clearTimeout(hold);held?.classList.remove('held');held=null}
phone.addEventListener('pointerdown',e=>{
 suppress=twice(e,e.target.closest('button'))
 const parent=e.target.closest('.request')
 blockedPress=performance.now()<lockUntil?parent:null;pressedOn=parent?.dataset.request
 const box=phone.getBoundingClientRect()
 down={x:e.clientX,y:e.clientY,side:!!e.target.closest('#overlay .side'),edge:e.clientX-box.left<22?1:box.right-e.clientX<22?-1:0}
 const line=e.target.closest('.entry[data-act^="open:"]')
 if(line&&!down.edge&&!line.closest('.peek')){
  const y=e.clientY
  held=line;line.classList.add('held')
  hold=setTimeout(()=>{suppress=true;letGo();liftRow(line,y)},HOLD)
 }
 const msg=e.target.closest('[data-message]')
 if(msg&&!e.target.closest('button,summary,pre')&&!down.edge){
  const y=e.clientY
  held=msg;msg.classList.add('held')
  hold=setTimeout(()=>{suppress=true;letGo();lift(msg,y)},HOLD)
 }
 const k=e.target.dataset.key
 if(k){
  e.preventDefault()
  const field=document.activeElement.matches('input,textarea')?document.activeElement:$('textarea')
  if(k==='↑'){e.target.parentElement.parentElement.classList.toggle('shift');return}
  if(k==='↵'&&(['text','password'].includes(field.type)||field.dataset.memo)){field.blur();return}
  const i=field.selectionStart
  field.setRangeText(k==='⌫'?'':k==='↵'?'\n':$('.shift')?k.toUpperCase():k,k==='⌫'&&i===field.selectionEnd?Math.max(0,i-1):i,field.selectionEnd,'end')
  field.dispatchEvent(new Event('input',{bubbles:true}))
 }
 if(e.target.closest('#composer button, #keyboard, .searchKeys, .sheet .primary, #results, .request .decisions, .reel, .which'))e.preventDefault()
})
window.addEventListener('pointermove',e=>{
 if(lifted&&down){down.slid||=Math.hypot(e.clientX-down.x,e.clientY-down.y)>12;return down.slid&&overAct(e)}
 if(down&&Math.hypot(e.clientX-down.x,e.clientY-down.y)>8)letGo()
})
window.addEventListener('pointercancel',()=>{letGo();lifted=false;down=null})
phone.addEventListener('touchmove',e=>{if(lifted)e.preventDefault()},{passive:false})
window.addEventListener('pointerup',e=>{
 letGo()
 // The menu may open under a finger that has not moved: letting go there chooses nothing.
 if(lifted){const b=down?.slid&&overAct(e);lifted=false;down=null;if(b)b.click();return}
 if(down&&(down.edge*(e.clientX-down.x)>62||down.side&&down.x-e.clientX>62)&&Math.abs(e.clientY-down.y)<90){suppress=true;backStep()}
 down=null
})
phone.addEventListener('click',e=>{
 if(suppress&&e.detail){e.preventDefault();return}
 if(e.target.closest('#keyboard>div:first-child,.searchKeys>div:first-child'))return document.activeElement.blur()
 const b=e.target.closest('button')
 if(b&&e.detail)pressed={t:performance.now(),x:e.clientX,y:e.clientY,act:b.dataset.act}
 handle(e)
})
phone.addEventListener('contextmenu',e=>{
 const line=e.target.closest('.entry[data-act^="open:"]')
 if(line&&!line.closest('.peek')){e.preventDefault();letGo();liftRow(line,e.clientY);lifted=false;return}
 const msg=e.target.closest('[data-message]')
 if(!msg||e.target.closest('button,summary,pre'))return
 e.preventDefault();letGo()
 if(!sheetOpen()){lift(msg,e.clientY);lifted=false}
})
app.addEventListener('input',e=>{if(e.target.matches('textarea')){drafts[key()]=e.target.value;resizeInput()}})
app.addEventListener('focusin',e=>{
 if(e.target.matches('[type=password]')){app.classList.add('typing');e.target.scrollIntoView({block:'center'});return}
 if(e.target.matches('textarea')){
  const m=$('main'),end=m.scrollHeight-m.scrollTop-m.clientHeight<8
  app.classList.add('typing');resizeInput()
  if(end||route.reply)m.scrollTop=route.reply?$('.request[data-request="'+route.reply+'"]').offsetTop:m.scrollHeight
 }
})
app.addEventListener('focusout',e=>{if(e.target.matches('textarea,[type=password]')&&!app.classList.contains('menuopen')){app.classList.remove('typing');resizeInput()}})
document.addEventListener('keydown',e=>{
 if(e.key==='Escape')backStep()
 if(e.key==='Enter'&&e.target.matches('[data-message]')){e.preventDefault();lift(e.target);lifted=false}
 if(e.repeat&&e.target.closest('.request'))e.preventDefault()
 if(e.key==='Enter'&&e.target.matches('.sheet input:not([type=range])')){
  e.preventDefault()
  // A commit is written, then sent by its own button.
  const go=e.target.id!=='commitText'&&e.target.closest('.sheet').querySelector('.primary')
  return go?go.click():e.target.blur()
 }
 if(e.key==='Enter'&&e.target.matches('#composer textarea')&&!e.shiftKey&&!e.isComposing&&!e.repeat){e.preventDefault();send()}
})
window.addEventListener('message',e=>{
 const m=e.data||{}
 if(m.theme)theme(m.theme)
 if(m.show)show(m.show)
})
let was=wide()
window.addEventListener('resize',()=>{if(was!==wide()){was=wide();redraw()}recordVisible()})
document.addEventListener('visibilitychange',recordVisible)
const scale=Math.min(2,Math.max(1,Number(args.get('ts'))||1))
document.documentElement.style.fontSize=16*scale+'px'
phone.classList.toggle('large',scale>1.3)
if(args.get('theme')==='light')look='Light'
theme(args.get('theme'))
if(['off','asleep'].includes(args.get('link'))){link=args.get('link');heldAt=clock()}
setGround(args.get('ground')==='plain'?'Plain':'Horizon')
show(args.get('show')||'chats')
document.fonts.ready.then(()=>{resizeInput();recordVisible()})
