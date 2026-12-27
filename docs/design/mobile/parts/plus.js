// What + adds, above it, as in Claude's phone app. The lines are the place's own, with the desktop's words. Photos and
// files are pretended here: nothing opens the camera nor the disk.
const added={}
const extras=()=>added[key()]??={files:[],modes:[]}
const MODES={research:['text-search','Research'],web:['globe','Web search'],plan:['list-todo','Plan first']}
const DEVICE=[['camera','camera','Camera'],['photos','image','Photos'],['files','paperclip','Files']]
const OWN={
 chat:[['mode:research',...MODES.research],['mode:web',...MODES.web]],
 code:[['mention:file','file-text','A file of the project'],['mention:skill','skill-chip','A skill'],['mention:pr','git-pull-request-arrow','A pull request'],['mode:plan',...MODES.plan]],
 bot:[['followPage','globe','Follow a page'],['followThread','square-terminal','Follow a thread'],['remind','clock','Remind me']]
}
let plusTyping=false
function openPlus(){
 const own=OWN[route.page==='bot'?'bot':isCode()?'code':'chat']
 const line=([act,i,name])=>{
  const mode=act.startsWith('mode:')&&extras().modes.includes(act.slice(5))
  return `<button type="button" class="option" data-act="${act}" ${act.startsWith('mode:')?`role="menuitemcheckbox" aria-checked="${mode}"`:'role="menuitem"'}>${icon(i)}<span class="grow">${name}</span>${mode?icon('check'):''}</button>`
 }
 plusTyping=app.classList.contains('typing')
 lay(`<div class="plusmenu" role="menu" aria-label="Add">${join(DEVICE.map(([k,i,n])=>['attach:'+k,i,n]),line)}<hr>${join(own,line)}</div>`)
 const P=phone.getBoundingClientRect(),field=$('#composer').getBoundingClientRect(),menu=$('.plusmenu')
 menu.style.bottom=P.bottom-field.top+8+'px'
 menu.style.left=field.left-P.left+'px'
 menu.style.maxHeight=field.top-P.top-52+'px'
 $('[data-act="plus"]').classList.add('open')
 menu.querySelector('button').focus({preventScroll:true,focusVisible:false})
}
const chips=()=>{
 const {files,modes}=added[key()]||{files:[],modes:[]}
 return files.length||modes.length?`<div class="chips">${join(files,(f,i)=>btn('unattach:'+i,icon(f[0])+`<span class="clip">${esc(f[1])}</span>`+icon('x'),'chip','Take out '+f[1]))}${join(modes,m=>btn('mode:'+m,icon(MODES[m][0])+MODES[m][1]+icon('x'),'chip on','Turn off '+MODES[m][1]))}</div>`:''
}
function again(focus=plusTyping){redraw();if(focus)$('textarea')?.focus()}
// A word added in the field, apart from what stands before it.
function addWord(word){
 const had=drafts[key()]||''
 setField(had+(had&&!/\s$/.test(had)?' ':'')+word)
}
const MENTION={
 file:['A file of the project',()=>DIFF.map(f=>['file-text',f.path,'@'+f.path])],
 skill:['A skill',()=>SKILLS.map(([name,say])=>['skill-chip',name,'/'+name,say])],
 pr:['A pull request',()=>[['git-pull-request-arrow','#128','#128','From a2-timeline, three commits']]]
}
const SKILLS=[['release-notes','Reads the commits since the last tag'],['review-of-a-change','Two passes, then the tests'],['diagrams','Draws the parts and the flows']]
let mentions=[]
const plusActs={
 plus:openPlus,
 attach(k){
  const n=extras().files.length+1
  extras().files.push({camera:['camera','Photo '+n+'.jpg'],photos:['image','Image '+n+'.png'],files:['file-text','Document '+n+'.pdf']}[k])
  again()
 },
 unattach(i){extras().files.splice(i,1);again(app.classList.contains('typing'))},
 mode(m){const l=extras().modes,at=l.indexOf(m),typing=sheetOpen()?plusTyping:app.classList.contains('typing');at<0?l.push(m):l.splice(at,1);again(typing)},
 mention(k){
  const [title,list]=MENTION[k]
  mentions=list()
  sheet(title,join(mentions,([i,name,,say],n)=>btn('mentioned:'+n,icon(i)+`<div class="grow">${esc(name)}${say?`<small>${esc(say)}</small>`:''}</div>`,'option')))
 },
 mentioned(n){addWord(mentions[n][2]+' ')},
 remind(){addWord('Rappelle-moi de ')},
 followThread(){
  const left=T.filter(t=>['works','waits'].includes(t.state)&&!BOT.follows.some(f=>f.open===t.id))
  sheet('Follow a thread',join(left,t=>btn('followed:'+t.id,mark(t.state)+`<div class="grow">${esc(t.title)}<small>${PROJECTS[t.project][0]}</small></div>`,'option')))
 },
 followed(id){
  const t=byId(id)
  follow({kind:'thread',title:t.title,say:t.state==='waits'?'Waits for you':'At work',at:now,open:id},`Je te dis quand « ${t.title} » a fini.`)
 },
 // It never chooses where to look by itself: the address is yours.
 followPage(){
  sheet('Follow a page',`<label>Address<input id="pageUrl" autocomplete="off" spellcheck="false" placeholder="example.org/releases"></label><label>Tell me when<input id="pageWhen" autocomplete="off" placeholder="it changes"></label><p class="note">Looked at every hour, without a model until it changes.</p>${btn('pageFollowed','Follow','primary wide')}`)
  sheetKeys();$('#pageUrl').focus()
 },
 pageFollowed(){
  const host=$('#pageUrl').value.trim().replace(/^https?:\/\//,''),when=$('#pageWhen').value.trim()
  if(!host)return $('#pageUrl').focus()
  follow({kind:'page',title:when?when[0].toUpperCase()+when.slice(1):host,say:host,at:now},`Je regarde ${host} toutes les heures, et je ne t'écris que si ${when||'ça change'}.`)
 }
}
function follow(f,it){
 BOT.follows.push({id:'f'+Date.now(),...f})
 ;(sent.bot??=[]).push({it})
 draw();feel('joy',1200)
}
