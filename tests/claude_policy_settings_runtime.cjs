const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-claude-policy-'));
  let browser;
  try {
    const app = path.join(dir, 'app.html');
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), app]);
    browser = await launch(findChrome(), {width:840,height:900});
    await browser.goto(pathToFileURL(app).href);
    const preset=`      const claude=SIM.home.config.profiles[0];
const pinned=['-p','--output-format','stream-json','--verbose'];
claude.permission_mode='full_access';
claude.args=[...pinned,'--permission-mode','bypassPermissions'];
SIM.home.templates=[{...claude,permission_mode:'native_callback',args:pinned}];
`;
    await browser.eval("sessionStorage.setItem('SIM_PRESET'," + JSON.stringify(preset) + ")");
    await browser.goto(pathToFileURL(app).href);
    const result = await browser.eval(`(async()=>{
      const q=id=>document.getElementById(id);
      const until=async f=>{
        for(let i=0;i<180;i++){if(f())return;await wait(30);}
        throw Error('Claude policy controls did not settle');
      };
      await until(()=>q('start-name').value==='sim');
      q('start-add').click();
      q('start-provider').value='claude';
      q('start-provider').dispatchEvent(new Event('change'));
      const newChecked=q('start-claude-callback').checked;
      const newArgs=JSON.parse(q('start-args').value);
      q('start-agent-dialog').close();

      SIM.home.run_available=true;
      SIM.home.run_state='blocked';
      SIM.room.report.state='blocked';
      SIM.room.report.plan.tasks[0].agent='claude';
      SIM.room.report.tasks[0].status='permission_denied';
      SIM.room.report.tasks[0].error='Claude permission policy: agent claude: requested full_access, effective mode=default';
      document.dispatchEvent(new Event('visibilitychange'));
      await until(()=>!q('start-tab-tasks').disabled);
      q('start-tab-tasks').click();
      await until(()=>document.body.classList.contains('on-run'));
      const taskChoice=()=>document.querySelector('#sessions .session:not(.final-step) .session-choice');
      await until(taskChoice);
      taskChoice().click();
      await until(()=>!q('denied-footer').hidden&&!q('denied-edit-agent').hidden);
      q('denied-edit-agent').click();
      await until(()=>q('start-agent-dialog').open&&q('start-agent-id').value==='claude');
      return {newChecked,newArgs,savedChecked:q('start-claude-callback').checked,
        savedArgs:JSON.parse(q('start-args').value),returnedHome:!document.body.classList.contains('on-run')};
    })()`);
    assert.equal(result.newChecked, true);
    assert.deepEqual(result.newArgs, ['-p','--output-format','stream-json','--verbose']);
    assert.equal(result.savedChecked, false);
    assert.equal(result.savedArgs.at(-1), 'bypassPermissions');
    assert.equal(result.returnedHome, true);
    console.log('Claude callback preset and policy-denial agent editor passed');
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, {recursive:true,force:true});
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
