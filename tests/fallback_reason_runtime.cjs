const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

const rows = [
  {from:'claude', to:'codex', trigger:'quota_fallback', restriction:{
    reason:'room.account_quota_exhausted', source:'structured_reset', available_at:1893513600}},
  {from:'codex', to:'claude', trigger:'handoff', handoff_summary:'Safe <checkpoint> reached'},
  {from:'claude', to:'codex', trigger:'quota_fallback', restriction:{
    source:'unreachable', reason:'ECONNREFUSED (private endpoint details)', available_at:1893513600}},
  null
].map((transfer,index)=>({seq:index+1, kind:'handoff', judgment:'reassigned',
  task:'task-1', detail:'old → path', transfer}));

(async()=>{
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-fallback-reasons-'));
  let browser;
  try {
    const app=path.join(dir,'app.html');
    execFileSync(process.execPath,['tests/ui_sim/build.cjs',process.cwd(),app]);
    browser=await launch(findChrome(),{width:840,height:900});
    for(const language of ['en','ko']) {
      await browser.goto(pathToFileURL(app).href);
      const result=await browser.eval(`(async()=>{
        const q=id=>document.getElementById(id);
        const until=async f=>{
          for(let i=0;i<160;i++){if(f())return;await wait(30);}
          throw Error('Activity did not settle');
        };
        await until(()=>q('start-name').value==='sim');
        AC_I18N.set('${language}');
        SIM.home.run_available=true;
        SIM.home.run_state='running';
        SIM.reply.task=p=>({task:SIM.room.report.tasks[p.index],events:[],decisions:[],
          coordinator_decisions:${JSON.stringify(rows)},step_lessons:[],stdout:'',stderr:''});
        document.dispatchEvent(new Event('visibilitychange'));
        await until(()=>!q('start-tab-tasks').disabled);
        q('start-tab-tasks').click();
        await until(()=>q('activity').textContent.includes('old → path'));
        return {lines:[...q('activity').querySelectorAll('.event-body')].map(n=>n.textContent),
          inert:!q('activity').querySelector('checkpoint')};
      })()`);
      const [quota,handoff,unreachable,legacy]=result.lines.filter(line=>/Claude Code → Codex|Codex → Claude Code|old → path/.test(line));
      assert.match(quota, language==='en'
        ? /Claude Code → Codex: Account usage limit reached.*resets/
        : /Claude Code → Codex: 계정 사용 한도.*초기화/);
      assert.match(handoff, language==='en'
        ? /Codex → Claude Code: handed off by the agent.*Safe <checkpoint> reached/
        : /Codex → Claude Code: 에이전트가 작업을 인계.*Safe <checkpoint> reached/);
      assert.match(unreachable, language==='en'
        ? /Claude Code → Codex: provider endpoint unreachable/
        : /Claude Code → Codex: 제공자 엔드포인트 연결 실패/);
      assert.ok(!unreachable.includes('private endpoint details'));
      assert.ok(legacy.includes('old → path'));
      assert.ok(result.inert);
      console.log(language,'quota fallback, completed handoff and legacy Activity passed');
    }
  } finally {
    if(browser)await browser.close();
    fs.rmSync(dir,{recursive:true,force:true});
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
