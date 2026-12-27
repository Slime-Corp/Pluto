// The settings: the desktop's pages, words and choices, without what a phone has no use for. A line is a name, a sentence
// when the name is not enough, and one control; it applies at once.
const every=Object.values(MODELS).flat()
const pick=(name,list,say='')=>({name,list,say}),flip=(name,first=true,say='')=>({name,first,say}),head=t=>({head:t}),note=t=>({note:t}),act=(name,act,say='',i='',end='chevron-right')=>({name,act,say,icon:i,end})
const PAGE={
 threads:['Threads','git-branch',()=>[head('A new thread starts with'),pick('Model',every),pick('Reasoning effort',['Medium','Low','High','Extra High','Max']),pick('Permissions',['Full access','Edits alone','Ask first'],'What an agent may do without asking'),pick('Where it works',['The project’s folder','Its own worktree'],'A worktree keeps two threads from touching the same files'),
  head('Writing'),pick('A message sent while it works',['Goes to it at once','Waits for its turn']),flip('Suggest the next message',false),
  head('Reading'),pick('A thread opens on',['Your last message','Its last answer','The end']),pick('Answers come',['Paragraph by paragraph','Whole, at the end']),
  head('Order'),flip('Settle merged threads',true,'A thread goes to rest when its pull request is merged'),pick('Settle idle threads',['After 3 days','After a week','Never']),act('Scheduled','section:scheduled','What starts by itself','calendar-clock')]],
 agents:['Agents','bot',()=>[head('Used by this profile'),...Object.entries(AGENTS).map(([id,[name,,i]])=>act(name,'section:agent-'+id,val('Use '+name,true)?ACCOUNT[id]:'Not used',i)),note('Another agent is added on the computer, where its program is.'),
  head('Together'),pick('Another agent takes over',['Ask me','Never','Always'],'When one reaches its limit in the middle of a thread'),pick('Titles and names',['Haiku 5.5','Local model'],'The model that names threads, branches and commits')]],
 tools:['Tools','wrench',()=>[head('MCP servers'),flip('Crate documentation'),flip('Compositor for tests',true,'Runs on the computer'),flip('Tickets',false,'Sign in on the computer first'),head('Skills'),flip('Release notes',true,'Reads the commits since the last tag'),flip('Review of a change',true,'Two passes, then the tests'),flip('Diagrams',true,'Draws the parts and the flows'),
  head('Web and images'),pick('Search with',['Brave Search','SearXNG'],'For the agents and the local models that have no search of their own'),pick('Draw images with',MAKERS.map(m=>m[0]),'It uses the plan you have'),flip('Agents may use the browser',true,'Each project can refuse')]],
 git:['Git','git-pull-request-arrow',()=>[head('Where your code is'),note('GitHub is signed in, through its own program on the computer.'),head('Commits and pull requests'),pick('Written in the style of',['The project','Conventional Commits']),flip('Leave out the agent’s name',false,'No line that credits an agent in a commit'),pick('Merge by',['The last way used','A merge','One commit','A rebase']),head('Branches'),pick('Named',['feat/what-it-does','what-it-does'],'From your first message')]],
 alerts:['Notifications','bell',()=>[head('This phone calls you when'),flip('An agent waits for you'),flip('A thread finishes'),flip('One fails, or meets a limit'),flip('A chat has answered',false,'Each chat can also say yes or no, by itself'),
  head('At your desk'),flip('Stay silent while you are at the computer'),pick('Then call after',['3 minutes','1 minute','10 minutes'],'Without an answer from you'),
  head('On the locked screen'),pick('It shows',['That an agent needs you','Nothing'],'Never the command, nor the name of the thread'),act('Send a test','test','','',''),note('Alerts are encrypted by your computer. The service that carries them reads nothing.')]],
 voice:['Voice','audio-lines',()=>[head('Dictation'),pick('Languages you speak',['French and English','French','English','Any']),flip('Tidy what you say',true,'Takes out hesitations, adds the punctuation'),head('Its voice'),pick('Voice',['Calm','Bright','Deep'],'For answers read aloud and live conversations'),pick('Speed',['Normal','Faster','Slower'])]],
 machines:['Machines and devices','monitor',()=>[head('Paired with this phone'),{name:'Your computer',act:'',say:link==='on'?'Connected, on your own network':'Does not answer. Seen at '+heldAt,icon:'monitor',end:''},act('Pair another profile','pairing','Each profile is a computer’s own list, chats and memory','plus'),
  head('On the computer'),flip('Keep it awake while agents work',true,'It may sleep again once they are done'),flip('Go on after a restart',true,'Threads that were at work take up where they were'),
  head('This phone'),note('It may read, answer and start threads. Taken off from the computer, it can no longer connect.'),act('Forget this computer','forget','What the phone keeps of it goes too','trash-2','')]],
 storage:['Storage','archive',()=>[head('Kept on this phone, encrypted'),pick('Conversations of the last',['30 days','7 days','90 days'],'Read and searched without the computer'),pick('At most',['500 MB','200 MB','1 GB']),act('Empty it now','emptied','Nothing is lost: the computer keeps everything','trash-2',''),head('On the computer'),flip('Clean finished worktrees',true,'Never one with uncommitted work'),pick('Keep archived threads',['Forever','A year','90 days']),act('Archived','section:archived',olds.length?`${olds.length}, to look at or bring back`:'What you archive waits there','archive')]],
 privacy:['Privacy','shield',()=>[note('What leaves the computer is what agents send to their makers, and the sites they read. Pluto sends nothing.'),pick('Images in an answer',['From its sources','Never by themselves']),flip('Hide Pluto in the recent apps',false,'Its window shows blank there'),flip('Ask for the fingerprint',false,'When Pluto opens'),head('Keys you gave to agents'),act('BRAVE_SEARCH_API_KEY','dropkey','Given to OpenCode. Never shown again','','trash-2')]],
 about:['About','info',()=>[{name:'Pluto',say:'Version —',act:'',end:''},act('Licences','licences','Of the software, the fonts and the icons Pluto is made with')]]
}
const ACCOUNT={claude:'Signed in, Max plan',codex:'Signed in, Plus plan',opencode:'Its keys are in the keyring',grok:'Signed in'}
const GROUPS=[['This profile',['threads','agents','tools','git','bot']],['This phone',['alerts','appearance','voice','usage','machines','storage','privacy','about']]]
const OTHER={bot:['','bot'],appearance:['Appearance','palette'],usage:['Usage and limits','gauge'],profile:['Profile','user-round'],scheduled:['Scheduled','calendar-clock'],archived:['Archived','archive']}
const TASKS=[['Morning summary','Weekdays at 08:30, in Chat','Tomorrow 08:30',true],['Repair the checks','Checks fail on main, in Pluto','Waits for you',true,'t2'],["Read the week's change logs",'Fridays at 17:00, in Pluto','Friday 17:00',true],['Watch the frame times','Every 4 hours, in SlimeEngine','Paused',false]]
const PLACES=pick('Places',['Code and Chat','Code alone','Chat alone'],'The one put away keeps all it holds, and what waits for you there still shows')
const chose={},val=(name,first)=>chose[name]??first
const pageName=id=>id==='bot'?BOT.name:id?.startsWith('agent-')?AGENTS[id.slice(6)][0]:(PAGE[id]||OTHER[id]||['Settings'])[0]
function line(r){
 if(r.head)return `<h2 class="day">${r.head}</h2>`
 if(r.note)return `<p class="note">${r.note}</p>`
 const words=`<div class="grow">${r.name}${r.say?`<small>${r.say}</small>`:''}</div>`
 if(r.list)return btn('prefer:'+r.name,`<div class="grow">${r.name}<small>${val(r.name,r.list[0])}</small></div>`+icon('chevron-right'),'option')
 if('first'in r)return `<button type="button" class="option" role="switch" aria-checked="${val(r.name,r.first)}" data-act="turn:${esc(r.name)}">${words}<i class="sw"></i></button>`
 return r.act?btn(r.act,(r.icon?icon(r.icon):'')+words+(r.end?icon(r.end):''),'option'):`<div class="option fixed">${words}</div>`
}
const agentRows=id=>{const [name]=AGENTS[id];return [flip('Use '+name,true,ACCOUNT[id]),head('Models it offers you'),...MODELS[id].map(m=>flip(m)),note('Its account, its program and its variables are set on the computer.')]}
const rowsOf=page=>page.startsWith('agent-')?agentRows(page.slice(6)):PAGE[page]?.[2]()||[]
const usage=()=>join(Object.entries(AGENTS).filter(([,a])=>val('Use '+a[0],true)),([id,[name,,i]])=>`<h2 class="day brandhead">${icon(i)}${name}</h2>${limits(id)}`)+join([pick('When a limit stops a thread',['Resume at the reset','Ask me','Leave it stopped']),flip('Warn before a limit',true,'When the pace leads there before the reset')],line)
const profile=()=>`<div class="who big"><i class="face">H</i><h2>Honey</h2></div><h2 class="day">What chats read each time</h2>${join([['About you','user-round','Your work, your interests, your languages'],['How to answer','text-align-start','Tone, length, format']],([n,i,s])=>btn('tell:'+n,icon(i)+`<div class="grow">${n}<small>${esc(val(n,s))}</small></div>`+icon('chevron-right'),'option'))}<h2 class="day">Memory</h2>${join([flip('Use it',true,'What is kept from one chat to the next'),flip('Add to it by itself',true,'It says so under the answer each time')],line)}${line(flip('Keep private subjects too',false,'Health, beliefs, money. Off, it does not note them'))}${keptPage()}`
const scheduled=()=>join(TASKS,([name,when,next,runs,thread],i)=>`<div class="task">${btn(thread?'open:'+thread:'askof:'+i,`<div class="grow">${name}<small>${when}</small><small class="${thread?'amber':''}">${runs?next:'Paused'}</small></div>`,'option')}<button type="button" role="switch" aria-checked="${runs}" aria-label="${name}" data-act="taskturn:${i}"><i class="sw"></i></button></div>`)+'<p class="note">To add one, tell your bot, or write it in a chat: “Every Monday at nine, read the change logs”.</p>'
const archivedPage=()=>join(olds,t=>`<div class="follow">${t.project?logo(t.project):icon('message-circle')}<div class="grow"><b>${esc(t.title)}</b><small>${t.project?PROJECTS[t.project][0]:'Chat'}, ${age(t)}</small></div>${btn('unarchive:'+t.id,'Bring back','choice')}</div>`)||'<p class="note">Nothing is archived. A long press on a conversation puts it here.</p>'
// What a page is set to, beside its name, where one word says it.
const NOW={threads:()=>val('Model','Opus 5.6'),agents:()=>Object.values(AGENTS).filter(a=>val('Use '+a[0],true)).length+' used',bot:()=>BOT.paused?'Paused':'',alerts:()=>[['An agent waits for you',true],['A thread finishes',true],['One fails, or meets a limit',true],['A chat has answered',false]].some(([n,d])=>val(n,d))?'On':'Off',appearance:()=>look,machines:()=>link==='on'?'Connected':'Does not answer',storage:()=>val('At most','500 MB')}
const looks=()=>`${line(PLACES)}<h2 class="day">Background</h2><div class="grounds" role="radiogroup" aria-label="Background">${join(['Horizon','Plain'],s=>`<button type="button" role="radio" aria-checked="${ground===s}" data-act="ground:${s}"><span aria-hidden="true"><i class="${s==='Horizon'?'horizon':''}">${STARS}${logo('pluto')}</i></span>${s}${ground===s?icon('check'):''}</button>`)}</div><h2 class="day">Look</h2>${join(['System','Dark','Light'],s=>btn('look:'+s,`<span class="grow">${s}</span>`+(look===s?icon('check'):''),'option'))}${join([head('Text'),note('Its size is your phone’s. Pluto follows it up to twice its size.'),pick('Long lines of code',['Scroll','Wrap']),pick('Colours of a diff',['Green and pink','Blue and orange'],'Blue and orange are told apart by everyone')],line)}`
function settings(){
 const page=route.section
 const go=id=>btn('section:'+id,(id==='bot'?face():icon((PAGE[id]||OTHER[id])[1]))+`<div class="grow">${esc(pageName(id))}</div>${NOW[id]?.()?`<small>${esc(NOW[id]())}</small>`:''}`+icon('chevron-right'),'option')
 const body=!page?btn('section:profile',`<i class="face">H</i><div class="grow"><b>Honey</b><small>Profile, memory</small></div>`+icon('chevron-right'),'option who')+join(GROUPS,([group,ids])=>`<h2 class="day">${group}</h2>`+join(ids,go)):
  page==='profile'?profile():page==='bot'?botPage():page==='appearance'?looks():page==='usage'?usage():page==='scheduled'?scheduled():page==='archived'?archivedPage():join(rowsOf(page),line)
 return `<header>${back()}<h1>${esc(pageName(page))}</h1>${page?'':ib('findset','search','Find a setting')}</header><main>${body}</main>${cutLine()}`
}
// Every line of every page, with the page it stands on.
const allLines=()=>[...Object.keys(PAGE).flatMap(p=>[{name:pageName(p),page:p,in:'Settings'},...rowsOf(p).filter(r=>r.name).map(r=>({name:r.name,page:p,in:pageName(p),say:r.say}))]),...[['What it keeps','profile'],['Bring memory from another assistant','profile'],['Export the memory','profile'],['Background','appearance'],['Look','appearance'],['Memory','profile'],['Archived','archived'],['Places','appearance'],['About you','profile'],['How to answer','profile'],['Usage and limits','usage'],['Scheduled','scheduled'],['The bot’s colour, name and quiet hours','bot']].map(([name,page])=>({name,page,in:pageName(page)}))]
function findSetting(){
 sheet('Find a setting',`<input aria-label="Find a setting" placeholder="Permissions, voice, memory…"><div id="results"></div>`,'finder')
 const input=sheetKeys()
 input.oninput=()=>{
  const q=input.value.toLowerCase().trim(),found=allLines().filter(l=>(l.name+' '+l.in+' '+(l.say||'')).toLowerCase().includes(q))
  $('#results').innerHTML=join(found.slice(0,q?40:8),l=>btn('section:'+l.page,`<div class="grow">${esc(l.name)}<small>${esc(l.in)}</small></div>`,'option'))||'<p>No setting has that name.</p>'
 }
 input.oninput()
}
const radios=(list,now,action)=>join(list,(v,i)=>`<button type="button" class="option" role="radio" aria-checked="${v===now}" data-act="${action}:${i}"><span class="grow">${esc(v)}</span>${v===now?icon('check'):''}</button>`)
let asking=null
const settingsActs={
 findset:findSetting,
 prefer:name=>{asking=[...rowsOf(route.section||'threads'),pick('When a limit stops a thread',['Resume at the reset','Ask me','Leave it stopped']),pick('Long lines of code',['Scroll','Wrap']),pick('Colours of a diff',['Green and pink','Blue and orange']),PLACES].find(r=>r.name===name);sheet(asking.name,(asking.say?`<p class="note">${asking.say}.</p>`:'')+radios(asking.list,val(name,asking.list[0]),'preferred'))},
 preferred:i=>{chose[asking.name]=asking.list[i];draw($('main').scrollTop)},
 turn:name=>{const b=$(`[data-act="turn:${CSS.escape(name)}"]`),now=b.ariaChecked!=='true';chose[name]=now;b.ariaChecked=now},
 taskturn:i=>{TASKS[i][3]=!TASKS[i][3];draw($('main').scrollTop)},
 askof:i=>sheet(TASKS[i][0],`<p class="note">${TASKS[i][1]}. Its last run went well.</p>`+btn('ranow:'+i,icon('play')+'Run it now','option')),
 ranow:i=>{closeSheet();toast(TASKS[i][0]+' has started.')},
 tell:name=>{asking={name};sheet(name,`<label>What every chat reads<input id="tellText" autocomplete="off" value="${esc(val(name,''))}" placeholder="${name==='About you'?'Your work, your interests, your languages':'Tone, length, format'}"></label>${btn('told','Keep','primary wide')}`);sheetKeys()},
 told:()=>{const v=$('#tellText').value.trim();if(v)chose[asking.name]=v;else delete chose[asking.name];draw()},
 emptied:()=>toast('Emptied. It fills again as you read.'),
 dropkey:()=>toast('Forgotten. OpenCode will ask for it again.'),
 licences:()=>sheet('Licences',`<p class="note">Geist and Geist Mono, SIL Open Font License. Lucide icons, ISC License. The marks of the agents and of the projects belong to their owners.</p>`)
}
