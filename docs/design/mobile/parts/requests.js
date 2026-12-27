let waits=[...WAITS], choices={}, lockUntil=0, seen=new Set(), blockedPress=null, pressedOn=null
// What does not show, or turns the direction of writing, is written out: the command read is the one that runs.
const HIDDEN=/[\u0000-\u0008\u000b-\u001f\u007f-\u009f\u00ad\u034f\u061c\u115f\u1160\u17b4\u17b5\u180b-\u180f\u200b-\u200f\u2028-\u202e\u2060-\u206f\u3164\ufe00-\ufe0f\ufeff\uffa0\ufff9-\ufffb\u{e0000}-\u{e0fff}]/gu
const hides=s=>s.search(HIDDEN)>=0
const plain=s=>esc(s).replace(HIDDEN,c=>`<mark>U+${c.codePointAt(0).toString(16).toUpperCase().padStart(4,'0')}</mark>`)
const asks=w=>w.title.replace(/\s*\?$/,'')
function card(w){
 const t=byId(w.thread)
 const question=(q,i)=>`<h3>${q.title}</h3><div role="radiogroup" aria-label="${esc(q.title)}">${join(q.opts,([name,hint],j)=>{const on=choices[w.id]?.[i]===j;return `<button type="button" class="option" role="radio" aria-checked="${on}" data-act="pick:${i}:${j}"><div>${name}<small>${hint}</small></div>${icon(on?'circle-check':'circle')}</button>`})}</div>`
 const extra=w.cmd?`<pre class="command">${plain(w.cmd)}</pre>${hides(w.cmd)?'<p class="loss">It holds characters that do not show. They are written out above.</p>':''}`:
  w.lines?`<code>${w.path}</code>${meta(...w.nums)}${diff(w.lines)}`:
  w.text?`<p class="asked">${plain(w.text)}</p>`:
  w.kind==='secret'?'<input type="password" autocomplete="off" placeholder="Paste the key" aria-label="The key">':
  (w.uses?`<ul>${join(w.uses,id=>`<li>${byId(id).title}</li>`)}</ul>`:'')+join([w,...w.more||[]],question)
 const action=w.opts?'Confirm':w.kind==='secret'?'Give the key':w.go||'Allow'
 // What is lost for good is told apart from the reasons.
 const said=(w.note||'').split(/(?<=\.) /),bad=said.filter(s=>/\blost\b/.test(s)),fine=said.filter(s=>s&&!bad.includes(s))
 const note=(fine.length?`<p>${fine.join(' ')}</p>`:'')+(bad.length?`<p class="loss">${bad.join(' ')}</p>`:'')
 const end=w.unsure?`<p class="note" role="status">You pressed Allow at ${w.unsure}. Your computer has not confirmed it, and Pluto does not send it twice.</p><div class="decisions">${btn('lookAgain','Look again','choice')}</div>`:
  w.elsewhere?`<p class="note" role="status">${w.elsewhere}</p><div class="decisions">${btn('seenIt','Close','choice')}</div>`:
  route.reply===w.id?btn('cancelReply','Cancel reply'):cut()?`<p class="note">You can answer it as soon as your computer does.</p>`:`<div class="decisions">${btn('decline','Decline')}${t?btn('instead','Do this instead'):''}${btn('allow',action,'primary')}</div>`
 const [mine,head]=t?[logo(t.project),PROJECTS[t.project][0]+' · '+esc(t.title)]:w.bot?[logo('uwui'),'uwui']:['','Usage'],why=w.why?w.why[0].toUpperCase()+w.why.slice(1):''
 return `<article class="request" data-request="${w.id}">
 <small>${t&&route.id!==t.id?btn('openThread',mine+`<span class="clip">${head}</span>`+icon('chevron-right'),'from','Open the thread: '+t.title):`${mine}<span class="clip">${head}</span>`}<time>${age(w)}</time></small>
 <strong>${t?agentIcon(t):w.bot?face():icon('claude')} ${esc(w.by)}</strong>
 ${w.opts?'':`<h2>${esc(w.title)}</h2>`}${why?`<p>${why}</p>`:''}${extra}
 ${note}
 ${end}
 </article>`
}
// One request is open at a time. The next one waits folded, so that a second press answers nothing.
const openOne=()=>route.opened??waits[0]?.id
const folded=w=>{const t=byId(w.thread);return btn('unfold:'+w.id,mark('waits')+`<div class="grow"><b>${esc(asks(w))}</b><small class="clip">${t?esc(t.title):esc(w.by)}</small></div><time>${age(w)}</time>`+icon('chevron-down'),'option folded')}
function requests(){
 return `<header>${back()}<h1>What waits for you</h1>${waits.length?`<time>${waits.length}</time>`:''}</header><main>${waits.length?join(waits,w=>w.id===openOne()||w.id===route.reply?card(w):folded(w)):`<div class="blank calmly">${icon('circle-check')}<h1>Nothing waits for you</h1><p>${threads().filter(t=>t.state==='works').length} threads are at work. Pluto calls when one needs you.</p></div>`}</main>${route.reply?composer():cutLine()}`
}
// A command, an edit or a message is allowed once each of its lines has been on screen.
const READ='.request :is(.command,.diff,.asked)'
function linesOf(el){
 const walk=document.createTreeWalker(el,NodeFilter.SHOW_TEXT),range=document.createRange(),l=[]
 while(walk.nextNode()){range.selectNodeContents(walk.currentNode);l.push(...range.getClientRects())}
 return l
}
function recordVisible(){
 const main=$('main')
 if(!main||$('#overlay').childElementCount||document.hidden)return
 const bounds=main.getBoundingClientRect(),top=Math.max(bounds.top,0),end=Math.min(bounds.bottom-(main.scrollHeight-main.scrollTop-main.clientHeight>2?16:0),innerHeight)
 for(const el of all(READ)){
  const id=el.closest('.request').dataset.request,lines=linesOf(el)
  lines.forEach((r,i)=>{if(r.top>=top-1&&r.bottom<=end+1&&r.left>=0&&r.right<=innerWidth)seen.add(id+'-'+i)})
  el.dataset.read=String(lines.length>0&&lines.every((_,i)=>seen.has(id+'-'+i)))
 }
}
function guard(){
 lockUntil=performance.now()+600
 seen.clear()
 $('main').addEventListener('scroll',recordVisible,{passive:true})
 recordVisible()
}
const TOLD={allow:w=>w.opts?'Answered':w.kind==='secret'?'Key given':w.go?'Sent':'Allowed',decline:()=>'Declined',reply:()=>'Answered in your words'}
function answer(w,action){
 const t=byId(w.thread),told=`${TOLD[action](w)}: ${asks(w)}`
 if(t)Object.assign(t,{state:action==='decline'?'rest':'works',line:told,did:told,at:Date.now()})
 const next=waits[waits.indexOf(w)+1]
 waits=waits.filter(q=>q!==w)
 if(w.bot)botAnswered(w,action)
 route.reply=null
 toast(told+'.',3000)
 if(route.page!=='waits')return redraw()
 route.opened=''
 redraw()
 ;($(`[data-act="unfold:${next?.id}"]`)||$('.folded'))?.focus({preventScroll:true,focusVisible:false})
}
function unfold(id){
 route.opened=id;redraw()
 const at=$(`.request[data-request="${id}"]`),main=$('main')
 at.tabIndex=-1;at.focus({preventScroll:true,focusVisible:false})
 main.scrollTop+=at.getBoundingClientRect().top-main.getBoundingClientRect().top-8
 recordVisible()
}
function decide(e,b,action,i,j){
 const parent=b.closest('.request')
 const w=waits.find(q=>q.id===parent.dataset.request)
 // A press counts on the card where it began, once that card has stood still.
 if(!w||performance.now()<lockUntil||e.detail>1||e.detail&&(blockedPress===parent||pressedOn!==w.id))return
 if(action==='openThread')return openItem(w.thread)
 if(action==='seenIt'||action==='lookAgain'){
  waits=waits.filter(q=>q!==w);route.opened='';redraw()
  return action==='lookAgain'?toast('It was allowed: '+asks(w)+'.',3000):undefined
 }
 if(action==='pick'){
  (choices[w.id]??={})[i]=Number(j)
  return redraw()
 }
 if(action==='instead'){
  route.reply=w.id
  draw()
  $('.request[data-request="'+w.id+'"]').scrollIntoView({block:'end'})
  $('textarea').focus();return
 }
 if(action==='cancelReply'){route.reply=null;return redraw()}
 if(action==='allow'){
  recordVisible()
  const what=parent.querySelector('.command,.diff,.asked'),key=parent.querySelector('[type=password]')
  if(w.uses&&Object.values(choices[w.id]||{})[0]===0){pauseAll(w);return}
  if(what&&what.dataset.read!=='true')return toast('Read all of it first: some lines have not been on screen.',3000)
  if(w.opts&&Object.keys(choices[w.id]||{}).length!==1+(w.more?.length||0))return toast('Choose an answer for each question.')
  if(key&&!key.value.trim())return key.focus()
 }
 answer(w,action)
}
