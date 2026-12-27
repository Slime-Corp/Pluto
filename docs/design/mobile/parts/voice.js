// Dictation, and the live conversation of a chat or the Bot, as on the desktop: a bar takes the field's place, so
// nothing covers the reading, and what is said is written in the conversation. No microphone here: a script plays it.
let dictation=null,live=null,beat=0
const SAY={
 c1:['Et au sol, de quelle couleur serait le ciel ?',"Presque noir. L'air de Pluton est environ cent mille fois plus ténu que le nôtre, il disperse donc très peu de lumière. Tu ne verrais qu'un mince liseré bleu autour du Soleil, à son coucher."],
 bot:['Il reste quoi à regarder ce matin ?',"Quatre demandes, dont une qui bloque les autres : la publication de la branche a2-timeline. Le reste peut attendre cet après-midi."],
 fresh:['Pourquoi le ciel est-il bleu ?',"Parce que l'air renvoie mieux le bleu que le rouge. La lumière bleue rebondit dans tous les sens, et elle t'arrive de partout à la fois."],
 chat:['Tu peux reprendre plus simplement ?',"Oui. Dis-moi quel passage te gêne, et je le reprends avec un exemple."],
 code:['Lance aussi les tests sous Windows.']
}
const lines=()=>SAY[route.id]||SAY[isCode()?'code':route.page==='bot'?'bot':route.page==='new'?'fresh':'chat']
const canTalk=()=>route.page==='bot'||!isCode()&&['new','conversation'].includes(route.page)
const wave=`<i class="wave" aria-hidden="true">${'<i></i>'.repeat(5)}</i>`
const redraw=()=>{const h=here();draw(h.scroll,h.open)}

const seconds=()=>{const s=Math.floor((Date.now()-dictation.from)/1000);return Math.floor(s/60)+':'+String(s%60).padStart(2,'0')}
const dictationBar=()=>`<div class="voice hear" role="group" aria-label="Dictation">${ib('dictateDrop','x','Drop what was said')}${wave.repeat(6)}<time>${seconds()}</time>${btn('dictateKeep',icon('check'),'primary ib','Write it')}</div>`
function dictate(){
 dictation={key:key(),from:Date.now(),text:lines()[0]}
 dictation.tick=setInterval(()=>{const t=$('.voice time');if(t)t.textContent=seconds()},1000)
 redraw();$('[data-act=dictateKeep]').focus({preventScroll:true,focusVisible:false})
}
// What was said goes into the field, to be read before it is sent. Leaving the page keeps it too.
function endDictation(keep){
 const {key:k,text,tick}=dictation
 clearInterval(tick);dictation=null
 if(keep)drafts[k]=[drafts[k],text].filter(Boolean).join(' ')
}

const phases={listen:'Listening',hear:'Listening',think:'Thinking',speak:'Speaking'}
// The last words heard, since the line is short.
const latest=()=>live.words.length>26?'… '+live.words.slice(-24).replace(/^\S*\s/,''):live.words
const said=()=>live.muted?'Microphone off':phases[live.phase]
const muteButton=()=>`<button type="button" class="ib" data-act="mute" aria-pressed="${live.muted}" aria-label="Turn the microphone ${live.muted?'on':'off'}">${icon(live.muted?'mic-off':'mic')}</button>`
const liveBar=()=>`<div class="voice live ${live.muted?'':live.phase}" role="group" aria-label="Live conversation">${wave}<div class="grow"><b role="status">${said()}</b><small class="clip">${live.phase==='hear'?esc(latest()):''}</small></div>${muteButton()}${btn('hang','End','choice')}</div>`
// Left for another page it goes on, and a line above the places always says that the microphone is open.
const liveLine=()=>live&&live.key!==key()?`<div class="voice line ${live.muted?'':live.phase}" role="group" aria-label="Live conversation"><button type="button" class="grow" data-act="liveBack">${wave}<b>${live.muted?'Microphone off':'Live'}</b><small class="clip">${live.key==='bot'?'Bot':esc(byId(live.key)?.title||'New chat')}</small></button>${muteButton()}${ib('hang','x','End the conversation')}</div>`:''
function showLive(){
 const bar=$('.voice.live'),line=$('.voice.line')
 if(bar){bar.className='voice live '+(live.muted?'':live.phase);bar.querySelector('b').textContent=said();bar.querySelector('small').textContent=live.phase==='hear'?latest():''}
 if(line)line.className='voice line '+(live.muted?'':live.phase)
}
const later=(f,ms)=>{clearTimeout(beat);beat=setTimeout(()=>{if(!live)return;if(live.muted&&live.phase!=='speak')live.wait=f;else f()},ms)}
function words(text,tell,done,ms,n=1){
 const all=text.split(' ')
 tell(all.slice(0,n).join(' '));showLive()
 later(()=>n<all.length?words(text,tell,done,ms,n+1):done(),ms)
}
const phase=p=>{live.phase=p;live.words='';showLive();showFace()}
function startLive(){
 const [you,it]=lines()
 live={key:key(),tab,phase:'listen',words:'',muted:false}
 redraw();$('[data-act=mute]').focus({preventScroll:true,focusVisible:false})
 later(()=>{live.phase='hear';words(you,w=>live.words=w,()=>answerLive(you,it),190)},1200)
}
function addSaid(entry){
 (sent[live.key]??=[]).push(entry)
 if(live.key!==key())return
 const main=$('main')
 main.insertAdjacentHTML('beforeend',spoken(entry));main.scrollTop=main.scrollHeight
}
function answerLive(you,it){
 if(live.key.startsWith('new-')){
  // The first sentence opens the chat, whether or not its page is still in front.
  const seen=live.key===key(),id=newItem(you,null)
  if(seen)route={page:'conversation',id}
  else if(tab!==live.tab&&kept[live.tab].route.page==='new')kept[live.tab].route={page:'conversation',id}
  live.key=id;live.phase='think'
  if(seen)draw()
 }
 addSaid(you);phase('think')
 later(()=>{
  const entry={it:''}
  addSaid(entry);live.phase='speak'
  words(it,w=>{
   entry.it=w
   if(live.key===key()){const main=$('main');[...main.querySelectorAll('.answer .prose')].at(-1).textContent=w;main.scrollTop=main.scrollHeight}
  },()=>phase('listen'),200)
 },800)
}
function mute(){
 live.muted=!live.muted
 const f=live.wait
 if(!live.muted&&f){live.wait=null;later(f,300)}
 redraw()
}
function hang(){clearTimeout(beat);live=null;redraw()}
function liveBack(){
 const {key:k,tab:t}=live
 if(byId(k))return openItem(k)
 if(t!==tab)place(t)
 if(key()!==k){stack=[];route=roots[t]();draw()}
}
