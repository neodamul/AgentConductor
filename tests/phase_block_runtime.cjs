// #1203: the Plan and Room both identify retained job blockers and allow explicit cleanup.
const assert = require('node:assert/strict');
const fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-phase-block-'));
  let browser;
  try {
    const app = path.join(dir, 'app.html');
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), app]);
    browser = await launch(findChrome(), {width: 960, height: 780});
    await browser.goto(pathToFileURL(app).href);
    const cleaned = await browser.eval(`(async () => {
      const q = id => document.getElementById(id);
      const until = async (check, label) => {
        for(let i=0;i<180;i++){if(check())return;await wait(30);}
        throw Error(label);
      };
      const block = job => ({blocked:'Advance blocked: '+job,retained_jobs:[{job,digest:'reviewed'}]});
      const cleaned = [];
      SIM.reply.discard_update_job = ({job,digest}) => {
        if(digest!=='reviewed')throw Error('wrong record');
        cleaned.push(job);
        SIM.home.phase_block=null;SIM.room.phase_block=null;
        return {};
      };
      const discard = async (id, job) => {
        const panel=q(id);
        await until(()=>!panel.hidden&&panel.getClientRects().length&&panel.textContent.includes(job),'visible '+id);
        const button=panel.querySelector('button');
        const count=cleaned.length;
        button.click();
        if(cleaned.length!==count||!button.textContent.includes(acMessage('startup.update_confirm_discard_job')))throw Error('confirmation');
        button.click();
        await until(()=>panel.hidden,'cleared '+id);
      };
      SIM.home.proposal=SIM.proposal('ready');
      SIM.home.phase_block=block('coordinator-ui-plan');
      document.dispatchEvent(new Event('visibilitychange'));
      await until(()=>!q('start-tab-review').disabled,'Plan enabled');
      q('start-tab-review').click();
      await discard('start-phase-block','coordinator-ui-plan');
      SIM.home.run_available=true;SIM.home.run_state='running';
      SIM.room.phase_block=block('coordinator-ui-room');
      document.dispatchEvent(new Event('visibilitychange'));
      await until(()=>!q('start-tab-tasks').disabled,'Tasks enabled');
      q('start-tab-tasks').click();
      await discard('phase-block','coordinator-ui-room');
      return cleaned;
    })()`);
    assert.deepEqual(cleaned,['coordinator-ui-plan','coordinator-ui-room']);
    console.log('Phase blocker names and confirmed cleanup passed in Plan and Room');
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir,{recursive:true,force:true});
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
