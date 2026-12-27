const {T,PROJECTS,AGENTS,MAIN,DIFF,CHAT,CHATS,TURNS,WAITS,QUOTAS,TALKS,ARTS}=window.DATA
const $=s=>document.querySelector(s), all=s=>Array.from(document.querySelectorAll(s))
const esc=s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
// A project without a drawing shows its first letter.
const icon=k=>icons[k]||'', logo=k=>logos[k]?`<img class="logo" alt="" src="${logos[k]}">`:`<i class="logo letter">${k==='_'?icon('folder'):esc((PROJECTS[k]?.[0]||'?')[0].toUpperCase())}</i>`
const btn=(action,text,cls='',label='')=>`<button type="button" class="${cls}" data-act="${esc(action)}" ${label?`aria-label="${esc(label)}" title="${esc(label)}"`:''}>${text}</button>`
const tabBtn=(action,text,on)=>btn(action,text,on?'selected':'').replace('<button ',`<button aria-pressed="${on}" `)
const ib=(a,i,l)=>btn(a,icon(i),'ib',l)
const join=(list,fn)=>list.map(fn).join('')
const age=t=>{let s=Math.floor((now-t.at)/1000);return s<60?'now':s<3600?Math.floor(s/60)+'m':s<86400?Math.floor(s/3600)+'h':Math.floor(s/86400)+'d'}
const threads=()=>[...created,...T,...CHATS], byId=id=>threads().find(t=>t.id===id)
const labels={waits:'Waits for you',works:'At work',failed:'Failed',unread:'Unread',rest:'At rest'}
const mark=s=>`<i class="mark ${s}" role="img" aria-label="${labels[s]}">${s==='waits'?'!':''}</i>`
const places={chats:['message-circle','Chat'],list:['code-xml','Code'],bot:['bot','Bot'],library:['blocks','Library']}
// A profile may show Code alone, or Chat alone. What waits in the other still calls, and its place is back while one is in it.
const put=()=>({'Code alone':'chats','Chat alone':'list'})[val('Places','')]
const shownPlaces=()=>Object.entries(places).filter(([k])=>k!==put()||k===tab)
const dock=()=>`<nav class="dock" aria-label="Places">${join(shownPlaces(),([k,[i,name]])=>`<button type="button" data-act="place:${k}" ${k===tab?'class="selected" aria-current="page"':''}>${k==='bot'?face():icon(i)}<span>${name}</span></button>`)}</nav>`
// At the top left on every page that has it, before Back: always under the same finger.
const sideButton=()=>wide()?'':ib('side','panel-left','Open the sidebar')
const back=()=>ib('back','arrow-left','Back'), search=()=>ib('search','search','Search')
const counter=()=>waits.length?btn('waits',mark('waits')+waits.length,'count','What waits for you, '+waits.length):''
function banner(){
 if(!waits.length)return ''
 return btn('waits',mark('waits')+`<span class="grow">What waits for you</span><strong>${waits.length}</strong>`+icon('chevron-right'),'banner')
}
const excerpt=t=>t.line||t.preview||(TALKS[t.id]||CHAT).head
const agentIcon=t=>icon(AGENTS[t.agent][2])
function row(t){
 const code=!!t.project
 const extra=t.pin?icon('pin'):t.lock?icon('lock'):t.paused?icon('pause'):t.wakes&&t.state==='rest'?icon('timer'):drafts[t.id]?.trim()&&t.id!==route.id?icon('pencil'):''
 return btn('open:'+t.id,`${code?mark(t.state):''}<div class="grow"><b>${esc(t.title)}</b>${code?`<span>${agentIcon(t)}${esc(excerpt(t))}</span>`:''}</div>${extra}<time>${age(t)}</time>`,'entry '+(t.state||'chatrow')+(t.id===route.id?' selected':''))
}
const projectName=p=>logo(p)+PROJECTS[p][0]
const inProject=p=>threads().filter(t=>t.project===p&&!t.nap).sort((a,b)=>!!b.pin-!!a.pin)
const realProjects=()=>Object.keys(PROJECTS).filter(p=>p!=='_')
// What was put away waits at the end, in one line.
const naps=()=>{const l=threads().filter(t=>t.nap);return l.length?btn('naps',icon('alarm-clock')+`<span class="grow">${l.length} put away</span>`+icon(fold.naps?'chevron-up':'chevron-down'),'option quiet')+(fold.naps?join(l,row):''):''}
const nextTask=()=>btn('section:scheduled',icon('calendar-clock')+`<span class="grow">Scheduled</span><small>${TASKS.find(t=>t[3]&&!t[4])?.[2]||''}</small>`,'option quiet')
function codeList(){
 const filter=route.filter||'all', closed=route.closed||[]
 const tabs=[['all','All'],['works','At work'],['unread','Unread']]
 const groups=join(Object.keys(PROJECTS),p=>{
  const group=inProject(p).filter(t=>filter==='all'||filter===t.state)
  if(!group.length)return ''
  const open=!closed.includes(p)
  return `<section class="project">${btn('toggle:'+p,projectName(p)+`<time>${group.length}</time>`+icon(open?'chevron-up':'chevron-down'),'group')}${open?join(group,row):''}</section>`
 })
 return `<header>${sideButton()}<h1>Code</h1>${ib('search','search','Search')}</header><main class="under">${banner()}<div class="tabs">${join(tabs,([k,name])=>tabBtn('filter:'+k,(k==='all'?'':mark(k))+name,k===filter))}</div>${groups}${naps()}</main><div class="fab">${btn('new:code',icon('plus')+'New thread','primary create')}</div>`
}
// The sidebar holds what the place already has: its chats, its threads, what the Bot follows, what was kept.
const sides={
 chats:()=>['Chats',chatSide(),btn('new:chat',icon('plus')+'New chat','primary create')],
 list:()=>['Projects',nextTask()+join(Object.keys(PROJECTS).filter(p=>p!=='_'||inProject(p).length),p=>{
  const group=inProject(p).sort((a,b)=>!!b.pin-!!a.pin||b.at-a.at), open=fold.project===p, full=fold.all===p
  const active=group.filter(t=>t.state!=='rest')
  return `<section class="book ${open?'expanded':''}">${btn('fold:'+p,projectName(p)+`<span class="cluster">${join(active,t=>mark(t.state))}</span>`+icon(open?'chevron-up':'chevron-down'),'group')}${open?join(full?group:group.slice(0,3),row)+(group.length>3?btn('foldall:'+p,full?'Show latest':'All '+group.length+' threads','allthreads'):''):''}</section>`
 })+naps(),btn('new:code',icon('plus')+'New thread','primary create')],
 bot:botSide,
 library:()=>['Kept',join(ARTS,artRow),'']
}
function chatSide(){
 const free=threads().filter(t=>!t.project&&!t.proj&&!t.lock),locked=threads().filter(t=>t.lock)
 return nextTask()+`<h3 class="day withadd">Projects${ib('newProject','plus','New chat project')}</h3>`+join(CPS,p=>btn('cproject:'+p.id,icon('folder')+`<span class="grow">${esc(p.name)}</span>`,'option quiet'+(route.id===p.id?' selected':'')))+join([...new Set(free.map(t=>t.day))],day=>`<section><h3 class="day">${day}</h3>${join(free.filter(t=>t.day===day),row)}</section>`)+(locked.length?btn(unlocked?'relock':'unlock',icon(unlocked?'lock-open':'lock')+`<span class="grow">${locked.length} locked</span>`,'option quiet')+(unlocked?join(locked,row):''):'')
}
function side(){
 const [name,body,action]=sides[tab](),top=threadSide(),title=top?'This thread':name,more=top?ib('threadMenu','ellipsis','What to do with this thread'):''
 return `<section class="side${wide()?' docked':''}" ${wide()?'':'role="dialog" aria-modal="true"'} aria-label="${title}"><header><h2>${title}</h2>${more}${ib('search','search','Search')}${wide()?'':ib('close','x','Close')}</header>${top}${top?'<h3 class="day">Projects</h3>':''}<div class="sidebody">${body}</div><footer>${btn('settings','<i class="face">H</i>Honey','','Honey. The settings')}${action}</footer></section>`
}
// The desktop's sky: a planet's edge under the whole app, and its stars on an empty page. Both are drawn once, still.
const STARS=(()=>{let n=7;const rnd=()=>(n=n*16807%2147483647)/2147483647;return `<svg class="stars" aria-hidden="true">${join([...Array(44)],()=>`<circle cx="${(rnd()*100).toFixed(1)}%" cy="${(rnd()*66).toFixed(1)}%" r="${(.5+rnd()*.6).toFixed(2)}" opacity="${(.25+rnd()*.5).toFixed(2)}"/>`)}</svg>`})()
