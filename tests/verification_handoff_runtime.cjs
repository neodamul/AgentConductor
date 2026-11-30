const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async()=>{
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-verify-handoff-'));
  const app=path.join(dir,'app.html');
  try {
    execFileSync(process.execPath,['tests/ui_sim/build.cjs',process.cwd(),app]);
    for(const width of [840,1280]){
      const browser=await launch(findChrome(),{width,height:900});
      try {
        for(const [language,theme] of [['en','light'],['ko','dark']]){
          await browser.goto(pathToFileURL(app).href);
          const results=await browser.eval(`(async()=>{
            const q=id=>document.getElementById(id);
            const until=async (f,label)=>{
              for(let i=0;i<200;i++){if(f())return;await wait(40);}
              throw Error(label);
            };
            await until(()=>q('start-name').value==='sim','Workspace');
            document.documentElement.dataset.theme='${theme}';
            AC_I18N.set('${language}');
            SIM.home.language='${language}';
            SIM.home.run_available=true;
            SIM.home.run_state='running';
            SIM.room.verification={stage:'test',started_ms:Date.now()-42000};
            const report=SIM.room.report;
            const test={task:'task-1',passed:true,exit_code:0,output:''};
            SIM.reply.evidence=()=>({report,revision:'x1',test_output:[],diff:'',truncated:false});
            report.tasks.forEach(t=>t.status='completed');
            report.tests=[test];
            document.dispatchEvent(new Event('visibilitychange'));
            await until(()=>!q('start-tab-tasks').disabled,'Task tab');
            q('start-tab-tasks').click();
            await until(()=>!q('phase-handoff').hidden&&q('phase-handoff').dataset.state==='running','Verify banner');
            const snap=()=>({title:q('phase-handoff-title').textContent,action:q('phase-handoff-action').hidden?'':q('phase-handoff-action').textContent,
              fit:q('phase-handoff').scrollWidth<=q('phase-handoff').clientWidth+1,verify:q('start-tab-verify').getAttribute('aria-selected')});
            const running={...snap(),composerHidden:getComputedStyle(document.querySelector('#run-screen .composer')).display==='none'};
            report.state='failed';test.passed=false;test.exit_code=1;
            document.dispatchEvent(new Event('visibilitychange'));
            await until(()=>q('phase-handoff').dataset.state==='failed','Failure banner');
            const failed=snap();
            report.state='waiting_availability';report.tasks[0].status='waiting_availability';
            document.dispatchEvent(new Event('visibilitychange'));
            await until(()=>q('phase-handoff').dataset.state==='quota','Availability banner');
            const quota=snap();
            report.state='waiting_approval';report.tasks[0].status='completed';test.passed=true;test.exit_code=0;report.candidate={commit:'verified'};
            document.dispatchEvent(new Event('visibilitychange'));
            await until(()=>q('phase-handoff').dataset.state==='review','Review banner');
            const review=snap();
            const before=SIM.log.filter(e=>e.kind==='evidence').length;
            q('phase-handoff-action').click();
            await until(()=>SIM.log.filter(e=>e.kind==='evidence').length>before,'Review action');
            return {running,failed,quota,review};
          })()`);
          const {running,failed,quota,review}=results;
          assert.match(running.title,language==='en'?/integration tests.*(?:4[2-9]|5[0-9])s/:/통합 테스트.*(?:4[2-9]|5[0-9])s/);
          assert.equal(running.action,'');
          assert.equal(running.verify,'true');
          assert.equal(running.composerHidden,true);
          assert.match(failed.title,language==='en'?/verification failed/:/통합 검증 실패/);
          assert.match(failed.action,language==='en'?/Review failed/:/실패 검사 검토/);
          assert.match(quota.action,language==='en'?/Open availability/:/사용 가능 상태 열기/);
          assert.match(review.action,language==='en'?/Open Review and merge/:/검토 및 병합 열기/);
          assert.ok(Object.values(results).every(x=>x.fit));
          console.log(language,theme,width,'verification handoff passed');
        }
      } finally {
        await browser.close();
      }
    }
  } finally {
    fs.rmSync(dir,{recursive:true,force:true});
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
