const assert = require('node:assert/strict');
const fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome,launch} = require('./design_parity/cdp.cjs');

const preset = `
SIM.home.run_available=true; SIM.home.run_state='completed';
SIM.home.proposal={...SIM.proposal('ready'),slug:'g',slug_phase:'p2'};
const phases=['p1','p2'].map(id=>({id,name:id,stage:id==='p1'?'completed':'task',task:[],verification:[],completed:[]}));
SIM.home.slugs=[{slug:'g',active:true,goal:SIM.plan.goal,plan:{phases},progress:{stage:'phase',current_phase:'p2',phases}}];
SIM.room.phase={slug:'g',phase:'p2',current_phase:'p2',phases};
SIM.reply.evidence=()=>({report:SIM.room.report,diff:'',test_output:[]});
`;

(async()=>{
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-last-phase-'));
  let browser;
  try {
    const app=path.join(dir,'app.html'), url=pathToFileURL(app).href;
    execFileSync(process.execPath,['tests/ui_sim/build.cjs',process.cwd(),app]);
    browser=await launch(findChrome(),{width:1280,height:900});
    for(const mode of ['exit-final','confirm-final','exit-intermediate']){
      await browser.goto(url);
      await browser.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(preset)})`);
      await browser.goto(url);
      const result=await browser.eval(`(async()=>{
        const q=id=>document.getElementById(id);
        const until=async(f,label)=>{
          for(let i=0;i<150;i++){if(f())return;await new Promise(r=>setTimeout(r,40));}
          throw Error(label);
        };
        await until(()=>q('start-tab-review').getAttribute('aria-selected')==='true','Plan selected');
        q('start-tab-tasks').click();
        await until(()=>!q('run-screen').hidden&&!!document.querySelector('#activity .event'),'Room opened');
        const progress=SIM.home.slugs[0].progress;
        if('${mode}'!=='exit-intermediate'){
          progress.phases[1].stage='completed';
          progress.stage='completed';
          progress.current_phase=null;
          SIM.room.phase.current_phase=null;
        }
        if('${mode}'==='confirm-final'){
          SIM.room.report.state='completed';
          document.dispatchEvent(new Event('visibilitychange'));
          await until(()=>q('result-dialog').open,'Final result displayed');
          q('result-close').click();
          await until(()=>q('start-goals').open,'Goal list displayed');
        }else{
          q('startup-home').click();
          await until(()=>q('run-screen').hidden,'Returned from Room');
        }
        await new Promise(r=>setTimeout(r,180));
        return {workspace:!q('start-panel-workspace').hidden,plan:!q('start-panel-review').hidden,
          goals:q('start-goals').open,home:q('run-screen').hidden,next:SIM.log.some(x=>x.kind==='next_phase')};
      })()`);
      const final=mode!=='exit-intermediate';
      assert.deepEqual(result,{workspace:final,plan:!final,goals:mode==='confirm-final',home:true,next:false},mode);
      console.log(mode,'passed');
    }
  } finally {
    if(browser)await browser.close();
    fs.rmSync(dir,{recursive:true,force:true});
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
