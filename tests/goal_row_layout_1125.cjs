// GitHub #1125: a Goal row header shows slug and date left, the status tag and Expand/Collapse right on one line;
// a slug too long for that line wraps in its own column: slug | tag on the first line, date | toggle on the second.
// GitHub #1126: the running Phase is tagged "In progress", not "Next".
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('goal row layout skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-goal-row-layout-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms)),fail=m=>{throw Error(m);};
const now=Date.UTC(2026,10,30,3);
const phase=(id,stage,task)=>({id,name:'Phase '+id,stage,task:Array(task).fill(1),verification:[],completed:stage==='completed'?[1]:[]});
const preset=`SIM.home.slugs=[{slug:'health-endpoint',goal:'Add a readiness endpoint.\\nWith tests.\\nAnd docs.',active:true,created_ms:${now},plan:{phases:[]},progress:{stage:'phase',current_phase:'02',phases:${JSON.stringify([phase('01','completed',0),phase('02','task',2),phase('03','pending',0)])}}},{slug:'refactor-the-entire-authentication-and-session-token-rotation-pipeline-across-every-service',goal:'Refactor auth.\\nSecond line.\\nThird line.',active:false,created_ms:${now-86400000},plan:{phases:[]},progress:{stage:'completed',phases:[]}}];`;
const probe=`(()=>{const box=e=>{const b=e.getBoundingClientRect();return {l:b.left,r:b.right,t:b.top,b:b.bottom};};return [...document.querySelectorAll('.goal-row-head')].map(h=>{const head=box(h),slug=box(h.querySelector('strong')),date=box(h.querySelector('.goal-created')),tag=box(h.querySelector('.goal-stage')),tog=box(h.querySelector('.goal-row-toggle'));const acts=box(h.closest('.goal-list-row').querySelector('.goal-row-actions'));return {one:h.classList.contains('one-line'),head,slug,date,tag,tog,acts,over:h.scrollWidth>h.clientWidth+1};});})()`;
(async()=>{try{for(const [width,theme,lang] of [[1280,'light','en'],[840,'dark','ko'],[1280,'dark','ko'],[840,'light','en']]){const b=await launch(chrome,{width,height:900});try{
 const url=pathToFileURL(path.join(dir,'app.html')).href;await b.goto(url);await b.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(preset)})`);await b.goto(url);await wait(1500);
 await b.eval(`document.documentElement.dataset.theme='${theme}';AC_I18N.set('${lang}');document.querySelectorAll('dialog[open]').forEach(d=>d.close());document.getElementById('start-goal-list-open').click()`);await wait(900);
 const [short,long]=await b.eval(probe);const tag=`${width}/${theme}/${lang}`;
 const row=(a,c)=>Math.abs((a.t+a.b)/2-(c.t+c.b)/2)<6;
 if(!short.one||!row(short.slug,short.date)||!row(short.slug,short.tag)||!row(short.slug,short.tog))fail(tag+' short slug must be one line: '+JSON.stringify(short));
 if(!(short.slug.r<=short.date.l&&short.date.r<short.tag.l&&short.tag.r<=short.tog.l))fail(tag+' order slug, date … tag, toggle: '+JSON.stringify(short));
 if(Math.abs(short.tog.r-short.head.r)>2)fail(tag+' toggle is right aligned: '+JSON.stringify(short));
 if(long.one)fail(tag+' long slug must use two lines');
 if(Math.abs(long.slug.l-long.head.l)>2||Math.abs(long.date.l-long.head.l)>2)fail(tag+' slug and date are left aligned: '+JSON.stringify(long));
 if(Math.abs(long.tag.r-long.head.r)>2||Math.abs(long.tog.r-long.head.r)>2)fail(tag+' tag and toggle are right aligned: '+JSON.stringify(long));
 if(!(long.tag.t<long.date.t&&long.date.t>=long.slug.t&&long.tog.t>long.tag.t&&row(long.date,long.tog)))fail(tag+' first line slug|tag, second line date|toggle: '+JSON.stringify(long));
 if(long.slug.r>long.tag.l)fail(tag+' slug wraps in its own column: '+JSON.stringify(long));
 for(const r of [short,long])if(Math.abs(r.tog.r-r.acts.r)>2||!r.one&&Math.abs(r.tag.r-r.acts.r)>2)fail(tag+' tag and toggle align with the right edge of the row buttons: '+JSON.stringify(r));
 if(short.over||long.over)fail(tag+' header overflows');
 const tags=await b.eval("[...document.querySelectorAll('.phase-tag')].map(t=>t.textContent)");
 const expect=lang==='ko'?['완료','진행 중','예정']:[ 'Completed','In progress','Planned'];
 if(JSON.stringify(tags.map(t=>t.trim()))!==JSON.stringify(expect))fail(tag+' #1126 Phase tags: '+JSON.stringify(tags));
 console.log('goal row layout',tag,'ok');
}finally{await b.close();}}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
