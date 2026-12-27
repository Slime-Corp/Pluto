// Nothing stands under a message. Held, it lifts off the page, which blurs, and what can be done with it comes with its
// time. The finger may stay down, slide to a line and let go. A right click, or Enter, does the same.
let lifted=false
const HOLD=420
function lift(msg,y){
 // Measured at its own size, not as it sinks under the finger.
 msg.classList.remove('held');msg.style.transition='none'
 const n=Number(msg.dataset.message),{own,bot}=texts[n],P=phone.getBoundingClientRect(),m=msg.getBoundingClientRect(),page=$('main').getBoundingClientRect()
 const box=own?msg.querySelector('.prose').getBoundingClientRect():m,pad=own||bot?0:12
 const seen=Math.max(0,page.top-box.top),h=Math.min(box.height-seen,P.height*.42)
 const from=Math.max(seen,Math.min((y??box.top)-box.top-h/2,box.height-h))
 const row=(act,i,name)=>btn(act+':'+n,icon(i)+name,'option')
 lay(`<div class="peek ${own?'own':''}" role="dialog" aria-modal="true" aria-label="Message"><div class="lifted"></div><div class="acts"><small>${clock()}${own?'':' · '+(bot?esc(BOT.name):modelName())}</small>${row('copy','copy','Copy')}${own?row('edit','pencil',bot?'Write it again':'Change it'):bot?'':row('retry','rotate-cw',isCode()?'Ask again':'Ask again…')}${row('quote','quote','Quote')}${own?'':row('aloud','volume-2','Read aloud')}${own||bot?'':row('copyHere','git-fork','Go on in a copy')}${row('select','text-align-start','Select text')}</div></div>`)
 const up=$('.lifted'),acts=$('.acts'),source=own?msg.querySelector('.prose'):msg,copy=source.cloneNode(true),look=getComputedStyle(source)
 copy.removeAttribute('data-message');copy.inert=true;up.append(copy)
 if(bot||own)up.classList.add('bubble')
 up.style.cssText=`left:${box.left-P.left-pad}px;width:${box.width+2*pad}px;height:${h+2*pad}px`
 copy.style.cssText=`padding:${look.padding};line-height:${look.lineHeight};white-space:${look.whiteSpace};background:none;margin:0;max-width:none;width:${box.width}px;transform:translate(${pad}px,${pad-from}px)`
 const was=box.top+from-P.top-pad,top=Math.max(44,Math.min(was,P.height-acts.offsetHeight-h-2*pad-44))
 up.style.top=top+'px'
 acts.style.top=top+h+2*pad+10+'px'
 acts.style[own?'right':'left']=(own?P.right-box.right:box.left-P.left)+'px'
 if(!still.matches)up.animate([{transform:`translateY(${was-top}px) scale(.98)`},{transform:'none'}],{duration:260,easing:'cubic-bezier(.2,1.1,.3,1)'})
 msg.style.transition=''
 lifted=true
 acts.querySelector('button').focus({preventScroll:true,focusVisible:y===undefined})
}
function overAct(e){
 const at=document.elementFromPoint(e.clientX,e.clientY)?.closest('.acts button')
 for(const b of all('.acts button'))b.classList.toggle('over',b===at)
 return at
}
