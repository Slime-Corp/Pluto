// What belongs to a thread beyond its messages, one press away in the sidebar: its changes, its agents, its pull request,
// what fills it. And what is done with a whole conversation: a long press on its line.
const {KIDS,ASIDE,PRS}=window.DATA
const kidsOf=id=>KIDS[id]||[]
const kidState=k=>k.wait&&k.state==='waits'&&!waits.some(w=>w.id===k.wait)?'works':k.state
const atWorkKids=id=>byId(id)?.stopped?[]:kidsOf(id).filter(k=>kidState(k)!=='rest')
const span=at=>{const s=Math.floor((now-at)/1000);return s<60?s+' s':Math.floor(s/60)+' min'}
const kidRow=(id,k)=>btn(`kid:${id}:${kidsOf(id).indexOf(k)}`,`${kidState(k)==='rest'?icon('circle-check'):mark(kidState(k))}<div class="grow"><b>${esc(k.name)}</b><span>${esc(k.line)}</span></div>${markOf(k.model)}<time>${k.took||span(k.at)}</time>`,'kid '+(k.of?'under':''))
const kidCards=t=>{const l=atWorkKids(t.id);return l.length?`<section class="kids">${join(l,k=>kidRow(t.id,k))}</section>`:''}
const coded=s=>s.replaceAll('<c>','<code>').replaceAll('</c>','</code>')
function agents(id){
 const l=kidsOf(id),on=l.filter(k=>kidState(k)!=='rest'),off=l.filter(k=>kidState(k)==='rest'),beside=ASIDE[id]||[]
 const part=(name,list)=>list.length?`<h3 class="day">${name}</h3>${join(list,k=>kidRow(id,k))}`:''
 return part('At work',on)+part('Done',off)+(l.length?'':'<p class="note">No subagent has worked on this thread.</p>')+`<h3 class="day">Beside the thread</h3>${join(beside,(q,i)=>btn(`aside:${id}:${i}`,icon('message-circle')+`<div class="grow"><b>${esc(q.says[0]?.[1]||'A new question')}</b><span>${esc(q.says[1]?.[1]||'It knows the thread, and adds nothing to it')}</span></div>`,'kid'))}${btn('askBeside:'+id,icon('plus')+`<div class="grow">Ask beside it<small>It knows the thread, and adds nothing to it</small></div>`,'option')}`
}
// Git, one step at a time: the button says the next one, and leaves once nothing is left.
const GIT={t1:{on:'main',files:DIFF.length,say:'Keep the list in place when the link comes back'},t2:{on:'a2-timeline',tree:true},t11:{on:'main',files:6,say:'Go to the thread used last with Ctrl+Tab'}}
const gitOf=id=>GIT[id]??={on:'main'}
const prOf=id=>PRS.find(p=>p.thread===id)
const prSay=p=>p.merged?'Merged':p.auto?'Merges when ready':p.checks.some(c=>c[1]==='bad')?'A check fails':p.notes.some(n=>!n.done)?'A remark to answer':p.checks.some(c=>c[1]==='works')?'Checks run':'Ready to merge'
function prPage(){
 const p=prOf(route.id),bad=p.checks.some(c=>c[1]==='bad')
 return `<h2 class="prname">${esc(p.title)}</h2><p class="total">${icon(p.merged?'git-merge':'git-pull-request-arrow')}${p.n}, from ${esc(p.on)} into main</p><h3 class="day">Checks</h3>${join(p.checks,([n,s,t])=>`<div class="check ${s}">${s==='works'?mark('works'):icon(s==='ok'?'circle-check':'x')}<span class="grow">${n}</span><small>${s==='works'?'Running':t}</small></div>`)}${bad?btn('prFix:'+p.n,'Let the agent repair it','choice'):''}
 ${p.notes.length?`<h3 class="day">Remarks</h3>${join(p.notes,(n,i)=>`<section class="remark"><small><b>${n.by}</b><code>${n.where}</code></small><p>${esc(n.text)}</p>${n.done?`<small>${icon('check')}Given to the agent</small>`:btn(`prNote:${p.n}:${i}`,'Give it to the agent','choice')}</section>`)}`:''}`
}
// The decision stays above the field, however long the checks and the remarks are.
function prEnd(){
 const p=prOf(route.id),bad=p.checks.some(c=>c[1]==='bad'),busy=p.checks.some(c=>c[1]==='works')||p.notes.some(n=>!n.done)
 return `<div class="pinned">${p.merged?'<p class="note">Merged. Its branch can go.</p>':`<div class="decisions">${btn('elsewhere:GitHub','Open on GitHub','choice')}${btn('prMerge:'+p.n,p.auto?'Do not merge':bad||busy?'Merge when ready':sure==='pr'+p.n?'Yes, merge into main':'Merge','primary')}</div>${p.auto?'<p class="note">It is merged as soon as every check passes and each remark is answered.</p>':''}`}</div>`
}
// How full a conversation is, and what is left of the plan.
const full={t1:312},fill=id=>full[id]??=40+([...id].reduce((n,c)=>n*31+c.charCodeAt(0),7)%420)
const ring=n=>{const c=2*Math.PI*6.4;return `<svg class="ring" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6.4"/><circle class="v" cx="8" cy="8" r="6.4" stroke-dasharray="${(c*n/100).toFixed(2)} ${c.toFixed(2)}" transform="rotate(-90 8 8)"/></svg>`}
const PLAN={claude:[['Session limit',96,'Resets at 14:20'],['Weekly limit',41,'Resets Monday at 09:00']],codex:[['Session limit',29,'Resets at 16:05'],['Weekly limit',18,'Resets Thursday at 11:30']],grok:[['Weekly limit',12,'Resets tomorrow at 08:00']],opencode:[]}
const gauge=(name,said,n,after)=>`<section class="quota"><p><b>${name}</b><span>${said}</span></p><progress class="${n>90?'near':''}" value="${n}" max="100" aria-label="${name}, ${said}"></progress><small>${after}</small></section>`
const limits=id=>join(PLAN[id],([n,v,when])=>gauge(n,v+' % used',v,when))||'<p class="note">Paid as you go: no limit to show.</p>'
function context(){
 const k=fill(route.id),a=byId(route.id).agent
 sheet('Context and limits',gauge('Context',`${k}k of 1M`,k/10,`${800-k}k until auto-compact`)+btn('compact','Compact session','choice wide')+`<h3 class="day brandhead">${icon(AGENTS[a][2])}${AGENTS[a][0]}</h3>`+limits(a))
}
// The first lines of a thread's sidebar.
function threadSide(){
 const t=route.page==='conversation'&&byId(route.id)
 if(tab!=='list'||!t?.project)return ''
 const g=gitOf(t.id),p=prOf(t.id),l=kidsOf(t.id),on=atWorkKids(t.id).length,n=Math.round(fill(t.id)/10)
 const line=(act,i,name,say,end='',here)=>btn(act,(i.startsWith('<')?i:icon(i))+`<div class="grow"><b>${name}</b><span>${say}</span></div>${end}`,'entry'+(route.view===here&&here?' selected':''))
 return `<div class="ofthread">${g.files?line('changes','file-diff','Changes',g.files+' files, not committed',t.id==='t1'?changed():'','changes'):''}${p?line('pr','git-pull-request-arrow','Pull request '+p.n,prSay(p),'','pr'):''}${line('agents:'+t.id,'bot','Agents',on?`${on} at work`:l.length?`${l.length} done`:'None, and ask beside it',on?mark('works'):'')}${line('context',ring(n),'Context',n+' % full')}</div>`
}
// --- A long press on a conversation's line, in a list or in the sidebar -----------------------------------------------
const NAPS=['In 1 hour','This evening','Tomorrow','Next week']
const CPS=[{id:'cp1',name:'Voyage à Lisbonne',say:'Nous sommes deux, avec un petit budget. On marche beaucoup, on évite les files. Donne les prix en euros.',files:['billets.pdf','budget.ods'],keeps:['Départ le 14 mai, retour le 18','Logement déjà réservé à Graça','Pas de fruits de mer']}]
for(const [id,title,s] of [['c21','Que voir en quatre jours sans courir ?',5200],['c22','Aller à Sintra : train ou excursion ?',86000]])CHATS.push({id,title,day:'',at:now-s*1000,proj:'cp1'})
CHATS.find(c=>c.id==='c10').proj='cp1'
T.find(t=>t.project==='slime'&&t.state==='rest').wakes='when its build of 40 minutes ends'
let heldRow=null,sure='',sureAt=0,unlocked=false
function rowActs(id){
 const t=byId(id),a=(act,i,name,cls='')=>btn(act,icon(i)+name,'option '+cls),last=a('remove:'+id,'trash-2',sure===id?'Delete for good':'Delete…',sure===id?'bad':'')
 if(!t.project)return a('rename:'+id,'pencil','Rename')+a('bellOf:'+id,t.bell?'check':'bell','Tell me when it answers')+a('moveTo:'+id,t.proj?'undo-2':'folder',t.proj?'Take out of its project':'Move to a project')+a('copyOf:'+id,'git-fork','Go on in a copy')+a('lockUp:'+id,t.lock?'lock-open':'lock',t.lock?'Take out of the locked ones':'Lock it away')+last
 return a('rename:'+id,'pencil','Rename')+a('pinUp:'+id,t.pin?'pin-off':'pin',t.pin?'Unpin':'Pin to the top')+a('unread:'+id,'circle-dot','Mark as unread')+(t.nap?a('wakeUp:'+id,'alarm-clock-off','Bring it back'):a('nap:'+id,'alarm-clock','Put away…'))+a('copyOf:'+id,'git-fork','Go on in a copy')+a('archive:'+id,'archive','Archive')+last
}
function liftRow(el,y){
 const id=el.dataset.act.slice(5),fromSide=!!el.closest('.side'),P=phone.getBoundingClientRect(),r=el.getBoundingClientRect(),copy=el.cloneNode(true)
 el.classList.remove('held')
 heldRow={id,fromSide};sure=''
 lay(`<div class="peek" role="dialog" aria-modal="true" aria-label="${esc(byId(id).title)}"><div class="lifted line"></div><div class="acts wideacts">${rowActs(id)}</div></div>`)
 const up=$('.lifted'),acts=$('.acts')
 copy.inert=true;copy.classList.remove('selected');up.append(copy)
 const left=Math.max(12,r.left-P.left)
 up.style.cssText=`left:${left}px;width:${Math.min(r.width,P.width-left-12)}px`
 const top=Math.max(44,Math.min(r.top-P.top,P.height-acts.offsetHeight-up.offsetHeight-54))
 up.style.top=top+'px';acts.style.top=top+up.offsetHeight+10+'px';acts.style.left=left+'px'
 lifted=true
 acts.querySelector('button').focus({preventScroll:true,focusVisible:y===undefined})
}
// Done with it: the list, or the sidebar, comes back as it was.
function afterRow(say,back){
 const side=heldRow?.fromSide
 heldRow=null
 closeSheet(false)
 if(route.page==='conversation'&&!byId(route.id)){stack=[];route=roots[tab]()}
 redraw()
 if(side)openSide()
 if(say)back?undo(say,()=>{back();redraw()}):toast(say)
}
const lists=()=>[created,T,CHATS]
// What was archived is found in the settings, under Storage.
const olds=[]
function takeOut(id,say,back){
 const l=lists().find(l=>l.some(t=>t.id===id)),i=l.findIndex(t=>t.id===id),[t]=l.splice(i,1),had=waits
 waits=waits.filter(w=>w.thread!==id)
 afterRow(say,()=>{l.splice(i,0,t);waits=had;back?.()})
}
const setOn=(id,prop,value,say)=>{const t=byId(id),was=t[prop];t[prop]=value;afterRow(say,()=>{t[prop]=was})}
// --- Versions of an answer: another model, or the question changed. Each one is kept. -----------------------------------
const VERS={}
const SECOND=ask=>ask===CHAT.ask?{head:"À cause de leur taille, pas de leur couleur. Un grain bien plus petit que la longueur d'onde renvoie surtout le bleu.",body:[['p',"C'est ce qui bleuit la fumée d'une cigarette, faite elle aussi de grains très fins. Ceux de Pluton sont rougeâtres vus en masse, mais isolés dans l'air ils dévient le bleu environ quatre fois plus que le rouge."],['p',"Le soleil derrière la planète renforce l'effet : la sonde a vu la lumière qui traverse la brume, pas celle qui rebondit sur le sol."]]}:{head:'',body:[['p','This prototype has no answer written for this message.']]}
const firstOf=id=>id==='c1'?{ask:CHAT.ask,head:CHAT.head,body:CHAT.body,by:'Opus 5.6',first:true}:{...TALKS[id],by:'Opus 5.6'}
const versOf=id=>VERS[id]??={at:0,l:[firstOf(id)]}
const pager=id=>{const v=VERS[id];return v?.l.length>1?`<div class="pages">${btn('ver:-1',icon('chevron-left'),'ib','The version before')}<span aria-live="polite">${v.at+1} / ${v.l.length}</span>${btn('ver:1',icon('chevron-right'),'ib','The next version')}<small>${esc(v.l[v.at].by)}</small></div>`:''}
function answerAgain(ask,by){
 const id=route.id,v=versOf(id),mine={ask,by,wait:true}
 v.l[v.at].after=sent[id]||[];sent[id]=[]
 v.l.push(mine);v.at=v.l.length-1;redraw();$('main').scrollTop=0
 setTimeout(()=>{Object.assign(mine,{wait:false},SECOND(ask));if(route.id===id&&!sheetOpen())redraw()},1300)
}
let changing=null,reading=null,brief=false
const crewActs={
 kid(id,i){
  const k=kidsOf(id)[i],s=kidState(k)
  sheet(esc(k.name),`<p class="total">${markOf(k.model)}${k.model}, ${k.used}${k.took?', '+k.took:''}</p>${message(esc(k.ask),true)}<ol class="steps">${join(k.did,([i,t,d])=>`<li><i class="spot">${icon(i)}</i><div class="grow"><b>${t}</b><p>${esc(d)}</p></div></li>`)}</ol><div class="prose">${join(k.say,t=>`<p>${coded(t)}</p>`)}</div>${s==='rest'?'':`<p class="running">${mark(s)}<span class="grow">${esc(s==='waits'?'It waits for your answer, in the thread':k.line)}</span><time>${span(k.at)}</time></p>`}<p class="note">It answers to the agent that started it. To change its work, write in the thread.</p>${s==='rest'?'':btn(`kidStop:${id}:${i}`,'Stop it','choice wide')}`,'tall')
 },
 kidStop(id,i){if(refused())return;Object.assign(kidsOf(id)[i],{state:'rest',line:'Stopped by you',took:span(kidsOf(id)[i].at)});closeSheet(false);redraw();toast('Stopped. The thread goes on.')},
 agents:id=>sheet('Agents',agents(id),'tall'),
 aside(id,i){const q=ASIDE[id][i];sheet('Beside the thread',`<div class="besides">${join(q.says,([w,t])=>w==='you'?message(esc(t),true):`<div class="prose"><p>${esc(t)}</p></div>`)||'<p class="note">It knows all that the thread knows. What you say here stays here.</p>'}</div>${q.says.length>1?btn(`giveIt:${id}:${i}`,icon('corner-left-up')+'Give it to the thread','choice'):''}<label class="askit"><input id="besideText" aria-label="Ask beside the thread" placeholder="Ask beside the thread">${btn(`besideSend:${id}:${i}`,icon('arrow-up'),'primary ib','Send')}</label>`,'tall');sheetKeys()},
 askBeside(id){(ASIDE[id]??=[]).push({says:[]});crewActs.aside(id,ASIDE[id].length-1);$('#besideText').focus()},
 besideSend(id,i){const v=$('#besideText').value.trim();if(!v||refused())return;ASIDE[id][i].says.push(['you',v],['it','This prototype has no answer written for this message.']);crewActs.aside(id,i)},
 giveIt(id,i){const q=ASIDE[id][i];write(`> ${q.says.at(-1)[1]}\n`)},
 pr:()=>route.view==='pr'?closeSheet():go({...route,view:'pr'}),
 prFix(n){if(refused())return;const p=PRS.find(p=>p.n==n),t=byId(p.thread);p.checks=p.checks.map(c=>c[1]==='bad'?[c[0],'works','']:c);Object.assign(t,{state:'works',at:Date.now(),line:'Repairing the check that fails'});redraw();toast('The agent is on it.')},
 prNote(n,i){if(refused())return;PRS.find(p=>p.n==n).notes[i].done=true;redraw();toast('Given to the agent.')},
 prMerge(n){
  if(refused())return
  const p=PRS.find(p=>p.n==n),ready=!p.checks.some(c=>c[1]!=='ok')&&!p.notes.some(n=>!n.done)
  if(!ready)p.auto=!p.auto
  else if(sure==='pr'+n&&performance.now()-sureAt<350)return
  else if(sure!=='pr'+n){sure='pr'+n;sureAt=performance.now();setTimeout(()=>{if(sure==='pr'+n){sure='';if(route.view==='pr'&&!sheetOpen())redraw()}},5000)}
  else{sure='';p.merged=true}
  redraw()
 },
 elsewhere:n=>toast(`${n} opens beside Pluto.`),
 context,
 compact(){if(refused())return;closeSheet();full[route.id]=48;toast('Session compacted')},
 commit(){
  const g=gitOf(route.id)
  sheet('Commit',`<label>What changed<input id="commitText" autocomplete="off" value="${esc(g.say)}"></label>${line({...flip('On a new branch',false,g.apart?'Then opens a pull request':'Now on '+g.on)})}<div class="decisions">${btn('commitDo:keep','Commit','choice')}${btn('commitDo:push',val('On a new branch',false)?'Commit and open a pull request':'Commit and push','primary')}</div>`);sheetKeys()
 },
 commitDo(how){
  if(refused())return
  const g=gitOf(route.id),apart=val('On a new branch',false),id=route.id
  g.say=$('#commitText').value.trim()||g.say
  if(apart)g.on=g.say.toLowerCase().replace(/[^a-z0-9]+/g,'-').split('-').slice(0,5).join('-')
  g.files=0;chose['On a new branch']=false
  if(apart&&how==='push')PRS.push({n:129,thread:id,project:byId(id).project,title:g.say,on:g.on,at:now,checks:[['Linux','works',''],['Windows','works','']],notes:[]})
  closeSheet(false);if(route.view)route=stack.pop();draw()
  toast(how==='keep'?`Committed on ${g.on}.`:apart?'Pull request 129 is open.':`Committed, and pushed to ${g.on}.`)
 },
 rename(id){sheet('Rename',`<input id="newName" aria-label="Name of the conversation" value="${esc(byId(id).title)}">${btn('renamed:'+id,'Keep this name','primary wide')}`);sheetKeys();$('#newName').focus();$('#newName').select()},
 renamed(id){const v=$('#newName').value.trim();if(v)byId(id).title=v;afterRow()},
 pinUp:id=>setOn(id,'pin',!byId(id).pin),
 unread:id=>setOn(id,'state','unread','Marked as unread.'),
 nap:id=>{$('.acts').innerHTML=`<small>Put away until</small>`+join(NAPS,(n,i)=>btn(`napAt:${id}:${i}`,icon('alarm-clock')+n,'option'))},
 napAt:(id,i)=>setOn(id,'nap',NAPS[i],'Put away: '+NAPS[i].toLowerCase()+'.'),
 wakeUp:id=>setOn(id,'nap',null),
 bellOf:id=>setOn(id,'bell',!byId(id).bell,byId(id).bell?'It answers without a sound.':'You will be told when it answers.'),
 moveTo:id=>byId(id).proj?setOn(id,'proj','','Out of its project.'):CPS.length===1?setOn(id,'proj',CPS[0].id,'Moved to '+CPS[0].name+'.'):sheet('Move to',join(CPS,p=>btn(`movedTo:${id}:${p.id}`,icon('folder')+esc(p.name),'option'))),
 movedTo:(id,p)=>setOn(id,'proj',p,'Moved.'),
 lockUp:id=>{unlocked=false;setOn(id,'lock',!byId(id).lock,byId(id).lock?'Back in the list.':'Locked. It is out of the list and of the search.')},
 archive(id){const t=byId(id);olds.unshift(t);takeOut(id,'Archived.',()=>olds.splice(olds.indexOf(t),1))},
 unarchive(id){const i=olds.findIndex(t=>t.id===id),[t]=olds.splice(i,1);created.unshift(t);redraw();toast('Back in its list.')},
 remove(id){if(sure===id&&performance.now()-sureAt<350)return;if(sure!==id){sure=id;sureAt=performance.now();const b=$(`[data-act="remove:${id}"]`);b.classList.add('bad');b.innerHTML=icon('trash-2')+'Delete for good';return}sure='';takeOut(id,'Deleted.')},
 copyOf(id){const t=byId(id),n={...t,id:'draft'+(++serial),title:t.title+', copy',state:t.project?'rest':t.state,at:Date.now(),day:'Today',pin:false,like:t.like||id,copied:id};created.unshift(n);sent[n.id]=[...sent[id]||[]];heldRow=null;closeSheet(false);openItem(n.id);toast('A copy that goes on from here.')},
 unlock(){sheet('Locked chats',`<div class="finger">${btn('unlocked',icon('fingerprint-pattern'),'','Use your fingerprint')}<p>Your fingerprint, or the phone’s code</p></div>`)},
 unlocked(){unlocked=true;closeSheet(false);openSide()},
 ver(d){const v=VERS[route.id],to=Math.max(0,Math.min(v.l.length-1,v.at+Number(d)));if(to===v.at)return;v.l[v.at].after=sent[route.id]||[];v.at=to;sent[route.id]=v.l[to].after||[];redraw()},
 againWith(m){closeSheet(false);if(refused())return;answerAgain(versOf(route.id).l[versOf(route.id).at].ask,m)},
 temp(){brief=!brief;redraw()},
 cproject:id=>{closeSheet(false);go({page:'cproject',id})},
 newProject(){sheet('New chat project',`<label>Its name<input id="cpName" autocomplete="off" placeholder="A trip, a course, a house"></label>${btn('cpMake','Make it','primary wide')}`);sheetKeys();$('#cpName').focus()},
 cpMake(){const name=$('#cpName').value.trim();if(!name)return $('#cpName').focus();const id='cp'+(++serial);CPS.unshift({id,name,say:'',files:[],keeps:[]});closeSheet(false);go({page:'cproject',id})},
 cpSay(){const p=CPS.find(p=>p.id===route.id);asking={cp:p};sheet('Instructions',`<label>What every chat here should know or do<textarea id="cpText" rows="6">${esc(p.say)}</textarea></label>${btn('cpSaid','Keep','primary wide')}`)},
 cpSaid(){asking.cp.say=$('#cpText').value.trim();closeSheet(false);redraw()},
 cpDrop(what,i){const p=CPS.find(p=>p.id===route.id),[v]=p[what].splice(i,1);redraw();undo(what==='files'?'Taken out.':'Forgotten.',()=>{p[what].splice(i,0,v);redraw()})},
 cpFile(){const p=CPS.find(p=>p.id===route.id);p.files.push(`Document ${p.files.length+1}.pdf`);redraw()},
 cpNew(){const id=route.id;tab==='chats'||enter('chats');stack=[here()];route={page:'new',kind:'chat',proj:id};draw();$('textarea').focus()}
}
function cprojectPage(){
 const p=CPS.find(p=>p.id===route.id),own=threads().filter(t=>t.proj===p.id&&!t.lock)
 return `<header>${sideButton()}${back()}<h1 class="clip">${esc(p.name)}</h1>${counter()}</header><main class="under">${join(own,row)||'<p class="note">No chat yet.</p>'}<h2 class="day">Instructions</h2>${btn('cpSay',`<div class="grow">${p.say?esc(p.say):'What every chat here should know or do'}</div>`+icon('chevron-right'),'option')}<h2 class="day">Files</h2>${join(p.files,(f,i)=>`<div class="follow">${icon('file-text')}<div class="grow">${esc(f)}</div>${ib(`cpDrop:files:${i}`,'x','Remove '+f)}</div>`)}${btn('cpFile',icon('plus')+'Add a file','option')}<h2 class="day">What it kept</h2>${join(p.keeps,(f,i)=>`<div class="follow"><div class="grow">${esc(f)}</div>${ib(`cpDrop:keeps:${i}`,'x','Forget: '+f)}</div>`)||'<p class="note">Nothing yet.</p>'}</main><div class="fab">${btn('cpNew',icon('plus')+'New chat here','primary create')}</div>`
}
