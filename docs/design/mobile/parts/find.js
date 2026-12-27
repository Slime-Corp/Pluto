// The search reads what the phone keeps: names, words said, commands run, files and lines changed. Accents do not count.
const flat=s=>String(s).toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'')
const bare=s=>String(s).replace(/<[^>]*>/g,' ').replaceAll('&lt;','<').replaceAll('&gt;','>').replaceAll('&amp;','&')
const bodyWords=l=>(l||[]).map(([,data,rows])=>typeof data==='string'?data:data?.text||[].concat(data,...rows||[]).join(' '))
function wordsOf(t){
 const from=t.like||t.id,talk=from==='c1'?CHAT:TALKS[from]
 return [talk&&[talk.ask,talk.head,...bodyWords(talk.body)],
  (turnsOf(t.id)||[]).map(u=>[u.ask,u.head,...bodyWords(u.body),...(u.steps||[]).flatMap(s=>[s[1],s[2],...(s[3]||[]).map(r=>r[0]+' '+r[2])])]),
  (sent[t.id]||[]).map(m=>typeof m==='string'?m:m.you||m.it),
  waits.filter(w=>w.thread===t.id).map(w=>[w.title,w.cmd,w.path]),
  from==='t1'&&DIFF.map(f=>[f.path,...f.hunks.flatMap(h=>h[1].map(l=>l[2]))])].flat(4).filter(Boolean).map(bare)
}
function hit(t,q){
 if(flat([t.title,t.line,PROJECTS[t.project]?.[0]].join(' ')).includes(q))return row(t)
 const s=q.length>1&&wordsOf(t).find(s=>flat(s).includes(q))
 if(!s)return ''
 const at=flat(s).indexOf(q),from=Math.max(0,at-24)
 return btn('open:'+t.id,`${t.project?mark(t.state):''}<div class="grow"><b>${esc(t.title)}</b><span>${from?'…':''}${esc(s.slice(from,at))}<em>${esc(s.slice(at,at+q.length))}</em>${esc(s.slice(at+q.length,at+q.length+60))}</span></div><time>${age(t)}</time>`,'entry hit')
}
const findAll=typed=>{const q=flat(typed);return join(threads().filter(t=>!t.lock&&(put()==='chats'?t.project:put()==='list'?!t.project:true)),t=>hit(t,q))||'<p>Nothing said, run or changed has these words.</p>'}
// One file among those that changed.
function findFile(){
 sheet('Find a file',`<input aria-label="Find a file" placeholder="Part of its name"><div id="results"></div>`,'finder')
 const input=sheetKeys()
 input.oninput=()=>{$('#results').innerHTML=join(DIFF.map((f,i)=>[f,i]).filter(([f])=>flat(f.path).includes(flat(input.value.trim()))),([f,i])=>btn('toFile:'+i,`<div class="grow">${esc(f.path.split('/').at(-1))}<small>${esc(f.path.split('/').slice(0,-1).join('/'))}</small></div>${meta(f.add,f.del)}`,'option'))||'<p>No changed file has that name.</p>'}
 input.oninput()
}
function toFile(i){
 closeSheet(false)
 const f=all('main .file')[i],main=$('main')
 f.open=true;main.scrollTop+=f.getBoundingClientRect().top-main.getBoundingClientRect().top-8
 f.querySelector('summary').focus({preventScroll:true})
}
