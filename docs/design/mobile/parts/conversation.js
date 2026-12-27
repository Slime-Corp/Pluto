let texts=[]
const meta=(a,b)=>`<span class="delta"><em>+${a}</em> −${b}</span>`
const clock=()=>new Date(now).toLocaleTimeString('en-GB',{hour:'2-digit',minute:'2-digit'})
const withFiles=files=>files?.length?`<div class="sentfiles">${join(files,([i,name])=>`<span>${icon(i)}${esc(name)}</span>`)}</div>`:''
function message(text,own=false,after=''){
 const id=texts.push({text,own})-1
 return `<article data-message="${id}" tabindex="0" class="${own?'mine':'answer'}"><div class="prose">${text}</div>${after}</article>`
}
const spoken=s=>route.page==='bot'?bubble(typeof s==='string'?{you:s}:s):typeof s==='string'?message(esc(s),true):s.you!==undefined?message(withFiles(s.files)+esc(s.you),true):message(esc(s.it))
const messages=id=>join(sent[id]||[],spoken)
function block([kind,data,rows]){
 if(kind==='h')return `<h3>${data}</h3>`
 if(kind==='l')return `<ul>${join(data,t=>`<li>${t}</li>`)}</ul>`
 if(kind==='code')return `<div class="snippet"><small>${data.name}${ib('codecopy','copy','Copy code')}</small><pre tabindex="0">${esc(data.text)}</pre></div>`
 if(kind==='t')return `<table><thead><tr>${join(data,s=>`<th>${s}</th>`)}</tr></thead><tbody>${join(rows,r=>`<tr>${join(r,s=>`<td>${s}</td>`)}</tr>`)}</tbody></table>`
 return `<p>${data.replaceAll('<s>','<sup>').replaceAll('</s>','</sup>').replaceAll('<c>','<code>').replaceAll('</c>','</code>').replaceAll('<x>',' <code>').replaceAll('</x>','</code>')}</p>`
}
// The changes of the whole thread, a page of their own opened from the sidebar: a file, then its lines.
const changed=()=>meta(...['add','del'].map(k=>DIFF.reduce((n,f)=>n+f[k],0)))
function changes(){
 return `<p class="total">${DIFF.length} files ${changed()}${ib('findFile','search','Find a file')}</p>`+join(DIFF,(f,i)=>{
  const cut=f.path.lastIndexOf('/')
  return `<details class="file" ${i?'':'open'}><summary><div class="grow"><b>${esc(f.path.slice(cut+1))}</b><small>${esc(f.path.slice(0,cut))}${f.isNew?' · new':''}</small></div>${meta(f.add,f.del)}</summary>${join(f.hunks,([label,lines])=>`<small class="hunk">${esc(label.replace('@@ ',''))}</small>`+diff(lines))}</details>`
 })
}
function diff(lines){
 return `<pre tabindex="0" class="diff"><div>${join(lines,([sign,n,text])=>`<span class="${sign==='+'?'add':sign==='-'?'del':''}"><i>${n}</i><i>${sign==='-'?'−':sign}</i>${esc(text)}</span>`)}</div></pre>`
}
// All the agent did for one message, in one line; a press opens it step by step.
const turnsOf=id=>{const t=byId(id),l=(t?.like||id)==='t1'?MAIN:TURNS[t?.like||id];return l&&t?.upto!==undefined?l.slice(0,t.upto):l}
function workLine(turn,n){
 if(!turn.steps.length)return ''
 const f=turn.facts
 const say=f?`Worked ${f.time}`:turn.steps[0][1]+', '+turn.steps.at(-1)[1].toLowerCase()
 return btn('work:'+n,`${icon('list-checks')}<span class="clip">${say}</span>${icon('chevron-right')}`,'work',say+'. See each step')
}
function work(n){
 const turn=turnsOf(route.id)[n],f=turn.facts
 const steps=join(turn.steps,([i,title,detail,runs])=>`<li><i class="spot">${icon(i)}</i><div class="grow"><b>${title}</b><p>${esc(detail)}</p>${runs?join(runs,([cmd,time,out,code])=>`<details class="run"><summary>${code?mark('failed'):icon('check')}<code>${esc(cmd)}</code><time>${time}</time></summary><pre tabindex="0">${esc(out)}</pre></details>`):''}</div></li>`)
 sheet('What it did',(f?`<p class="total">${f.time} · ${f.files} files ${meta(f.add,f.del)} · ${f.cmds} commands</p>`:'')+`<ol class="steps">${steps}</ol>`,'tall')
}
// Stopped by hand: what was done stays, and one press goes on from there.
const goOn=t=>t.stopped&&t.state==='rest'?btn('resume',icon('play')+'Continue','goon'):''
function atWork(turn,t){
 const done=turn.plan.filter(([k])=>k==='done').length
 return `<section class="plan ${t.stopped?'stopped':''}"><header><b>${t.stopped?'Stopped at step':'Step'} ${done+1} of ${turn.plan.length}</b><time>48 s</time></header><div class="bar" aria-hidden="true">${join(turn.plan,([k])=>`<i class="${k}"></i>`)}</div><ol>${join(turn.plan,([k,say])=>`<li class="${k}">${k==='done'?icon('check'):(k==='now'&&t.stopped?icon('stop-square'):mark(k==='now'?'works':'rest'))}${say}</li>`)}</ol>${goOn(t)}</section>`
}
function thread(t){
 const turns=turnsOf(t.id)
 if(route.view==='changes')return changes()
 if(route.view==='pr')return prPage()
 if(route.loading)return bones()
 const ends=kidCards(t)+planned(t)+failed(t)
 if(!turns){
  const w=waits.find(r=>r.thread===t.id)
  return copiedFrom(t)+message(withFiles(t.with)+esc(t.asked||t.title),true)+ends+(w?card(w):t.state==='works'?running(t):t.state==='failed'||t.planned||!t.line?'':message(esc(t.line)))+goOn(t)
 }
 return copiedFrom(t)+join(turns,(turn,n)=>message(esc(turn.ask),true)+(turn.live?atWork(turn,t)+workLine(turn,n):workLine(turn,n)+message(`<div class="lead">${turn.head}</div>${join(turn.body,block)}`)))+ends
}
const sourceButton=()=>btn('sources',icon('globe')+'4 sources'+icon('chevron-right'),'source')
const used=()=>`<details><summary>What it used and kept</summary>${join(Object.values(CHAT.used),s=>`<p>${s}</p>`)}</details>`
// A chat's first turn may hold several versions; what was said after it follows.
function chatView(t){
 const from=t.like||t.id
 if(t.duel)return message(esc(t.title),true)+duel(t)
 if(!TALKS[from]&&from!=='c1')return (t.temp?'<p class="note">It leaves the list when you open another one, and nothing in it is remembered.</p>':'')
 const v=VERS[t.id]?.l[VERS[t.id].at]||firstOf(from)
 const you=message(esc(v.ask),true),said=v.wait?`<p class="running" role="status">${mark('works')}<span class="grow">${esc(v.by)} answers</span></p>`:message(`${v.head?`<div class="lead">${v.head}</div>`:''}${join(v.body,block)}`,false,v.first&&from==='c1'?used()+sourceButton():'')
 return copiedFrom(t)+you+said+pager(t.id)
}
const copiedFrom=t=>t.copied?btn('open:'+t.copied,icon('git-fork')+`<span class="clip">Goes on from ${esc(byId(t.copied)?.title||'a conversation that was deleted')}</span>`,'work'):''
const stoppable=()=>isCode()&&!route.reply&&byId(route.id)?.state==='works'
function composer(){
 if(dictation)return dictationBar()
 if(live?.key===key())return liveBar()
 const m=modelName(),draft=drafts[key()]||''
 return `${aboveField()}<div id="composer">${changing?.key===key()?`<div class="chips">${btn('dropChange',icon('pencil')+'You change your message'+icon('x'),'chip')}</div>`:''}${chips()}<textarea rows="1" aria-label="Message" placeholder="${route.reply?'Do this instead…':route.page==='bot'?`Write to ${BOT.name==='Bot'?'your bot':esc(BOT.name)}…`:route.page==='make'?esc(kindNow().hint||'What is it for?')+'…':route.page==='piece'?'Ask for a change…':isCode()?'Message the agent…':'Ask anything…'}">${esc(draft)}</textarea><div class="tools">${ib('plus','plus','Add')}${btn('model',modelFace(),'model',(drawing()?'Who draws: ':'Who answers: ')+m)+btn('effort',effortFace(),'effort','Reasoning effort: '+effort()+(quick()?', fast mode':''))}${ib('dictate','mic','Dictate')}${canTalk()?btn('live',icon('audio-lines'),'primary ib','Talk, live'):''}${stoppable()?btn('stop',icon('stop-square'),'primary ib','Stop the agent'):''}${btn('send',icon('arrow-up'),'primary ib','Send')}</div></div>`
}
// A new chat or thread and an open one share the page. A chat has no way back: its list is in the sidebar.
function conversation(){
 const t=byId(route.id), fresh=route.page==='new',code=isCode()
 const under=t?.project?PROJECTS[t.project][0]:t?.temp?'Not kept':esc(CPS.find(p=>p.id===t?.proj)?.name||''),small=under?`<small><span class="clip">${under}</span></small>`:''
 const g=t&&gitOf(t.id),step=route.view==='changes'&&g.files?btn('commit','Commit','choice'):''
 const title=route.view?`<div class="grow"><strong>${route.view==='pr'?'Pull request':'Changes'}</strong><small><span class="clip">${esc(t.title)}</span></small></div>`:fresh?(code?'New thread':esc(CPS.find(p=>p.id===route.proj)?.name||'Chat')):`<div class="grow"><strong class="clip">${esc(t.title)}</strong>${small}</div>`
 const lead=sideButton()+(stack.length?back():fresh?'':'<i class="gap"></i>')
 const middle=fresh?`<div class="blank">${code?reel():logo('pluto')+`<h1>${brief?'A chat that is not kept':'How can I help?'}</h1>`+(brief?'<p class="note">It leaves the list when you open another one, and nothing in it is remembered.</p>':'')}</div>`:code?thread(t):chatView(t)
 return `<header>${lead}${fresh?`<h1>${title}</h1>`:title}${step}${step?'':counter()}${fresh&&!code?btn('temp',icon('message-square-dashed'),'ib'+(brief?' selected':''),brief?'Temporary chat, on':'Temporary chat, off'):''}</header>${fresh?STARS:''}<main class="${code&&!fresh?'thread':''}">${middle}${route.view?'':messages(key())}${t&&!route.view&&turnsOf(t.id)&&waits.some(w=>w.thread===t.id)?card(waits.find(w=>w.thread===t.id)):t?.did&&!route.view&&turnsOf(t.id)?`<p class="did">${icon('check')}${esc(t.did)}</p>`:''}</main>${route.view==='pr'?prEnd():''}${composer()}`
}
