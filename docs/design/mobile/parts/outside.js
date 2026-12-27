// What stands around the application: its notifications, the locked screen, the first pairing, and what another
// application shares to it. The camera and the system are only drawn here.
const outsideAt=()=>$('#outside')
const noticeCard=(title,text,cmd,actions,when='now')=>`<article class="nt"><header>${logo('pluto')}<span>Pluto</span><time>${when}</time></header><h2>${title}</h2>${text?`<p>${text}</p>`:''}${cmd?`<pre class="command">${esc(cmd)}</pre>`:''}${actions?`<div class="decisions">${actions}</div>`:''}</article>`
// Allow stands on a notification only when the whole of the command does too.
const LINE=34,fits=cmd=>cmd.split('\n').reduce((n,l)=>n+Math.ceil(l.length/LINE),0)<=3&&!hides(cmd)
// Once answered it stays in its place and says so: what comes next never slides under the finger.
const answered={}
const noticeText=(w,whole)=>`${esc(w.by)}, in “${esc(byId(w.thread)?.title||'uwui')}”. `+(whole?w.note||'':w.cmd?'Open it to read the whole command.':'')
function waitNotice(id){
 const w=waits.find(w=>w.id===id),a=answered[id]
 if(a)return noticeCard(a.title,a.text,a.cmd,'').replace('</article>',`<p class="did" role="status">${icon('check')}${a.told}</p></article>`)
 if(!w)return ''
 const whole=w.cmd&&fits(w.cmd)
 return noticeCard(esc(w.title),noticeText(w,whole),whole?w.cmd:'',whole?btn('ntAnswer:decline:'+w.id,'Decline')+btn('ntOpen:'+w.id,'Open')+btn('ntAnswer:allow:'+w.id,'Allow once','primary'):btn('ntOpen:'+w.id,'Open','primary'))
}
const TASKBAR='<div class="gesture"></div>'
const day=()=>new Date(now).toLocaleDateString('en-GB',{weekday:'long',day:'numeric',month:'long'})
const OUT={
 notice:()=>`<div class="home">${status}<div class="shade">${waitNotice('w2')}</div>${TASKBAR}</div>`,
 shade:()=>`<div class="home">${status}<div class="shade"><p class="bigday">${day()}</p>${noticeCard('La barre latérale clignote à la reconnexion','Step 3 of 4: running the panel’s tests','','','48 s').replace('</article>',`<div class="bar" aria-hidden="true"><i class="done"></i><i class="done"></i><i class="now"></i><i></i></div></article>`)}${waitNotice('w2')}${noticeCard('Raccourci pour passer au fil précédent','Finished: 6 files, tests pass.','','','11 min')}${noticeCard('Claude’s limit is at 96 %','It resets at 14:20. Four threads use it.','',btn('ntOpen','See what waits'),'10 min')}</div>${TASKBAR}</div>`,
 lock:()=>`<button type="button" class="home locked" data-act="ntOpen" aria-label="Unlock">${status}<span class="clockface"><b>${clock()}</b><span>${day()}</span></span><span class="shade"><span class="nt"><span class="nthead">${logo('pluto')}<span>Pluto</span><time>now</time></span><b>An agent needs you</b></span></span><span class="unlock">${icon('lock')}</span>${TASKBAR}</button>`,
 pair:()=>welcome(`${logo('pluto')}<h1>Welcome to Pluto</h1><p>It follows the agents of your computer, and talks with them, from here.</p>`,`<ol class="how"><li>On the computer, open Settings, then Machines and devices.</li><li>Press Show the code.</li></ol>${btn('pairStep:scan',icon('qr-code')+'Scan the code','primary wide')}${btn('pairStep:type','Type it instead','wide')}`),
 scan:()=>`<div class="scan">${status}<header>${ib('pairStep:pair','arrow-left','Back')}<h1>Scan the code</h1></header><div class="finderbox" role="img" aria-label="The camera's image"><i></i><small>The camera’s image</small></div><p>It shows on your computer for five minutes, and works once.</p>${btn('pairStep:check','It is read','primary wide')}${btn('pairStep:type','Type it instead','wide')}${TASKBAR}</div>`,
 type:()=>welcome('<h1>Type the code</h1><p>It shows on your computer for five minutes, and works once.</p>',`<input id="pairCode" class="code" autocomplete="off" autocapitalize="characters" spellcheck="false" maxlength="9" placeholder="K7QF 29MD" aria-label="The code">${btn('pairStep:check','Pair','primary wide')}`,'pair'),
 check:()=>welcome(`${icon('monitor')}<h1>Paired with your computer</h1><p>On your own network. Outside of it, the phone shows what it keeps.</p>`,`<div class="option fixed"><i class="face">H</i><div class="grow"><b>Honey</b><small>This profile’s threads, chats and bot</small></div>${icon('check')}</div>${btn('pairStep:calls','Go on','primary wide')}`),
 calls:()=>welcome(`${icon('bell')}<h1>When may it call you?</h1><p>Never while you are at the computer. The locked screen says only that an agent needs you.</p>`,join([flip('An agent waits for you'),flip('A thread finishes'),flip('One fails, or meets a limit')],line)+btn('pairDone','Allow notifications','primary wide')+btn('pairDone','Not now','wide')),
 share:()=>`<div class="home">${status}<section class="sheet shared" role="dialog" aria-label="Share to Pluto"><header><h2>Share to Pluto</h2>${ib('pairDone','x','Close')}</header><div class="sheetbody"><div class="what">${icon('globe')}<div class="grow"><b>What the haze of Pluto is made of</b><small>example.org</small></div></div><h3 class="day">Where</h3><div role="radiogroup" aria-label="Where">${join([['New chat','message-circle'],['New thread in Pluto','code-xml'],[BOT.name+' follows it','bot'],[byId('c1').title,'message-circle']],([n,i],k)=>`<button type="button" class="option" role="radio" aria-checked="${k===shareTo}" data-act="shareTo:${k}">${i==='bot'?face():icon(i)}<span class="grow">${esc(n)}</span>${k===shareTo?icon('check'):''}</button>`)}</div><label class="askit"><input id="shareText" aria-label="Say what to do with it" placeholder="Say what to do with it">${btn('shareSend',icon('arrow-up'),'primary ib','Send')}</label></div></section></div>`
}
const welcome=(top,below,back='')=>`<div class="welcome">${status}${back?`<header>${ib('pairStep:'+back,'arrow-left','Back')}</header>`:''}${STARS}<div class="wtop">${top}</div><div class="wbelow">${below}</div>${TASKBAR}</div>`
let shareTo=0
function outside(what){
 const id=what.replace('pair:','')
 closeSheet(false)
 app.inert=true
 outsideAt().innerHTML=OUT[id]()
 outsideAt().className=ground==='Horizon'?'horizon':''
 const next=outsideAt().querySelector('input,.primary,button')
 next?.focus({preventScroll:true,focusVisible:false})
 for(const pre of outsideAt().querySelectorAll('.command'))pre.dataset.read='true'
}
function inside(){outsideAt().innerHTML='';app.inert=false}
let headsTimer
function headsUp(kind){
 clearTimeout(headsTimer)
 const el=$('#heads')
 el.innerHTML=kind==='test'?noticeCard('This is how Pluto calls you','Nothing waits: it was a test.'):waitNotice('w2')
 headsTimer=setTimeout(()=>el.innerHTML='',6000)
}
const outsideActs={
 pairStep:s=>{
  if(s==='check'&&$('#pairCode')&&$('#pairCode').value.replace(/\s/g,'').length<8){$('#pairCode').focus();return toast('The code has eight letters and digits.')}
  outside(s)
 },
 pairDone:()=>{inside();if(link!=='on')link='on';redraw()},
 shareTo:k=>{const say=$('#shareText').value;shareTo=Number(k);outside('share');$('#shareText').value=say},
 shareSend(){
  const say=$('#shareText').value.trim(),what='https://example.org/haze'
  inside()
  if(shareTo===2){place('bot');return follow({kind:'page',title:say||'What the haze of Pluto is made of',say:'example.org',at:now},"Je regarde cette page toutes les heures, et je ne t'écris que si elle change.")}
  if(shareTo===3)openItem('c1')
  else{if(shareTo===1&&tab!=='list')place('list');if(shareTo===0){if(tab!=='chats')place('chats');stack=[];route=roots.chats();draw()}else start('code')}
  // A draft of that page is not sent with it: it is there again afterwards.
  const k=key(),had=[drafts[k]||'',added[k]]
  delete added[k];setField((say?say+'\n':'')+what);send()
  drafts[k]=had[0];if(had[1])added[k]=had[1]
  if(key()===k)redraw()
 },
 ntOpen(id){inside();$('#heads').innerHTML='';waits.length?go({page:'waits',opened:id}):draw()},
 ntAnswer(action,id){
  const w=waits.find(w=>w.id===id),t=byId(w.thread)
  if(refused())return
  const told=action==='allow'?'Allowed once':'Declined'
  answered[id]={title:esc(w.title),text:noticeText(w,true),cmd:w.cmd,told}
  Object.assign(t,{state:action==='allow'?'works':'rest',line:action==='allow'?'Running '+w.cmd:told,did:`${told}: ${asks(w)}`,at:Date.now()})
  waits=waits.filter(q=>q!==w)
  for(const at of all('#outside .nt, #heads .nt'))if(at.querySelector(`[data-act$=":${id}"]`))at.outerHTML=waitNotice(id)
  if(!outsideAt().innerHTML)redraw()
  toast(told+'.')
 }
}
