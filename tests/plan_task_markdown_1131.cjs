// GitHub #1131: a Phase task prompt with a Markdown list renders as normal Markdown; its <li> are not task rows.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('plan task markdown skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-plan-md-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms)),fail=m=>{throw Error(m);};
const prompt='Write the spec.\\n\\n- first point\\n- second point\\n- third point';
const preset=`SIM.home.proposal=SIM.proposal('ready');SIM.reply.render_markdown=p=>({html:p.texts.map(t=>t.includes('- first')?'<p>Write the spec.</p><ul><li>first point</li><li>second point</li><li>third point</li></ul>':'<p>'+t+'</p>')});SIM.home.slugs=[{slug:'g',goal:'g',active:true,plan:{phases:[
 {id:'p1',brief:'Tasks:\\n- a1',specs:[{id:'a1',agent:'claude',prompt:'${prompt}',paths:['docs/spec.md'],depends_on:[],test_command:['true']}]},
 {id:'p2',brief:'Tasks:\\n- b1',specs:[{id:'b1',agent:'claude',prompt:'Build it',paths:['src/x'],depends_on:[],test_command:['true']}]}]},
 progress:{stage:'verification',current_phase:'p2',phases:[{id:'p1',name:'Spec',stage:'completed',task:['a1'],completed:['a1'],verification:['a1']},{id:'p2',name:'Build',stage:'plan',task:['b1'],completed:[],verification:[]}]}}];SIM.home.proposal.slug='g';SIM.home.proposal.slug_phase='p2';`;
(async()=>{try{for(const [width,theme] of [[1280,'light'],[840,'dark']]){const b=await launch(chrome,{width,height:900});try{
 const url=pathToFileURL(path.join(dir,'app.html')).href;await b.goto(url);await b.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(preset)})`);await b.goto(url);await wait(1500);
 await b.eval(`document.documentElement.dataset.theme='${theme}';document.getElementById('start-tab-review').click()`);await wait(600);
 await b.eval("document.querySelectorAll('#rail-outline-body .phase-tree summary')[0].click()");await wait(500);
 await b.eval("document.querySelector('#start-plan-phases .plan-phase-tasks>li').click()");
 let r;for(let i=0;i<60;i++){await wait(100);r=await b.eval(`(()=>{const p=document.querySelector('#start-plan-phases .plan-phase-tasks>li .task-prompt');if(!p||!('rendered' in p.dataset))return null;const inner=[...p.querySelectorAll('li')];const cs=inner.map(li=>getComputedStyle(li));return {inner:inner.length,display:cs.map(c=>c.display),border:cs.map(c=>c.borderTopWidth),before:inner.map(li=>getComputedStyle(li,'::before').content),ws:getComputedStyle(p).whiteSpace,rows:document.querySelectorAll('#start-plan-phases .plan-phase-tasks>li').length,rowDisplay:getComputedStyle(document.querySelector('#start-plan-phases .plan-phase-tasks>li')).display,rowBefore:getComputedStyle(document.querySelector('#start-plan-phases .plan-phase-tasks>li'),'::before').content};})()`);if(r)break;}
 const tag=width+'/'+theme;if(!r)fail(tag+' the task prompt never rendered as Markdown');
 if(r.inner!==3)fail(tag+' three rendered list items: '+JSON.stringify(r));
 if(r.display.some(d=>d!=='list-item')||r.border.some(w=>w!=='0px')||r.before.some(c=>c!=='none'))fail(tag+' prompt list items must not take the task-row grid, border or counter: '+JSON.stringify(r));
 if(r.ws!=='normal')fail(tag+' a rendered prompt uses normal white space: '+r.ws);
 if(r.rows!==1||r.rowDisplay!=='grid'||r.rowBefore==='none')fail(tag+' the task row itself keeps its grid and counter: '+JSON.stringify(r));
 console.log('plan task markdown',tag,'ok');
}finally{await b.close();}}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
