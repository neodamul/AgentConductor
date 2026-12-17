// UI messages are addressed by stable IDs; only explicit bindings are localized.
const AC_I18N=(()=>{
  const bindings=new WeakMap();
  let current=Object.hasOwn(AC_MESSAGES,document.documentElement.lang)?document.documentElement.lang:'en';
  function format(id,params={},lang=current){
    const table=AC_MESSAGES[lang]||AC_MESSAGES.en;
    const template=Object.hasOwn(table,id)?table[id]:Object.hasOwn(AC_MESSAGES.en,id)?AC_MESSAGES.en[id]:id;
    return template.replace(/\{([a-zA-Z][a-zA-Z0-9_]*)\}/g,(token,key)=>Object.hasOwn(params,key)?String(params[key]):token);
  }
  function resolve(value){while(typeof value==='function')value=value();return value==null?'':String(value);}
  function write(node,value,attr){const text=resolve(value);if(attr){if(node.getAttribute(attr)!==text)node.setAttribute(attr,text);}else if(node.textContent!==text)node.textContent=text;return text;}
  function bind(node,value,attr=null){
    let slots=bindings.get(node);if(!slots){slots=new Map();bindings.set(node,slots);}
    if(node.nodeType===1)node.removeAttribute(attr?'data-i18n-'+attr:'data-i18n');
    if(typeof value==='function')slots.set(attr,value);else slots.delete(attr);
    return write(node,value,attr);
  }
  function replace(node,...children){
    const slots=bindings.get(node);if(slots)slots.delete(null);
    if(node.nodeType===1)node.removeAttribute('data-i18n');
    // Polls re-render regions with unchanged data; swapping identical nodes flickers, resets hover,
    // focus and scroll, so the region is kept when its markup is the same. Form controls carry
    // state (.value/.checked) that markup does not show, so they are always swapped.
    const form=n=>n.matches?.('input,select,textarea')||n.querySelector?.('input,select,textarea');
    if(children.length&&children.length===node.childNodes?.length&&!form(node)&&children.every((c,k)=>typeof c.isEqualNode==='function'&&!form(c)&&c.isEqualNode(node.childNodes[k])))return;
    node.replaceChildren(...children);
  }
  function textNode(value){const node=document.createTextNode('');bind(node,value);return node;}
  function label(node,value){if(typeof value==='function')replace(node,textNode(value));else bind(node,value);}
  function walk(node){
    if(node.nodeType===1){
      const id=node.getAttribute('data-i18n');if(id)write(node,format(id),null);
      for(const attr of ['title','aria-label','placeholder']){const key=node.getAttribute('data-i18n-'+attr);if(key)write(node,format(key),attr);}
    }
    const slots=bindings.get(node);if(slots)for(const [attr,value] of slots)write(node,value,attr);
    for(const child of Array.from(node.childNodes||[]))walk(child);
  }
  function set(lang){
    const next=Object.hasOwn(AC_MESSAGES,lang)?lang:'en';
    if(next===current)return;
    current=next;document.documentElement.lang=current;
    walk(document.body);document.dispatchEvent(new Event('ac-language-change'));
  }
  document.documentElement.lang=current;walk(document.body);
  return {set,current:()=>current,format,bind,replace,label,text:(node,value)=>bind(node,value),node:textNode};
})();
function acMessage(id,params){return AC_I18N.format(id,params);}
// DD-111: Windows extended-length prefixes (\\?\C:\…, \\?\UNC\server\…, //?/C:/…) never
// reach the screen. Only rendered text and tooltips change; data values sent back to the
// engine, typed input and the Raw logs keep their exact text.
const AC_PATHS=(()=>{
  const fix=t=>t.replace(/\\\\\?\\UNC\\/gi,'\\\\').replace(/\\\\\?\\/g,'').replace(/\/\/\?\/UNC\//gi,'//').replace(/\/\/\?\//g,'');
  const has=t=>t.includes('\\\\?\\')||t.includes('//?/');
  const raw=n=>{for(let e=n.nodeType===1?n:n.parentNode;e&&e.nodeType===1;e=e.parentNode)if(e.tagName==='TEXTAREA'||e.tagName==='SCRIPT'||e.classList.contains('raw-log'))return true;return false;};
  const attrs=n=>{for(const a of ['title','aria-label']){const v=n.getAttribute(a);if(v&&has(v))n.setAttribute(a,fix(v));}};
  function walk(n){
    if(n.nodeType===3){if(has(n.data)&&!raw(n))n.data=fix(n.data);return;}
    if(n.nodeType!==1||raw(n))return;
    attrs(n);for(const c of n.childNodes)walk(c);
  }
  walk(document.body);
  new MutationObserver(list=>{for(const m of list){
    if(m.type==='childList')for(const n of m.addedNodes)walk(n);
    else if(m.type==='characterData')walk(m.target);
    else if(!raw(m.target))attrs(m.target);
  }}).observe(document.body,{subtree:true,childList:true,characterData:true,attributes:true,attributeFilter:['title','aria-label']});
  return {fix};
})();
// GitHub #279: the time since a recorded start as m:ss, never negative.
const AC_ELAPSED=(from,now=Date.now())=>{const s=Math.max(0,Math.floor((now-from)/1000));return Math.floor(s/60)+':'+String(s%60).padStart(2,'0');};
// GitHub #297: a running usage query (`quota`, or `quota:<agent>` for one agent) with its time, else ''.
const AC_QUOTA_WAIT=(job,now=Date.now())=>job?.state==='running'&&job.kind==='quota'?acMessage('startup.quota_querying')+' '+AC_ELAPSED(job.started_ms||now,now):'';
// GitHub #273: how long the app has sent no new state, once that is over 6 s (0 = no snapshot yet);
// GitHub #285: idle pages refresh every 5 s plus the reply, so 5 s would flag a normal refresh.
// GitHub #979: say the app stopped answering, not a growing seconds count.
const AC_STALE=(at,now=Date.now())=>at&&now-at>6000?acMessage('common.no_new_state'):'';
// A pressed button shows that its work is running (user request 2026-10-14): it keeps its own
// colors with a moving bar and a progress cursor, so it never looks like a disabled button.
// GitHub #1038: a click outside a slide-panel dialog (on its backdrop) closes it.
// GitHub #1112: only a press that also started on the backdrop closes it; a text selection dragged out of the panel does not.
let acBackdropDown=null;const acOutside=(d,e)=>{const r=d.getBoundingClientRect();return e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom;};
document.addEventListener('mousedown',e=>{acBackdropDown=e.target?.tagName==='DIALOG'&&acOutside(e.target,e)?e.target:null;},true);
document.addEventListener('click',e=>{const d=e.target;if(d?.tagName!=='DIALOG'||!d.open||!d.classList.contains('slide-panel')||acBackdropDown!==d)return;if(acOutside(d,e))d.close('cancel');});
// track() covers a request; hold() keeps the mark while a background job started by it runs.
const AC_PRESS=(()=>{
  let last=null,lastAt=0;
  // GitHub #856: a visible button that clicks a hidden one (Next → prepare) keeps the mark, so the bar stays where it was pressed.
  document.addEventListener('click',e=>{const b=e.target?.closest?.('button');if(b?.getClientRects().length){last=b;lastAt=Date.now();}},true);
  // GitHub #1112: a dialog remembers the page button that opened it (none when a native menu did).
  if(typeof HTMLDialogElement!=='undefined'){const show=HTMLDialogElement.prototype.showModal;HTMLDialogElement.prototype.showModal=function(){this.acOpener=Date.now()-lastAt<2000&&!last?.closest('dialog')?last:null;return show.call(this);};}
  function mark(b,on){if(!b?.classList)return;b.classList.toggle('is-busy',!!on);if(on)b.setAttribute('aria-busy','true');else b.removeAttribute('aria-busy');acSyncWaiting();}
  // A press can start several requests; the bar stays until the last one ends (GitHub #856).
  // A dialog button closes its dialog before the request runs; the bar goes to the button that opened it.
  function track(promise){let b=Date.now()-lastAt<2000?last:null;if(b&&!b.getClientRects().length){const opener=b.closest('dialog')?.acOpener;b=opener?.getClientRects().length?opener:null;}if(!b)return promise;b.dataset.pending=String((+b.dataset.pending||0)+1);mark(b,true);return Promise.resolve(promise).finally(()=>{const left=(+b.dataset.pending||1)-1;if(left)b.dataset.pending=String(left);else{delete b.dataset.pending;if(!b.dataset.held)mark(b,false);}});}
  function hold(b,on){if(!b?.classList)return;if(on){b.dataset.held='1';mark(b,true);}else if(b.dataset.held){delete b.dataset.held;if(!b.dataset.pending)mark(b,false);}}
  return {track,hold};
})();
// GitHub #285: a request the operator started (not a refresh) marks the pressed button and, once it
// has waited 1 s, is named with its time on the status line, so no press goes unanswered.
const AC_WAIT=(()=>{
  const quiet=new Set(['render_markdown','snapshot','client_timeout','update_status','check_update','mcp_source_suggestions','chat_history','workspaces','task','coordinator','quota']);
  const open=new Map();let next=0;
  function watch(kind,promise){if(quiet.has(kind))return promise;const id=++next;open.set(id,{kind,at:Date.now()});acSyncWaiting();return AC_PRESS.track(Promise.resolve(promise).finally(()=>open.delete(id))).finally(acSyncWaiting);}
  function text(now=Date.now()){let first=null;for(const w of open.values())if(!first||w.at<first.at)first=w;return first&&now-first.at>=1000?acMessage('common.waiting_reply',{value1:first.kind.replaceAll('_',' '),value2:AC_ELAPSED(first.at,now)}):'';}
  return {watch,text,pending:()=>open.size>0};
})();
// GitHub #1112: any open operator request also runs a bar along the bottom status bar,
// so a press is answered even when its button is small, hidden or was a native menu item.
// GitHub #1175: a held background job does not; its own button shows it, and a hold on a hidden page outlived the run.
function acSyncWaiting(){const on=typeof AC_WAIT!=='undefined'&&AC_WAIT.pending();document.documentElement?.classList.toggle('ac-waiting',on);}

// GitHub #1340: a custom CLI's hand-typed IDs are offered only after a probe of this executable accepted them.
function acPickerModels(p){const c=p?.catalog,ids=c?.models||[];if((p?.parser||'custom')!=='custom'||c?.origin!=='manual'||p.model_discovery)return ids;return ids.filter(m=>c.checks?.[m]?.verified&&c.checks[m].executable===p.executable);}
// GitHub #654 (approved design): the UI shows "Claude Code", "Codex" and "OpenCode"; the profile id (`claude`) stays the internal name.
// Two profiles of one CLI stay apart as "Claude Code · work".
const AC_AGENT_NAMES = { claude: 'Claude Code', codex: 'Codex', opencode: 'OpenCode' };
// GitHub #1071: a profile's own display name wins over the provider name.
const acAgentBase = p => p?.name?.trim() || AC_AGENT_NAMES[p?.parser] || '';
function acAgentName(profile, profiles = []) {
  const base = acAgentBase(profile);
  if (!base) return profile?.id || '';
  return profiles.filter(p => acAgentBase(p) === base).length > 1 ? `${base} · ${profile.id}` : base;
}


function acCoordinatorFallbackText(route) {
  const reason = acMessage(route.reason === 'rate_limit' ? 'room.handoff_rate_limited'
    : route.reason === 'unreachable' ? 'room.provider_unreachable'
    : route.reason === 'unavailable' ? 'room.handoff_service_unavailable' : 'room.account_quota_exhausted');
  const reset = route.available_at ? ' ' + acMessage('room.handoff_reset_time', {
    time: new Date(route.available_at * 1000).toLocaleString(AC_I18N.current())
  }) : '';
  return acMessage('room.coordinator_fallback_detail', {from:route.from,to:route.to,reason}) + reset;
}

// GitHub #1219: one attribute on the root switches the activity log between summaries and details.
function acActivityDetails(on) {
  document.documentElement.dataset.activityDetails = on === false ? 'off' : 'on';
}

// #1165: localize the icon and expose the state on the control that owns the action.
function acDisclosure(icon, open, prefix, control = icon) {
  icon.classList.add('disclosure');
  icon.classList.toggle('open', open);
  if (icon !== control) icon.setAttribute('role', 'img');
  control.setAttribute('aria-expanded', String(open));
  const label = () => acMessage(prefix + (open ? '_collapse' : '_expand'));
  AC_I18N.bind(icon, label, 'aria-label');
  AC_I18N.bind(icon, label, 'title');
}
// GitHub #1339: the models tag lists the newest model first (higher version numbers first, numberless aliases last);
// Claude's `default` alias is left out because the agent's CLI default model is shown above it.
function acNewestModels(p){const nums=m=>(m.replace(/\[[^\]]*\]/g,'').match(/\d+/g)||[]).map(Number),ids=(p?.catalog?.models||[]).filter(m=>!(p.parser==='claude'&&m==='default'));return [...ids].sort((a,b)=>{const x=nums(a),y=nums(b);if(!x.length!==!y.length)return x.length?-1:1;for(let i=0;i<Math.max(x.length,y.length);i++){const d=(y[i]??-1)-(x[i]??-1);if(d)return d;}return a.localeCompare(b);});}
