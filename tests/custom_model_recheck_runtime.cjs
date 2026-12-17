const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

const scenario = String.raw`
const profile = {id:'local', parser:'custom', executable:'/fixture/local', args:['{model}'],
  max_sessions:3, model_probe_timeout_seconds:170};
const good = {verified:true, executable:profile.executable, checked_at:100};
profile.catalog={models:['keep','reject'],source:'fixture',origin:'manual',queried_at:1,
  cli_version:'fixture',checks:{keep:good,reject:good}};
SIM.home.config.profiles.push(profile);
SIM.reply.catalog=p=>{
  profile.model_probe_timeout_seconds=p.probe_timeout_seconds;
  return {saved:true};
};
SIM.reply.discover=()=>{
  SIM.home.metadata_job={state:'running',kind:'catalog:local'};
  return {started:true};
};
window.failModel=()=>{
  profile.catalog.checks={keep:{...good,checked_at:200},
    reject:{...good,checked_at:200,verified:false,reason:'fixture model rejected'}};
  SIM.home.metadata_job={state:'completed',kind:'catalog:local'};
};
`;

(async()=>{
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-model-recheck-'));
  try {
    const app=path.join(dir,'app.html'), url=pathToFileURL(app).href;
    execFileSync(process.execPath,['tests/ui_sim/build.cjs',process.cwd(),app]);
    const browser=await launch(findChrome(),{width:840,height:900});
    try {
      await browser.goto(url);
      await browser.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(scenario)})`);
      await browser.goto(url);
      const result=await browser.eval(`(async()=>{
        const q=id=>document.getElementById('start-'+id);
        const until=async(condition,label)=>{
          for(let i=0;i<200;i++){if(condition())return;await wait(25);}
          throw Error(label);
        };
        const open=()=>Array.from(document.querySelectorAll('.profile-tools button'))
          .find(b=>b.getAttribute('aria-label')===acMessage('startup.models')+' local');
        await until(()=>Array.from(document.querySelectorAll('.profile-tools button'))
          .some(b=>b.getAttribute('aria-label')===acMessage('startup.models')+' local'),'local Models button');
        open().click();
        await until(()=>q('catalog-dialog').open,'Models dialog');
        const row=()=>q('catalog-checks').lastElementChild;
        const initialTime=row().title, initialTimeout=q('catalog-probe-timeout').value;
        await wait(100);
        const auto=SIM.log.filter(r=>r.kind==='discover'&&r.p.agent==='local').length;
        q('catalog-probe-timeout').value='120';
        q('catalog-verify').click();
        await until(()=>SIM.home.metadata_job?.state==='running'&&q('catalog-verify').disabled,'verify dispatched');
        failModel();
        document.dispatchEvent(new Event('visibilitychange'));
        await until(()=>row().classList.contains('failed')&&!q('catalog-verify').disabled,'failed model repainted');
        const calls=SIM.log.filter(r=>r.p.agent==='local'&&['catalog','discover'].includes(r.kind)).map(r=>r.p);
        return {auto,initialTimeout,timeChanged:row().title!==initialTime,reason:row().textContent,
          picker:acPickerModels(SIM.home.config.profiles.find(p=>p.id==='local')),calls};
      })()`);
      assert.equal(result.auto,0);
      assert.equal(result.initialTimeout,'170');
      assert.equal(result.calls.length,2);
      assert.equal(result.calls[0].probe_timeout_seconds,120);
      assert.equal(result.calls[1].recheck,true);
      assert.ok(result.timeChanged);
      assert.match(result.reason,/fixture model rejected/);
      assert.deepEqual(result.picker,['keep']);
    } finally { await browser.close(); }
  } finally { fs.rmSync(dir,{recursive:true,force:true}); }
  console.log('Manual verification and model picker passed');
})().catch(error=>{console.error(error);process.exitCode=1;});
