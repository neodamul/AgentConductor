// GitHub #1169: a run Goal's row has a labelled Tokens button beside the folder; it opens the token usage dialog with the
// Goal total, a by-agent and a by-task table (numbers right aligned); unreported tasks stay out of the totals.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('goal token usage skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-goal-tokens-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms)),fail=m=>{throw Error(m);};
const preset=`SIM.home.slugs=[{slug:'token-rotation',goal:'Rotate refresh tokens.',active:true,created_ms:${Date.UTC(2026,10,26)},plan:{phases:[]},progress:{stage:'completed',phases:[]}},{slug:'payment-retry',goal:'Retry failed payments.',active:false,created_ms:${Date.UTC(2026,10,25)},plan:{phases:[]},progress:{stage:'completed',phases:[]}},{slug:'draft-goal',goal:'Not planned yet.',active:false,created_ms:${Date.UTC(2026,10,25)},plan:{phases:[]},progress:{stage:'no_plan',phases:[]}}];SIM.reply.goal_usage=p=>({slug:p.slug,goal:'Rotate refresh tokens.',tasks:[{phase:null,id:'task-1',title:'Rotate tokens',agent:'claude',input:182340,output:12480},{phase:null,id:'task-2',title:'Reuse detection tests',agent:'codex',input:96210,output:8905},{phase:null,id:'task-3',title:'Security notes',agent:'gemini',input:null,output:null}]});`;
(async()=>{try{for(const [theme,lang] of [['light','ko'],['dark','en']]){const b=await launch(chrome,{width:1280,height:900});try{
 const url=pathToFileURL(path.join(dir,'app.html')).href;await b.goto(url);await b.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(preset)})`);await b.goto(url);await wait(1500);
 await b.eval(`document.documentElement.dataset.theme='${theme}';AC_I18N.set('${lang}');document.querySelectorAll('dialog[open]').forEach(d=>d.close());document.getElementById('start-goal-list-open').click()`);await wait(900);
 const tag=theme+'/'+lang;
 const row=await b.eval(`(()=>{const rows=[...document.querySelectorAll('.goal-list-row')],run=rows.find(r=>r.dataset.slug==='token-rotation'),draft=rows.find(r=>r.dataset.slug==='draft-goal');const t=run.querySelector('.goal-tokens'),trash=run.querySelector('.goal-trash');return {label:t&&t.textContent.trim(),svg:!!t?.querySelector('svg'),name:t?.getAttribute('aria-label'),next:t?.nextElementSibling?.className,trashParent:trash.parentElement.className,trashPrev:trash.previousElementSibling?.className,draft:!!draft.querySelector('.goal-tokens'),result:run.querySelector('.goal-result')?.dataset.actionIcon,state:!!run.querySelector('.goal-row-side>.goal-row-state .goal-stage')};})()`);
 const word=lang==='ko'?'토큰':'Tokens';
 if(row.label!==word||!row.svg||!row.name?.includes('token-rotation')||row.next!=='goal-folder')fail(tag+' Tokens button is icon + label before the folder: '+JSON.stringify(row));
 if(row.trashParent!=='goal-row-tools'||row.trashPrev!=='goal-row-actions')fail(tag+' delete is set apart after the tools: '+JSON.stringify(row));
 if(row.draft)fail(tag+' a Goal without a run has no Tokens button');
 if(row.result!=='review'||!row.state)fail(tag+' state and the labelled result action sit in the right column: '+JSON.stringify(row));
 // GitHub #1214: Result and Select share one row at the Tokens size above the unchanged tools row; Select is short and has an icon.
 const one=await b.eval(`(()=>{const box=e=>e&&e.getBoundingClientRect(),run=document.querySelector('.goal-list-row[data-slug="token-rotation"]'),draft=document.querySelector('.goal-list-row[data-slug="draft-goal"]');const r=run.querySelector('.goal-result'),t=run.querySelector('.goal-tokens'),s=run.parentElement.querySelector('.goal-select'),pay=s.closest('.goal-list-row');return {rp:r.parentElement.className,sp:s?.parentElement.className,rh:box(r).height,th:box(t).height,sh:box(s)?.height,st:Math.abs(box(s).top-box(pay.querySelector('.goal-result')).top),below:box(pay.querySelector('.goal-tokens')).top>=box(s).bottom,rowBelow:box(t).top>=box(r).bottom,rf:getComputedStyle(r).fontSize,tf:getComputedStyle(t).fontSize,label:s?.textContent.trim(),icon:s?.dataset.actionIcon};})()`);
 if(one.rp!=='goal-row-main-actions'||one.sp!=='goal-row-main-actions'||one.st>1||!one.below||!one.rowBelow)fail(tag+' Result and Select share one row above the tools: '+JSON.stringify(one));
 if(Math.abs(one.rh-one.th)>0.5||Math.abs(one.sh-one.th)>0.5||one.rf!==one.tf)fail(tag+' Result and Select match the Tokens button size: '+JSON.stringify(one));
 if(one.label!==(lang==='ko'?'선택':'Select')||one.icon!=='next')fail(tag+' Select is short with an icon: '+JSON.stringify(one));
 await b.eval(`document.querySelector('.goal-list-row[data-slug="token-rotation"] .goal-tokens').click()`);await wait(500);
 const d=await b.eval(`(()=>{const dl=document.getElementById('start-token-usage'),cells=id=>[...document.querySelectorAll('#'+id+' tr')].map(tr=>[...tr.children].map(c=>c.textContent));const num=document.querySelector('#start-token-usage-tasks td.tn');return {open:dl.open,total:document.getElementById('start-token-usage-total').textContent,agents:cells('start-token-usage-agents'),tasks:cells('start-token-usage-tasks'),note:document.getElementById('start-token-usage-note').textContent,align:num&&getComputedStyle(num).textAlign,goal:document.getElementById('start-token-usage-goal').textContent,fits:dl.scrollWidth<=dl.clientWidth+1};})()`);
 const total=(278550+21385).toLocaleString(lang);
 if(!d.open||!d.total.includes(total))fail(tag+' dialog totals: '+JSON.stringify(d));
 if(d.agents.length!==4||d.tasks.length!==4)fail(tag+' 3 agents and 3 tasks plus headers: '+JSON.stringify(d));
 if(!['right','end'].includes(d.align))fail(tag+' numbers are right aligned: '+d.align);
 if(!d.tasks[3][2].includes(lang==='ko'?'보고되지 않음':'Not reported')||!d.note.includes('3')||!d.goal.includes('Rotate refresh tokens.')||!d.fits)fail(tag+' unreported task, note, Goal: '+JSON.stringify(d));
 console.log('goal token usage',tag,'ok');
}finally{await b.close();}}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
