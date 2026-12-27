// What the profile keeps from its chats, by subject: each line with where it comes from. It can be put right, forgotten,
// told in words, brought from another assistant and taken away. Same words and same lines as the desktop's.
const MEMO=[['Answers','Likes orders of magnitude beside an explanation','c1',0],['Answers','Answers in the language of the question','',12],['Astronomy',"Is reading about Pluto's atmosphere",'c1',0,1],['Cooking','Cooks for two, without seafood','c4',1],['Travel','Takes the train rather than a plane under six hours','c10',5],['Travel','Walks a lot, and avoids queues','c10',5,1],['Work','Writes in Rust, on NixOS','c7',3],['Work','Wants the reason before the code','',12]].map(([sub,t,from,days,guess])=>({in:sub,t,from,guess,at:now-days*864e5}))
let forgot=[],found=null
const WISH="Export all of my stored memories and any context you've learned about me from past conversations. Preserve my words verbatim where possible, especially for instructions and preferences."
const since=at=>{const n=Math.floor((Date.now()-at)/864e5);return n<1?'Today':n<7?`${n} day${n>1?'s':''} ago`:new Date(at).toLocaleDateString('en-GB',{day:'numeric',month:'short'})}
const born=l=>{const c=byId(l.from),s=(l.guess?'guessed, ':'')+(c?`from “${c.title}”`:l.from?'from a chat that is gone':'told by you');return s[0].toUpperCase()+s.slice(1)}
const sayField=(act,label)=>btn(act,`<span class="grow">${label}</span>`+icon('arrow-up'),'sayfield')
function keptPage(){
 const subjects=[...new Set(MEMO.map(l=>l.in))].sort()
 return `<h2 class="day">What it keeps</h2>${join(subjects,n=>{const l=MEMO.filter(y=>y.in===n);return btn('subject:'+n,`<div class="grow">${esc(n)}<small class="clip">${esc(l.map(y=>y.t).join('. '))}</small></div><small>${since(Math.max(...l.map(y=>y.at)))}</small>`+icon('chevron-right'),'option')})||'<p class="note">Nothing yet. It notes what helps from your chats.</p>'}${forgot.length?btn('forgot',`<div class="grow">Forgotten<small>Kept 30 days, then erased for good</small></div><small>${forgot.length}</small>`+icon('chevron-right'),'option'):''}${sayField('sayMemo','Say what to change')}<h2 class="day">Bring it, take it</h2>${btn('bring','<div class="grow">From another assistant<small>What it knows of you, line by line. You choose what stays</small></div>'+icon('chevron-right'),'option')}${btn('exportMemo','<div class="grow">Export<small>All of it, one Markdown file for each subject</small></div>','option')}`
}
// "Forget…" takes away what speaks of it; the rest is kept under the subject it is nearest to.
const near=t=>t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'').split(/[^a-z0-9]+/).filter(w=>w.length>3)
const meets=(a,b)=>a.some(w=>b.some(y=>y.startsWith(w.slice(0,5))||w.startsWith(y.slice(0,5))))
const nearest=t=>MEMO.find(l=>meets(near(t),near(l.t+' '+l.in)))?.in||'About you'
function forgetLines(l,say){
 const had=[...MEMO]
 MEMO.splice(0,1e9,...had.filter(y=>!l.includes(y)));forgot.unshift(...l)
 closeSheet(false);redraw()
 undo(say,()=>{MEMO.splice(0,1e9,...had);forgot=forgot.filter(y=>!l.includes(y));redraw()})
}
function keepLines(l,say){
 MEMO.push(...l);closeSheet(false);redraw()
 undo(say,()=>{for(const y of l)MEMO.splice(MEMO.indexOf(y),1);redraw()})
}
const plural=(n,w)=>`${n} ${w}${n>1?'s':''}`
const memoryActs={
 subject(n){
  sheet(esc(n),join(MEMO.filter(l=>l.in===n),l=>{const i=MEMO.indexOf(l);return `<div class="kept"><div class="grow"><textarea rows="1" aria-label="A thing it keeps" autocomplete="off" enterkeyhint="done" data-memo="${i}">${esc(l.t)}</textarea><small>${esc(born(l))}</small></div>${ib('forgetmemo:'+i,'x','Forget: '+l.t)}</div>`}))
  sheetKeys();$('[data-act=close]')?.focus({preventScroll:true,focusVisible:false})
  // Put right in place: it is kept when the field is left, and the page behind says it too.
  const behind=()=>{const s=$(`main [data-act="subject:${CSS.escape(n)}"] .clip`);if(s)s.textContent=MEMO.filter(y=>y.in===n).map(y=>y.t).join('. ')}
  $('.sheet').addEventListener('keydown',e=>{if(e.key==='Enter'&&e.target.dataset.memo){e.preventDefault();e.target.blur()}})
  $('.sheet').addEventListener('change',e=>{
   const l=MEMO[e.target.dataset.memo],v=e.target.value.replace(/\s+/g,' ').trim(),was=l?.t
   if(!l||v===was)return
   if(refused())return e.target.value=was
   if(!v)return forgetLines([l],'Forgotten.')
   l.t=v;behind();undo('Corrected.',()=>{l.t=was;closeSheet(false);redraw()})
  })
 },
 forgetmemo:i=>forgetLines([MEMO[i]],'Forgotten.'),
 forgot:()=>sheet('Forgotten',`<p class="note">Kept 30 days, then erased for good.</p>`+join(forgot,(l,i)=>`<div class="kept"><div class="grow">${esc(l.t)}</div>${btn('backMemo:'+i,'Bring back','choice')}</div>`)),
 backMemo(i){const [l]=forgot.splice(i,1);MEMO.push(l);closeSheet(false);redraw();toast(`Back under ${l.in}.`)},
 sayMemo(){sheet('Say what to change',`<p class="note">“I moved to Lyon”, “Forget the cooking”.</p><label class="askit"><input id="memoText" autocomplete="off" aria-label="Say what to change">${btn('saidMemo',icon('arrow-up'),'primary ib','Send')}</label>`);sheetKeys();$('#memoText').focus()},
 saidMemo(){
  const v=$('#memoText').value.trim(),m=v.match(/^(?:please )?(?:forget|delete|oublie|efface)\b(.*)/i)
  if(!v)return $('#memoText').focus()
  if(refused())return
  if(!m)return keepLines([{in:nearest(v),t:v[0].toUpperCase()+v.slice(1),from:'',at:Date.now()}],`Kept under ${nearest(v)}.`)
  const l=MEMO.filter(y=>meets(near(m[1]),near(y.t+' '+y.in)))
  l.length?forgetLines(l,plural(l.length,'line')+' forgotten.'):toast('Nothing it keeps speaks of that.')
 },
 bring(){
  sheet('From another assistant',found?`<p class="note">${plural(found.length,'line')} found. Turn off what is wrong, or what it should not know.</p>${join(found,(l,i)=>`<button type="button" class="option" role="switch" aria-checked="${l.on}" data-act="takeMemo:${i}"><div class="grow">${esc(l.t)}</div><i class="sw"></i></button>`)}<div class="decisions">${btn('readMemo:no','Start again')}${btn('keepMemo','Keep '+found.filter(l=>l.on).length,'primary')}</div>`:
   `<p class="note">Give this to the other assistant, then paste its answer.</p><div class="wish"><p>${WISH}</p>${btn('copyWish',icon('copy')+'Copy','choice')}</div><textarea id="bringText" rows="4" aria-label="Its answer" placeholder="Its answer"></textarea>${btn('readMemo','Read it','primary wide')}`)
 },
 copyWish:()=>copyText(WISH),
 // Its answer comes in lines: titles, fences, bullets and dates before a line are left out.
 readMemo(no){
  const l=no?[]:$('#bringText').value.split('\n').map(l=>l.trim()).filter(l=>!/^(#|```|\*\*.*\*\*:?$)|:$/.test(l)).map(l=>l.replace(/^(?:[-*•]|\d+[.)])\s*/,'').replace(/^\[[^\]]*\]\s*[-–—:]?\s*/,'').trim()).filter(Boolean)
  found=l.length?l.map(t=>({t,on:true})):null
  if(!found&&!no)return toast('Paste its answer first.')
  memoryActs.bring()
 },
 takeMemo(i){found[i].on=!found[i].on;memoryActs.bring()},
 keepMemo(){
  if(refused())return
  const l=found.filter(y=>y.on).map(y=>({in:nearest(y.t),t:y.t,from:'',at:Date.now()}))
  found=null;keepLines(l,plural(l.length,'line')+' kept.')
 },
 exportMemo:()=>toast('memory.zip is in your downloads.')
}
