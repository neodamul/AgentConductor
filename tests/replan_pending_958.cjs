// #958: a new re-plan never presents the previous Phase as its pending plan.
const fs=require('fs'),os=require('os'),path=require('path'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');
(async()=>{const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-replan-958-'));let b;
try{const file=path.join(dir,'app.html');execFileSync(process.execPath,['tests/ui_sim/build.cjs',process.cwd(),file]);b=await launch(findChrome(),{width:1280,height:960});
const setup=`SIM.home.proposal=SIM.proposal('ready');SIM.home.proposal.slug='g';SIM.home.proposal.slug_phase='p2';SIM.home.proposal.replan={unchanged:false,completed_phases:[{phase:'p1'}],changes:[]};SIM.home.slugs=[{slug:'g',active:true,goal:SIM.home.config.goal,plan:{phases:[]},progress:{current_phase:'p2',phases:[1,2,3].map(n=>({id:'p'+n,name:'Phase '+n,stage:n===1?'completed':'task',task:[],completed:[],verification:[]}))}}];`;
for(const width of [840,1280])for(const theme of ['light','dark']){
 await b.viewport(width,960);await b.goto(pathToFileURL(file).href);await b.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(setup)})`);await b.goto(pathToFileURL(file).href);
 await b.eval(`(async()=>{while(!document.querySelector('#start-tasks .startup-task'))await new Promise(r=>setTimeout(r,30));document.getElementById('start-tab-review').click();document.documentElement.dataset.theme='${theme}';SIM.ready=structuredClone(SIM.home.proposal);SIM.home.proposal={...SIM.home.proposal,phase:'planning',slug_phase:'p3',directory:'next-phase',digest:null,plan:null,replan:null};SIM.home.slugs[0].progress.current_phase='p3';SIM.home.slugs[0].progress.phases[1].stage='completed';SIM.home.job={id:'replan-three',kind:'plan',state:'running',started_ms:Date.now()};})()`);
 await b.eval(`(async()=>{const end=Date.now()+6500;while(document.getElementById('start-plan-progress').getAttribute('aria-busy')!=='true'){if(Date.now()>end)throw Error('No running progress');await new Promise(r=>setTimeout(r,30));}const panel=document.getElementById('start-panel-review'),head=panel.querySelector('.step-title').textContent;if(!head.includes('Phase 2')||!head.includes('Phase 3')||!head.includes('중'))throw Error('Stale heading: '+head);
 const rect=id=>document.getElementById(id).getBoundingClientRect();
 const title=panel.querySelector('.step-title').getBoundingClientRect();
 const intro=rect('start-plan-note'),progress=rect('start-plan-progress');
 const gaps=[rect('start-step-tabs').top-rect('start-goal-info').bottom,
   title.top-rect('start-plan-eyebrow').bottom,intro.top-title.bottom,progress.top-intro.bottom];
 const limits=[6,6,6,12];
 if(gaps.some((gap,i)=>gap<0||gap>limits[i])||!document.getElementById('start-plan-note').textContent.trim()
   ||!document.getElementById('start-plan-progress').textContent.trim()||!progress.height)
   throw Error('Pending replan spacing: '+gaps.join(', '));
 if([...panel.querySelectorAll('.startup-task,.plan-phase,.plan-summary')].some(n=>n.getBoundingClientRect().height))throw Error('Previous Phase content visible');for(const id of ['start-run','start-regenerate','start-edit'])if(!document.getElementById(id).disabled)throw Error('Pending action enabled: '+id);SIM.home.job.state='completed';SIM.home.proposal={...SIM.ready,slug_phase:'p3',replan:{unchanged:false,completed_phases:[{phase:'p1'},{phase:'p2'}],changes:[]}};})()`);
 await b.eval(`(async()=>{const end=Date.now()+6500;while(document.getElementById('start-run').disabled){if(Date.now()>end)throw Error('Ready plan did not recover');await new Promise(r=>setTimeout(r,30));}const panel=document.getElementById('start-panel-review');if(panel.classList.contains('plan-pending')||!panel.querySelector('.startup-task')?.getBoundingClientRect().height||!panel.querySelector('.step-title').textContent.includes('Phase 3'))throw Error('Ready Phase 3 not visible');})()`);
 console.log(theme,width,'Phase 2 ready → Phase 3 pending → ready');
}
}finally{if(b)await b.close();fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
