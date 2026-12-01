// DD-171 (GitHub #115) and DD-190 (#185): coordinator chat on the workspace screen as a persistent, terminal-style transcript; the server keeps the conversation and the answer arrives with the chat job's snapshot (GitHub #261: its own slot, next to a plan).
function chatUi({q,request,state,notice,stale=()=>''}) {
 let turns=[],waiting=null,workingNode=null,statusNode=null,loading=null,ready=false,recall=-1,draft='',unsure=null;
 const box=()=>q('chat');
 // GitHub #998: like the approved design, the panel names the Workspace and the current Goal under its heading.
 function setOpen(open){box().hidden=!open;q('chat-button').setAttribute('aria-expanded',String(open));if(open){q('chat-context').textContent=acMessage('startup.chat_context',{value1:q('workspace-name').textContent.trim()});q('chat-input').focus();}}
 const node=(tag,cls,text)=>{const n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n;};
 // Fenced code blocks keep their layout in <pre>; other text keeps its line breaks.
 function blocks(text){return text.split(/^```[^\n]*\n?/m).flatMap((part,i)=>part.trim()?[i%2?node('pre','chat-code',part.replace(/\n$/,'')):node('p','',part.trim())]:[]);}
 // GitHub #1020: speakers read apart — the coordinator on the left in a neutral bubble, the operator on the right in an accent bubble, each under a name and time line.
 const clock=ms=>new Date(ms).toLocaleTimeString([],{hour:'2-digit',minute:'2-digit',hour12:false});
 function message(who,at,extra,agent){const d=node('div','chat-msg '+who+(extra?' '+extra:'')),name=node('span','chat-who'),bubble=node('div','chat-bubble');name.append(node('b','',who==='operator'?acMessage('startup.chat_you'):acMessage('startup.chat_coordinator')));if(agent)name.append(' · '+agent);if(at)name.append(' · '+clock(at));d.append(name,bubble);return [d,bubble];}
 function turnNode(t){const who=t.role==='operator'?'operator':'coordinator',[d,bubble]=message(who,t.at,t.error?'error':'',t.coordinator);if(who==='operator')bubble.append(node('p','',t.text));else if(t.html&&!t.error){bubble.className+=' chat-markdown';bubble.innerHTML=t.html;}else bubble.append(...blocks(t.text));if(t.fallback){const route=node('p','small muted');AC_I18N.text(route,()=>acCoordinatorFallbackText(t.fallback));d.insertBefore(route,bubble);}return d;}
 // GitHub #514: the working bubble carries the CLI's recent tool lines; the 1 s timer touches only its status label, and a reader who scrolled up is not pulled down.
 const atBottom=l=>l.scrollHeight-l.scrollTop-(l.clientHeight||0)<=24;
 function draw(follow=false){const log=q('chat-log'),pane=q('chat-thread'),stick=follow||atBottom(pane),top=pane.scrollTop;const nodes=turns.map(turnNode);workingNode=waiting?workingBubble():null;if(workingNode)nodes.push(workingNode);log.replaceChildren(...nodes);pane.scrollTop=stick?pane.scrollHeight:top;q('chat-send').disabled=!!waiting;q('chat-new').disabled=!!waiting||!turns.length;}
 const job=()=>{const j=state()?.chat_job;return waiting?.job&&j?.id===waiting.job?j:null;};
 function workingBubble(){const [d,bubble]=message('coordinator',null,'working');statusNode=node('span','chat-status',workingText());bubble.append(statusNode);for(const item of (job()?.progress||[]).slice(-8))bubble.append(node('div','chat-progress '+item.kind,(item.kind==='tool'?'▸ ':'')+item.text));return d;}
 const age=ms=>{const s=Math.max(0,Math.floor((Date.now()-ms)/1000));return s<60?s+'s':Math.floor(s/60)+'m '+String(s%60).padStart(2,'0')+'s';};
 const outputText=()=>{const o=job()?.output;if(!o)return '';return o.bytes>0&&o.updated_ms?acMessage('startup.chat_last_output',{value1:age(o.updated_ms)}):acMessage('startup.chat_no_output');};
 // GitHub #279: counted from the job's start; the page's 1 s timer redraws it and adds the age of the last snapshot.
 const workingText=()=>{const late=stale(),out=outputText();return acMessage('startup.chat_working')+' '+AC_ELAPSED(waiting.at)+(out?' · '+out:'')+(late?' · '+late:'');};
 function tick(){if(waiting&&statusNode)statusNode.textContent=workingText();}
 const sendable=()=>turns.filter(t=>t.role==='operator').map(t=>t.text);
 function load(){if(!loading)loading=request({kind:'chat_history'}).then(r=>{if(unsure)reconcile(r.turns);else if(!waiting)turns=r.turns.map(({role,text,at,html,coordinator,fallback})=>({role,text,at,html,coordinator,fallback}));ready=true;settle();draw();}).catch(()=>{loading=null;});return loading;}
 async function send(){const text=q('chat-input').value.trim();if(!text||waiting)return;await load();if(waiting)return;const before=sendable().length;turns.push({role:'operator',text,at:Date.now()});q('chat-input').value='';recall=-1;waiting={at:Date.now()};draw(true);try{const r=await request({kind:'chat',revision:state().chat_revision,text});waiting={job:r.id,at:waiting.at};}catch(e){await resync(text,e,before);}draw();}
 // A timed-out send may have started a job; failed history reads keep the outcome pending until it can be reconciled.
 async function resync(text,error,before){unsure={text,error,before};loading=null;ready=false;await load();}
 function reconcile(stored){const {text:sent,error,before}=unsure;unsure=null;waiting=null;turns=stored.map(({role,text,at,html,coordinator,fallback})=>({role,text,at,html,coordinator,fallback}));if(stored.filter(t=>t.role==='operator').length>before)return;const typed=q('chat-input').value;q('chat-input').value=sent+(typed?'\n'+typed:'');turns.push({role:'assistant',error:true,text:error.message,at:Date.now()});}
 // Follows the job: shows the answer or the failure once, and picks up a chat that was running when the screen reopened.
 // GitHub #664: a usage limit is named as such, with its reset time, and points at choosing another coordinator.
 function chatFailure(error){if(/usage limit|hit your limit|usage_limit|quota (exceeded|exhausted)|rate.?limit/i.test(error)){const at=/try again at ([^"\\}\n]*?)\.?(?:["\\}\n]|$)/i.exec(error)?.[1];return acMessage('startup.chat_quota_error',{value1:at?acMessage('startup.chat_quota_resets',{value1:at}):''});}return acMessage('startup.chat_error',{value1:error});}
 function settle(){const s=state();if(!s||!ready)return;const job=s.chat_job;if(waiting&&!waiting.job)return;if(waiting){if(job?.id!==waiting.job)return;if(job.state==='completed'&&s.chat?.job===job.id){turns.push({role:'assistant',text:s.chat.answer,html:s.chat.html,coordinator:s.chat.coordinator,fallback:s.chat.fallback,at:Date.now()});waiting=null;}else if(['failed','interrupted','stopped'].includes(job.state)){turns.push({role:'assistant',error:true,text:chatFailure(job.error||job.state),at:Date.now()});waiting=null;}draw();return;}
  if(turns.at(-1)?.role!=='operator'||job?.kind!=='chat')return;if(job.state==='running'){waiting={job:job.id,at:job.started_ms||Date.now()};draw();}else if(job.state==='completed'&&s.chat?.job===job.id){turns.push({role:'assistant',text:s.chat.answer,html:s.chat.html,coordinator:s.chat.coordinator,fallback:s.chat.fallback,at:Date.now()});draw();}}
 function update(){if(!state())return;if(!ready){load();return;}settle();if(waiting)draw();}
 // A different workspace has its own conversation.
 function reset(){turns=[];waiting=null;unsure=null;loading=null;ready=false;recall=-1;draw();}
 function step(dir){const h=sendable();if(!h.length)return;let i=(recall<0?h.length:recall)+dir;if(i<0)return;if(recall<0)draft=q('chat-input').value;if(i>=h.length){recall=-1;q('chat-input').value=draft;return;}recall=i;q('chat-input').value=h[i];}
 q('chat-log').addEventListener('click',e=>{const link=e.target.closest?.('.chat-markdown a');if(!link)return;e.preventDefault();request({kind:'open_chat_link',url:link.getAttribute('href')}).catch(error=>notice(error.message,true));});
 q('chat-button').onclick=()=>setOpen(box().hidden);
 if(typeof MutationObserver!=='undefined')new MutationObserver(()=>{if(document.querySelector('dialog.slide-panel[open]'))setOpen(false);}).observe(document.body,{subtree:true,attributes:true,attributeFilter:['open']});
 q('chat-close').onclick=()=>setOpen(false);q('chat-close-bottom').onclick=()=>setOpen(false);
 // GitHub #1038: a press outside the chat closes it, like the other slide panels; modal dialogs keep it.
 document.addEventListener('pointerdown',e=>{if(box().hidden||box().contains(e.target)||q('chat-button').contains(e.target)||e.target.closest?.('dialog[open]'))return;setOpen(false);},true);
 // GitHub #998: a click on the dimmed content outside the slide-over closes it, as in the design.
 if(typeof document!=='undefined'&&document.addEventListener)document.addEventListener('mousedown',e=>{if(!box().hidden&&!box().contains(e.target)&&!q('chat-button').contains(e.target))setOpen(false);});
 q('chat-new').onclick=async()=>{if(waiting)return;try{await request({kind:'chat_reset'});turns=[];recall=-1;draw();}catch(e){notice(e.message,true);}};
 q('chat-form').onsubmit=e=>{e.preventDefault();send();};
 // Enter sends and Shift+Enter breaks the line, like a terminal prompt; Up/Down recall earlier questions.
 q('chat-input').addEventListener('keydown',e=>{if(e.isComposing)return;if(e.key==='Enter'&&!e.shiftKey&&!e.altKey){e.preventDefault();send();}else if(e.key==='Escape')setOpen(false);else if(e.key==='ArrowUp'&&(recall>=0||!q('chat-input').value)){e.preventDefault();step(-1);}else if(e.key==='ArrowDown'&&recall>=0){e.preventDefault();step(1);}});
 return {update,reset,tick,busy:()=>!!waiting,turns:()=>turns.slice()};
}
