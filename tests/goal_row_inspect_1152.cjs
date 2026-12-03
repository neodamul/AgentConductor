// GitHub #1152: clicking a Goal row (outside its buttons) or Enter on the focused row inspects it: the row is highlighted
// and shows its Phase states, and the active Goal does not change. Expand/Collapse is disabled with nothing to expand.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('goal row inspect skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-goal-row-inspect-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms)),fail=m=>{throw Error(m);};
const now=Date.UTC(2026,11,1,3);
const phase=(id,stage)=>({id,name:'Phase '+id,stage,task:[1],verification:[],completed:stage==='completed'?[1]:[]});
const preset=`SIM.home.slugs=[
 {slug:'active-goal',goal:'Active goal.\\nSecond line.\\nThird line.',active:true,created_ms:${now},plan:{phases:[]},progress:{stage:'phase',current_phase:'01',phases:${JSON.stringify([phase('01','task')])}}},
 {slug:'phased-goal',goal:'Inspect me.\\nSecond line.\\nThird line.',active:false,created_ms:${now-86400000},plan:{phases:[]},progress:{stage:'phase',current_phase:'02',phases:${JSON.stringify([phase('01','completed'),phase('02','task'),phase('03','pending')])}}},
 {slug:'short-goal',goal:'One line.',active:false,created_ms:${now-2*86400000},plan:{phases:[]},progress:{stage:'draft',phases:[]}}];`;
const probe=`(()=>{const rows=[...document.querySelectorAll('#start-goal-list .goal-list-row')];return rows.map(r=>{const t=r.querySelector('.goal-row-toggle'),ph=r.querySelector('.goal-phases');return {slug:r.dataset.slug,active:r.classList.contains('active'),inspected:r.classList.contains('inspected'),current:r.getAttribute('aria-current'),tab:r.tabIndex,toggle:t&&{disabled:t.disabled,expanded:t.getAttribute('aria-expanded'),title:t.title},phases:ph?(ph.hidden||!ph.getClientRects().length?'hidden':ph.querySelectorAll('.phase-tag').length):null,frame:getComputedStyle(r).boxShadow};});})()`;
(async()=>{try{for(const [width,theme,lang] of [[1280,'light','en'],[840,'dark','ko']]){const b=await launch(chrome,{width,height:900});try{
 const url=pathToFileURL(path.join(dir,'app.html')).href;await b.goto(url);await b.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(preset)})`);await b.goto(url);await wait(1500);
 await b.eval(`document.documentElement.dataset.theme='${theme}';AC_I18N.set('${lang}');document.querySelectorAll('dialog[open]').forEach(d=>d.close());document.getElementById('start-goal-list-open').click()`);await wait(900);
 const tag=`${width}/${theme}/${lang}`;const by=(rows,slug)=>rows.find(r=>r.slug===slug)||fail(tag+' missing row '+slug);
 let rows=await b.eval(probe);
 if(rows.some(r=>r.inspected))fail(tag+' nothing is inspected at first: '+JSON.stringify(rows));
 if(by(rows,'phased-goal').phases!=='hidden')fail(tag+' an inactive Goal keeps its Phases folded: '+JSON.stringify(rows));
 const short=by(rows,'short-goal');if(!short.toggle?.disabled||!short.toggle.title)fail(tag+' a one-line Goal without Phases has a disabled toggle with a reason: '+JSON.stringify(short));
 if(by(rows,'phased-goal').toggle?.disabled!==false)fail(tag+' a Goal with Phases can expand: '+JSON.stringify(rows));
 const mark=await b.eval('SIM.log.length');
 await b.eval(`document.querySelector('#start-goal-list .goal-list-row[data-slug="phased-goal"] .goal-row-info').click()`);await wait(200);
 rows=await b.eval(probe);const p=by(rows,'phased-goal');
 if(!p.inspected||p.current!=='true'||p.phases!==3||p.toggle.expanded!=='true')fail(tag+' a row click inspects and expands it: '+JSON.stringify(p));
 if(p.frame==='none')fail(tag+' the inspected row has a frame, not only a color: '+JSON.stringify(p));
 if(!by(rows,'active-goal').active||by(rows,'active-goal').inspected)fail(tag+' inspecting does not change the active Goal: '+JSON.stringify(rows));
 const sent=await b.eval(`SIM.log.slice(${mark}).filter(r=>!['snapshot','room_snapshot'].includes(r.kind)).map(r=>r.kind)`);
 if(sent.length)fail(tag+' inspecting sends no request: '+JSON.stringify(sent));
 // Keyboard: Enter on the focused short row moves the highlight there; its disabled toggle stays closed.
 await b.eval(`document.querySelector('#start-goal-list .goal-list-row[data-slug="short-goal"]').focus()`);
 await b.eval(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}))`);await wait(200);
 rows=await b.eval(probe);
 if(!by(rows,'short-goal').inspected||by(rows,'phased-goal').inspected||by(rows,'short-goal').toggle.expanded!=='false')fail(tag+' Enter inspects the focused row: '+JSON.stringify(rows));
 // A button inside the row keeps its own action and does not inspect.
 await b.eval(`document.querySelector('#start-goal-list .goal-list-row[data-slug="phased-goal"] .goal-row-toggle').click()`);await wait(150);
 rows=await b.eval(probe);if(by(rows,'phased-goal').inspected)fail(tag+' the toggle does not inspect: '+JSON.stringify(rows));
 console.log('goal row inspect',tag,'ok');
}finally{await b.close();}}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
