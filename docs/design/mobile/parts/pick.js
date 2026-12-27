// Who answers, and how hard it thinks: the desktop's two menus, opened above the field. The keyboard stays where it is.
const MODELS={claude:['Opus 5.6','Sonnet 5.6','Haiku 5.5'],codex:['GPT-6.3'],opencode:['DeepSeek V4.1','DeepSeek V4.1 Flash'],grok:['Grok 5']}
const STEPS={claude:['Low','Medium','High','Extra High','Max'],codex:['Low','Medium','High','Extra High'],opencode:['Low','Medium','High'],grok:['Low','High']}
const SAYS={Low:'Quick answers',Medium:'The usual',High:'Thinks longer','Extra High':'For hard problems',Max:'As long as it takes'}
const says=s=>drawing()&&{Low:'Sooner','Extra High':'For hard pictures'}[s]||SAYS[s]
// A model carries the mark of who makes it, whatever agent runs it.
const MARKS=[[/^(Opus|Sonnet|Haiku)/,'claude'],[/^GPT/,'openai'],[/^DeepSeek/,'provider-deepseek'],[/^Grok/,'provider-grok'],[/^(Gemini|Nano)/,'provider-gemini']]
const markOf=m=>icon(MARKS.find(([name])=>name.test(m))?.[1]||'provider-ollama')
const variants={},fast={},several={}
const offered=()=>Object.entries(AGENTS).filter(([,a])=>val('Use '+a[0],true)).flatMap(([id])=>MODELS[id].filter(m=>val(m,true)).map(m=>[id,m]))
const agentOf=m=>Object.keys(MODELS).find(id=>MODELS[id].includes(m))
// What the slider offers: the steps of the agent, or those of the model asked for a picture.
const steps=()=>drawing()?maker()[3][drawer()]:STEPS[model()]
const modelName=()=>drawing()?drawer():variants[key()]||byId(route.id)?.model||(byId(route.id)?AGENTS[model()][1]:val('Model',AGENTS[model()][1]))
const QUICK=['claude','codex'],hurries=()=>drawing()?drawer()==='GPT-6.3 Astra':QUICK.includes(model()),quick=()=>!!fast[key()]&&hurries()
const freshPage=()=>route.page==='new'
const asked=()=>freshPage()&&several[key()]||null
const modelFace=()=>{const l=asked();return l?.length>1?`<i class="many">${join(l,markOf)}</i><span>${l.length} models</span>`:markOf(modelName())+`<span>${modelName()}</span>`}
const effortFace=()=>(quick()?icon('zap'):'')+`<span>${effort()}</span>`
// A menu above the field. It keeps the field's focus on its way out, so writing goes on.
function anchored(html){
 const typing=app.classList.contains('typing')
 app.classList.add('menuopen')
 lay(html)
 app.classList.toggle('typing',typing)
 const P=phone.getBoundingClientRect(),field=$('#composer').getBoundingClientRect(),menu=overlay.firstElementChild
 menu.style.bottom=P.bottom-field.top+8+'px'
 menu.style.right=P.right-field.right+'px'
 menu.style.maxHeight=field.top-P.top-48+'px'
 ;(menu.querySelector('[aria-checked=true]')||menu.querySelector('button,input')).focus({preventScroll:true,focusVisible:false})
}
const quotaOf=id=>{const q=QUOTAS.find(q=>q[0]===id);return q?`<small class="${q[2]>90?'low':''}">${100-q[2]} % left</small>`:'<small>pay as you go</small>'}
function drawMenu(){
 return `<div class="menu models" role="menu" aria-label="Who draws">${join(MAKERS,m=>`<h3>${icon(m[1])}<span>${m[2]}</span><small>${m[0]}</small></h3>`+join(Object.keys(m[3]),name=>{const on=m===maker()&&name===drawer();return `<button type="button" class="option" role="menuitemradio" aria-checked="${on}" data-act="drawBy:${m[0]}:${name}"><span class="grow">${name}</span>${on?icon('check'):''}</button>`}))}</div>`
}
function modelMenu(){
 if(drawing())return drawMenu()
 const many=asked(),list=offered()
 return `<div class="menu models" role="menu" aria-label="Who answers">${join(Object.keys(AGENTS).filter(id=>list.some(l=>l[0]===id)),id=>`<h3>${icon(AGENTS[id][2])}<span>${AGENTS[id][0]}</span>${isCode()?quotaOf(id):''}</h3>`+join(list.filter(l=>l[0]===id),([,m])=>{
  const on=many?many.includes(m):m===modelName(),own=MARKS.find(([n])=>n.test(m))[1]!==AGENTS[id][2]
  return `<button type="button" class="option" role="menuitem${many?'checkbox':'radio'}" aria-checked="${on}" data-act="${many?'amongst':'selectModel'}:${id}:${m}">${own?markOf(m):''}<span class="grow">${m}</span>${on?icon('check'):''}</button>`
 }))}${freshPage()?`<hr><button type="button" class="option both" role="menuitemcheckbox" aria-checked="${!!many}" data-act="several"><div class="grow">Ask several<small>${isCode()?'One thread each, in its own worktree':'Their answers follow each other'}</small></div>${many?icon('check'):''}</button>`:''}</div>`
}
// The effort is a slider: its stops are what the agent offers. The bolt asks for the same model, sooner: its fill becomes a
// sky one travels through, which lives only while the menu is open.
const SKY='<div class="ef-s"><i></i><i></i></div>'
function effortMenu(){
 const list=steps(),now=effort(),i=list.indexOf(now),q=quick()
 return `<div class="menu ef0 ${q?'quick':''}" role="dialog" aria-label="Reasoning effort" style="--i:${i};--n:${list.length-1}"><header>${hurries()?`<button type="button" class="ib" data-act="fast" aria-pressed="${q}" aria-label="Fast mode">${icon('zap')}</button>`:'<span class="ib"></span>'}<p><b>${now}</b><small>${q?'Fast: sooner, and costs more':says(now)}</small></p><span class="ib"></span></header><div class="ef-t"><div class="ef-f">${q?SKY:''}</div>${join(list,(s,k)=>`<i class="ef-d ${k<=i?'in':''}" style="--k:${k}"></i>`)}<i class="ef-k"></i><input type="range" min="0" max="${list.length-1}" step="1" value="${i}" aria-label="Reasoning effort" aria-valuetext="${now}"></div></div>`
}
function setEffort(i){
 const s=steps()[i],m=$('.ef0')
 efforts[key()]=s
 m.style.setProperty('--i',i)
 m.querySelector('b').textContent=s
 if(!quick())m.querySelector('small').textContent=says(s)
 m.querySelector('input').ariaValueText=s
 for(const [k,d] of all('.ef-d').entries())d.classList.toggle('in',k<=i)
 $('#composer .effort').innerHTML=effortFace()
}
function setFast(){
 fast[key()]=!quick()
 const m=$('.ef0'),q=quick()
 m.classList.toggle('quick',q)
 m.querySelector('[data-act=fast]').ariaPressed=q
 m.querySelector('small').textContent=q?'Fast: sooner, and costs more':says(effort())
 $('#composer .effort').innerHTML=effortFace()
 $('.ef-f').innerHTML=q?SKY:''
 if(!q||still.matches)return
 // Turned on, the stars come as streaks and settle.
 const sky=$('.ef-s'),run=sky.getAnimations({subtree:true}),t0=performance.now()
 sky.animate([{transform:'scaleX(9)',opacity:.2},{transform:'scaleX(5)',opacity:1,offset:.3},{transform:'none'}],{duration:700,easing:'cubic-bezier(.2,0,0,1)'})
 ;(function ease(t){const k=Math.min(1,Math.max(0,t-t0)/900);for(const a of run)a.playbackRate=1+9*(1-k)**3;if(k<1&&sky.isConnected)requestAnimationFrame(ease)})(t0)
}
function freshField(){$('#composer .model').innerHTML=modelFace();$('#composer .effort').innerHTML=effortFace()}
const pickActs={
 model:()=>anchored(modelMenu()),
 effort:()=>{anchored(effortMenu());$('.ef-t input').oninput=e=>setEffort(+e.target.value)},
 selectModel:(id,m)=>{models[key()]=id;variants[key()]=m;if(!STEPS[id].includes(effort()))efforts[key()]=STEPS[id].includes('Medium')?'Medium':STEPS[id][0];freshField();closeSheet()},
 several:()=>{several[key()]=asked()?null:[modelName()];freshField();const y=$('.models').scrollTop;pickActs.model();$('.models').scrollTop=y},
 amongst:(id,m)=>{const l=several[key()],at=l.indexOf(m);if(at>=0)l.splice(at,1);else if(l.length<4)l.push(m);else toast('Four at most.');freshField();const y=$('.models').scrollTop;pickActs.model();$('.models').scrollTop=y},
 fast:setFast,
 duel:m=>{const t=byId(route.id);t.kept=m;models[t.id]=agentOf(m);variants[t.id]=m;redraw();undo(m+' goes on. The others are set aside.',()=>{t.kept='';redraw()})}
}
const duel=t=>t.duel?`<div class="duel">${join(t.duel.filter(m=>!t.kept||m===t.kept),m=>`<section><b>${markOf(m)}${m}</b><p>${t.kept?'The chat goes on with this one.':'Its answer comes here.'}</p>${t.kept?'':btn('duel:'+m,'Go on with it','choice')}</section>`)}</div>`:''
