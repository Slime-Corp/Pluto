// What the phone does when its computer does not answer: it says so, it keeps what is written, and it never answers a
// request for later. link: on, off (this phone has no network), asleep (the computer does not answer).
let link='on',heldAt=''
const cut=()=>link!=='on'
const queued={}
const LOST={off:['No network.','What was read is still here.'],asleep:['Your computer does not answer.','Your agents may still be at work.']}
const cutLine=()=>cut()?`<div class="strip" role="status">${icon('wifi-off')}<span class="grow">${LOST[link][0]} <small>${LOST[link][1]}</small></span>${link==='asleep'?btn('retryLink','Try now'):''}</div>`:''
// A thread that rests, but not for good.
const restLine=t=>!t||t.state!=='rest'?'':t.paused?`<div class="strip" role="status">${icon('pause')}<span class="grow">Paused until ${t.paused} <small>Claude’s limit resets then</small></span>${btn('unpause:'+t.id,'Resume')}</div>`:t.wakes?`<div class="strip" role="status">${icon('timer')}<span class="grow">It wakes by itself <small>${t.wakes}</small></span></div>`:''
const queueLines=()=>join(queued[key()]||[],(m,i)=>`<div class="strip late">${icon(cut()?'wifi-off':'corner-up-right')}<span class="grow clip">${esc(typeof m==='string'?m:m.you||m.files[0][1])}</span>${cut()?'':btn('sendNow:'+i,'Send now')}${ib('takeBack:'+i,'x','Take it back')}</div>`)
const readLine=()=>reading?.key===key()?`<div class="strip" role="status">${icon('volume-2')}<span class="grow">Reading aloud</span>${btn('quiet','Stop')}</div>`:''
const aboveField=()=>`<div class="above">${cutLine()||readLine()||restLine(byId(route.id))}${queueLines()}</div>`
// A thread that stopped by itself: what happened, what was kept, and the two ways on.
function failed(t){
 if(t.state!=='failed')return ''
 const other=Object.keys(AGENTS).find(a=>a!==t.agent&&val('Use '+AGENTS[a][0],true))
 return `<section class="broke"><h2>${icon('circle-alert')}${AGENTS[t.agent][0]} stopped by itself</h2><p>${t.why||'Its program ended in the middle of an answer. What it had written is kept.'}</p><details><summary>Details</summary><pre tabindex="0">${esc(t.log||"Grok Build exited with code 101\nthread 'main' panicked: connection closed before the end of the stream")}</pre></details><div class="decisions">${btn('other:'+t.id+':'+other,'Continue with '+AGENTS[other][0].split(' ')[0],'choice')}${btn('again:'+t.id,'Try again','primary')}</div></section>`
}
// A plan, before the work: you agree, you change it, or it starts elsewhere.
const planned=t=>!t.planned?'':`<section class="agreed"><header><b>The plan</b>${t.planned.ok?`<small>${icon('check')}You agreed</small>`:''}</header><ol>${join(t.planned.l,l=>`<li>${esc(l)}</li>`)}</ol>${t.planned.ok?'':`<div class="decisions">${btn('planFix','Change something…')}${btn('planElse:'+t.id,'In a new thread','choice')}${btn('planGo:'+t.id,'Do it','primary')}</div>`}</section>`
function plans(id,change){
 setTimeout(()=>{
  const t=byId(id)
  if(!t||t.planned)return
  t.planned={l:[change?'Start from what you just asked to change':'Read what exists, and what depends on it','Write a test that fails','Change it, in the smallest number of files','Run every check, then sum up']}
  Object.assign(t,{state:route.id===id?'rest':'unread',line:'Its plan waits for your word'})
  if(route.id===id&&!sheetOpen()){redraw();$('main').scrollTop=$('main').scrollHeight}
 },1600)
}
const startPlan=t=>Object.assign(t,{state:'works',at:Date.now(),line:`1/${t.planned.l.length} ${t.planned.l[0]}`,planned:{...t.planned,ok:true}})
const running=t=>t.state==='works'?`<p class="running" role="status">${mark('works')}<span class="grow">${esc(t.line)}</span><time>${age(t)}</time></p>`:''
const bones=()=>`<div class="bones" role="status" aria-label="The thread arrives"><i style="width:62%"></i>${join([92,84,96,60],w=>`<b style="width:${w}%"></b>`)}<i style="width:44%"></i>${join([88,95,71],w=>`<b style="width:${w}%"></b>`)}</div>`
// Without the computer: what only shows, writes in the field or belongs to this phone goes on. All the rest is refused,
// an act added later included.
const HERE=['alerts','appearance','storage','privacy']
const FREE=new Set(`place side close back fold foldall settings section look ground undo naps relock threadMenu dropChange where whereAt projectNew projectMake waits unfold
 open toggle search filter new reel chooseProject selectProject changes work sources select codecopy copy quote edit change dictate dictateDrop dictateKeep aloud quiet mute hang live liveBack
 send retryLink takeBack planFix forget forgotten pairing pairStep pairDone shareTo shareSend ntOpen ntAnswer findset prefer tell licences emptied attach unattach mode mention mentioned plus
 remind followThread followPage model effort selectModel several amongst fast drawBy make allkinds piece dir about version buildin buildit word chosen why bottab botpick botname bring copyWish
 readMemo takeMemo subject forgot sayMemo saidMemo kid agents aside askBeside besideSend giveIt pr elsewhere context commit rename moveTo temp cproject newProject cpSay cpNew unlock unlocked ver retry askof nap
 findFile toFile`.split(/\s+/))
const refused=()=>{if(cut())toast('Nothing was done: your computer does not answer.');return cut()}
// Pausing for a limit: the threads rest, say until when, and go on by themselves or in one press.
function pauseAll(w){
 const l=w.uses.map(byId).filter(t=>t.state==='works')
 for(const t of l)Object.assign(t,{state:'rest',paused:'14:20'})
 answer(w,'allow')
 undo(`${l.length} threads paused until 14:20.`,()=>{for(const t of l)Object.assign(t,{state:'works',paused:''});waits.push(w);redraw()})
}
const linkActs={
 retryLink(){
  link='on'
  let n=0
  for(const [id,l] of Object.entries(queued)){n+=l.length;(sent[id]??=[]).push(...l);const t=byId(id);if(t?.project)Object.assign(t,{state:'works',line:'Reading what you wrote'})}
  for(const id in queued)delete queued[id]
  redraw();toast('Connected again.'+(n?` ${n} message${n>1?'s':''} sent.`:''))
 },
 sendNow(i){const [m]=queued[key()].splice(i,1);(sent[key()]??=[]).push(m);redraw();$('main').scrollTop=$('main').scrollHeight},
 takeBack(i){const [m]=queued[key()].splice(i,1);if(m.files)extras().files.push(...m.files);redraw();write(typeof m==='string'?m:m.you)},
 unpause(id){if(refused())return;Object.assign(byId(id),{paused:'',state:'works',at:Date.now()});redraw();toast('It goes on.')},
 again(id){if(refused())return;Object.assign(byId(id),{state:'works',at:Date.now(),line:'Taking up where it stopped'});redraw()},
 other(id,a){if(refused())return;const t=byId(id);Object.assign(t,{line:`Reading what ${AGENTS[t.agent][0]} left`,agent:a,model:null,state:'works',at:Date.now()});models[id]=a;variants[id]=null;redraw()},
 planGo(id){if(refused())return;startPlan(byId(id));redraw()},
 planElse(id){if(refused())return;const t=byId(id),n={...t,id:'draft'+(++serial),copied:id};startPlan(n);t.state='rest';created.unshift(n);openItem(n.id)},
 planFix(){const f=$('textarea');f.placeholder='What should change in the plan?';f.focus()},
 forget:()=>sheet('Forget this computer?',`<p class="note">The phone loses what it keeps of it: conversations, drafts, the key. Nothing changes on the computer. To come back, it must be paired again.</p>${btn('forgotten','Forget it','bad wide')}`),
 forgotten:()=>{closeSheet(false);outside('pair')},
 test:()=>{toast('Sent. It comes in a few seconds.');setTimeout(()=>headsUp('test'),1500)},
 pairing:()=>outside('pair:scan')
}
