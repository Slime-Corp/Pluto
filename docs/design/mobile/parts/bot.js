// The Bot: one conversation that never closes, with its face above it. Same face, colours, words and data as the
// desktop's (docs/design/desktop/parts/bot.js). The eyes say how it is; they move when that changes, never at rest.
const min=n=>now-n*60000
const FACES={white:'White',black:'Black',yellow:'Yellow',orange:'Orange',pink:'Pink',violet:'Violet',blue:'Blue',green:'Green'}
const LEVELS=[['Only what you asked for','It writes about what you asked it to follow, and nothing else.'],['It may suggest','And twice a day at most, an idea of its own.'],['Free','It wakes a few times a day and decides whether to write. It gains no other right.']]
const FOLLOWED={thread:'square-terminal',tests:'flask-conical',page:'globe',release:'package',reminder:'clock',idea:'lightbulb'}
const BOT={name:'Bot',face:'white',level:1,paused:false,model:'DeepSeek V4.1 Flash',cap:'$0.50',quiet:'23:00 to 08:00',tab:'follows',
 items:[
  {day:'Yesterday'},
  {you:'Préviens-moi quand une nouvelle version de T3 Code sort.'},
  {it:"C'est noté. Je regarde leur page des versions toutes les quatre heures, et je ne t'écris que s'il y en a une."},
  {you:"Et le fil sur la première image de Pluto, tu me dis quand il a fini ? Ensuite, rappelle-moi d'appeler le garage demain à 14 h."},
  {it:'Oui pour les deux.'},
  {day:'Today'},
  {it:"Il a fini. La moitié de l'attente venait des polices : 125 ms avant, 72 ms maintenant.",by:'thread',from:'Why the first frame takes 125 ms',at:min(55),open:'t12',why:['The end of a thread you asked it to follow',"The thread's last answer",'$0.01']},
  {it:"Quatre fils t'attendent, et « Publier la branche a2-timeline » est le seul qui bloque les autres. Si tu n'en vois qu'un, prends celui-là.",by:'idea',from:'Its own idea',at:min(34),open:'t2',why:['Its first look of the day','The names and states of your threads','$0.02']},
  {it:'Les tests ne passent plus sous Windows depuis le dernier commit. Linux et macOS vont bien.',by:'tests',from:'Tests of uwui, on main',at:min(12),ask:'w6',why:['A check, every 15 minutes, that saw a change','The list of runs, and the end of the failed one','$0.03']}
 ],
 follows:[
  {id:'f1',kind:'tests',title:'Tests of uwui, on main',say:'Failing on Windows',at:min(12),bad:1},
  {id:'f2',kind:'release',title:'New versions of T3 Code',say:'Nothing new',at:min(47)},
  {id:'f3',kind:'thread',title:"Glass: the blur read from the host's image",say:'At work',at:min(3),open:'t6'},
  {id:'f4',kind:'page',title:'Ouverture de la billetterie',say:'Could not look: the page asks to sign in',at:min(180),bad:1},
  {id:'f5',kind:'reminder',title:'Appeler le garage',say:'Today at 14:00'}
 ],
 log:[[12,'Tests of uwui, on main','Wrote to you',.03],[34,'Its first look of the day','Wrote to you',.02],[47,'New versions of T3 Code','Nothing new',0],[55,'Why the first frame takes 125 ms','Wrote to you',.01],[180,'Ouverture de la billetterie','Could not look',0],[181,'The computer started','Looked again at four things',0]]
}
waits.push({id:'w6',thread:null,bot:1,kind:'message',get by(){return BOT.name==='Bot'?'Your bot':BOT.name},at:min(12),title:'Start a thread in uwui?',why:'It asks first: you have not let it write alone in uwui.',text:'Les tests Windows de main échouent depuis le dernier commit. Trouve la cause et corrige-la, sans toucher aux tests eux-mêmes.',note:'Claude, Opus 5.6, full access. It is sent as written here.',go:'Start'})

let mood='',moodTimer
const feeling=()=>mood||(live?.key==='bot'&&live.phase==='think'?'think':BOT.paused?'sleep':waits.some(w=>w.bot)?'tell':'watch')
const EYES='<g class="eyes"><rect x="7.7" y="10.2" width="2.5" height="4.8" rx="1.25"/><rect x="13.8" y="10.2" width="2.5" height="4.8" rx="1.25"/></g><path class="joys" d="M7.4 13.6q1.5-2.9 3 0M13.6 13.6q1.5-2.9 3 0"/>'
const face=(kind='')=>`<svg class="cha k-${kind||BOT.face} m-${kind?'watch':feeling()}" ${kind?'':'data-mine'} viewBox="0 0 24 24" aria-hidden="true"><circle class="ball" cx="12" cy="12" r="10.5"/><path class="dusk" d="M20.47 5.8A10.5 10.5 0 0 1 3.53 18.2A13.4 13.4 0 0 0 20.47 5.8"/><circle class="pit" cx="17.9" cy="18" r="1.3"/><circle class="pit" cx="14.6" cy="4.6" r="1.2"/><circle class="pit" cx="5.2" cy="15.2" r=".9"/>${EYES}</svg>`
// Its eyes say the rest; what it follows is in the sidebar.
const botState=()=>BOT.paused?'Paused':''
function showFace(){
 for(const e of all('.cha[data-mine]'))e.setAttribute('class',`cha k-${BOT.face} m-${feeling()}`)
 const s=$('.bothead small');if(s)s.textContent=botState()
}
function feel(m,ms){
 clearTimeout(moodTimer);mood=m;showFace()
 if(ms)moodTimer=setTimeout(()=>{mood='';showFace()},ms)
}

const hm=at=>new Date(at).toLocaleTimeString('en-GB',{hour:'2-digit',minute:'2-digit'})
// Nothing stands under a message: a long press gives what can be done with it. What it wrote by itself says what woke it.
function bubble(m){
 const own=m.you!==undefined,text=own?m.you:m.it,id=texts.push({text,own,bot:true})-1
 const from=m.from?btn('why:'+BOT.items.indexOf(m),icon(FOLLOWED[m.by])+`<span class="clip">${esc(m.from)}</span><time>${hm(m.at)}</time>`,'from',`${m.from}. Why it wrote`):''
 const w=m.ask&&waits.find(x=>x.id===m.ask)
 const after=m.did?`<p class="did">${icon('check')}${m.did[0]}</p>${m.did[1]?btn('open:'+m.did[1],'Open the thread','go'):''}`:m.open?btn('open:'+m.open,'Open the thread','go'):''
 return `<article data-message="${id}" tabindex="0" class="${own?'mine':'answer'}">${from}<div class="prose">${withFiles(m.files)}${esc(text)}</div>${after}</article>${w?card(w):''}`
}
function bot(){
 return `<header class="bothead">${sideButton()||'<i></i>'}<button type="button" class="who0" data-act="section:bot" aria-label="${esc(BOT.name)}. Its face, its name, when it writes">${face()}<b>${esc(BOT.name)}</b><small>${botState()}</small></button>${counter()||'<i></i>'}</header><main class="bottalk">${join(BOT.items,m=>m.day?`<h2 class="when">${m.day}</h2>`:bubble(m))}${messages('bot')}</main>${composer()}`
}
// Beside it: what it follows, and all it did by itself.
function botSide(){
 const looked=f=>f.at?` · ${BOT.paused?'last looked':'looked'} ${age(f)==='now'?'now':age(f)+' ago'}`:''
 const spent=BOT.log.reduce((n,l)=>n+l[3],0)
 const follows=join(BOT.follows,f=>`<div class="follow ${f.bad?'bad':''}">${icon(FOLLOWED[f.kind])}<div class="grow"><b>${esc(f.title)}</b><small>${esc(f.say)}${looked(f)}</small></div>${ib('unfollow:'+f.id,'x','Stop following '+f.title)}</div>`)||'<p>It follows nothing. Ask it in the conversation.</p>'
 const journal=`<section class="quota"><progress value="${spent}" max="${BOT.cap.slice(1)}" aria-label="Spent by itself today"></progress><p><span>By itself today</span><span>$${spent.toFixed(2)} of ${BOT.cap}</span></p></section>`+join(BOT.log,([m,woke,did,cost])=>`<div class="follow"><time>${hm(min(m))}</time><div class="grow"><b>${esc(woke)}</b><small>${did} · ${cost?'$'+cost.toFixed(2):'no model'}</small></div></div>`)
 return [esc(BOT.name),`<div class="tabs">${join([['follows','Follows'],['journal','Journal']],([k,n])=>tabBtn('bottab:'+k,n,BOT.tab===k))}</div>`+(BOT.tab==='journal'?journal:follows),btn('botpause',icon(BOT.paused?'play':'pause')+(BOT.paused?'Resume':'Pause'),'choice')]
}
const PICK={model:['Model',['DeepSeek V4.1 Flash','Local model','Opus 5.6','GPT-6.3']],cap:['Limit for a day',['$0.25','$0.50','$1.00','$2.00']],quiet:['Quiet hours',['23:00 to 08:00','22:00 to 09:00','Never']]}
function botPage(){
 return `<div class="portrait">${face()}<button type="button" class="named" data-act="botname" aria-label="Its name, ${esc(BOT.name)}. Change it"><h2>${esc(BOT.name)}</h2>${icon('pencil')}</button></div>
 <div class="faces" role="radiogroup" aria-label="Its colour">${join(Object.entries(FACES),([k,n])=>`<button type="button" role="radio" aria-checked="${BOT.face===k}" data-act="botface:${k}" aria-label="${n}">${face(k)}</button>`)}</div>
 <h2 class="day">When it writes first</h2><div role="radiogroup" aria-label="When it writes first">${join(LEVELS,([a,b],i)=>`<button type="button" class="option" role="radio" aria-checked="${BOT.level===i}" data-act="botlevel:${i}"><div class="grow">${a}<small>${b}</small></div>${BOT.level===i?icon('check'):''}</button>`)}</div>
 <h2 class="day">When it wakes by itself</h2>${join(Object.entries(PICK),([k,[name]])=>btn('botpick:'+k,`<div class="grow">${name}<small>${BOT[k]}</small></div>`+icon('chevron-right'),'option'))}
 <h2 class="day">Always asks</h2><p class="note">To pay, to send or publish, to delete for good, to change an account. It never answers another agent for you.</p>
 ${btn('botpause',icon(BOT.paused?'play':'pause')+(BOT.paused?'Resume':'Pause everything'),'choice wide')}`
}
function botHears(text){
 feel('think')
 setTimeout(()=>{
  const at=text.match(/\b(\d{1,2})\s*(?:h|:)\s*(\d{2})?/i),fr=/[éèêàç]|\b(le|la|les|moi|quand|un|une)\b/i.test(text)
  let it=fr?"D'accord. Donne-moi un fil, une page ou une heure, et je m'en occupe.":'All right. Give me a thread, a page or a time, and I will see to it.'
  if(at&&/rappel|remind/i.test(text)){
   const t=at[1].padStart(2,'0')+':'+(at[2]||'00'),tomorrow=/demain|tomorrow/i.test(text)
   const what=text.replace(/^.*?(rappelle[- ]moi|remind me)\s*(de |d'|to )?/i,'').replace(/\s*(demain|tomorrow)?\s*(à|at)?\s*\d{1,2}\s*(h|:).*$/i,'').trim()||text
   BOT.follows.push({id:'f'+Date.now(),kind:'reminder',title:what[0].toUpperCase()+what.slice(1),say:(tomorrow?'Tomorrow':'Today')+' at '+t})
   it=fr?`Je te le rappelle ${tomorrow?'demain ':''}à ${t}.`:`I will remind you ${tomorrow?'tomorrow ':''}at ${t}.`
  }else if(/pr[ée]viens|surveille|dis-moi quand|tell me when|watch/i.test(text))it=fr?"Oui. Quelle est l'adresse de la page à regarder ?":'Yes. What is the address of the page to look at?'
  ;(sent.bot??=[]).push({it})
  if(route.page==='bot'){const main=$('main');main.insertAdjacentHTML('beforeend',bubble({it}));main.scrollTop=main.scrollHeight}
  feel('')
 },900)
}
function botAnswered(w,action){
 const m=BOT.items.find(x=>x.ask===w.id)
 if(action!=='allow'){m.did=[action==='decline'?'Not sent':'Told to do something else'];return}
 const id=newItem(w.title,'uwui')
 Object.assign(byId(id),{title:'Tests Windows de main, en échec',state:'works',line:'Started by '+BOT.name,agent:'claude'})
 ;(sent[id]??=[]).push(w.text)
 m.did=['Thread started in uwui',id]
 BOT.follows.push({id:'f'+id,kind:'thread',title:byId(id).title,say:'At work',at:now,open:id})
 feel('joy',1800)
}
const botActs={
 why(i){const m=BOT.items[i];sheet('Why it wrote',`<dl>${join([['Woken by',m.why[0]],['Read',m.why[1]],['Cost',m.why[2]]],([a,b])=>`<dt>${a}</dt><dd>${esc(b)}</dd>`)}</dl>${m.by==='idea'?btn('lessof','Fewer like this','choice wide'):''}`)},
 lessof(){closeSheet();toast('Noted. Fewer ideas like this.')},
 bottab(v){refold(()=>BOT.tab=v)},
 unfollow(id){const f=BOT.follows.find(x=>x.id===id);refold(()=>BOT.follows=BOT.follows.filter(x=>x!==f));showFace();toast('No longer follows: '+f.title)},
 botpause(){BOT.paused=!BOT.paused;showFace();if($('.side'))refold(()=>{});else redraw()},
 botface(k){BOT.face=k;for(const b of all('.faces button'))b.setAttribute('aria-checked',b.dataset.act==='botface:'+k);feel('joy',900)},
 botlevel(i){BOT.level=Number(i);redraw()},
 botpick(k){const [name,values]=PICK[k];sheet(name,join(values,(v,i)=>btn(`botset:${k}:${i}`,`<span class="grow">${v}</span>`+(BOT[k]===v?icon('check'):''),'option')))},
 botset(k,i){BOT[k]=PICK[k][1][i];redraw()},
 botname(){
  sheet('Its name',`<input aria-label="Its name" maxlength="24" value="${esc(BOT.name)}">${btn('botnamed','Keep this name','primary wide')}`)
  sheetKeys();$('.sheet input').focus();$('.sheet input').select()
 },
 botnamed(){BOT.name=$('.sheet input').value.trim()||BOT.name;redraw()}
}
