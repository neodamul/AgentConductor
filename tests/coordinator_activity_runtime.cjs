const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');
const fixture = require('./coordinator_activity_fixture.cjs');

(async()=>{
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-coordinator-activity-'));
  try {
    const app=path.join(dir,'app.html');
    execFileSync(process.execPath,['tests/ui_sim/build.cjs',process.cwd(),app]);
    for(const width of [840,1280]){
      const browser=await launch(findChrome(),{width,height:900});
      try {
        for(const language of ['en','ko']){
          await browser.goto(pathToFileURL(app).href);
          await browser.eval(`localStorage.removeItem('ac.activity.fold:/tmp/sim/fixture-goal');sessionStorage.setItem('SIM_PRESET',${JSON.stringify(fixture)})`);
          await browser.goto(pathToFileURL(app).href);
          const result=await browser.eval(`(async()=>{
            const q=id=>document.getElementById(id), find=s=>document.querySelector(s);
            const until=async(f,label)=>{for(let i=0;i<125;i++){if(f())return;await new Promise(r=>setTimeout(r,40));}throw Error(label);};
            await until(()=>!q('start-tab-tasks').disabled,'Tasks available');
            AC_I18N.set('${language}');
            q('start-tab-tasks').click();
            q('sessions').querySelector('button').click();
            await until(()=>q('activity-report')&&!q('activity-report').hidden,'Pinned report');
            const report=q('activity-report'), timeline=q('activity'), toggle=q('activity-report-toggle');
            const failedReportCurrent=report.classList.contains('is-error');
            const above=!timeline.contains(report)&&report.getBoundingClientRect().bottom<=timeline.getBoundingClientRect().top;
            const firstClock=find('#activity .event time');
            const judgment=find('#activity .activity-judgment');
            const newLabel=q('activity-report-new').textContent;
            const badgeNew=!q('activity-report-new').hidden;
            await until(()=>report.querySelector('#activity-report-body strong')&&report.querySelector('ul li'),'Report Markdown');
            const markdown=true;
            q('activity-history-toggle').click();
            const history=q('activity-report-history').querySelector('time')?.title.length>0;
            await until(()=>q('activity-report-new').hidden,'Report acknowledged when visible');
            const y=report.getBoundingClientRect().top;
            timeline.scrollTop=0;
            activityFixture.entries.push({seq:21,at:Date.now(),kind:'progress',payload:{type:'text',part:{text:'Fresh output'}}});
            document.dispatchEvent(new Event('visibilitychange'));
            await until(()=>!q('activity-jump').hidden,'Unseen rows below viewport');
            const scrolled=timeline.scrollTop===0&&report.getBoundingClientRect().top===y&&!!find('#activity .activity-new-divider');
            q('activity-jump').click();
            await until(()=>q('activity-jump').hidden&&!find('#activity .activity-new-divider'),'Jump and acknowledge');
            toggle.click();
            activityFixture.reports.push({seq:3,at:Date.now(),kind:'review',text:'Replacement **summary**'});
            document.dispatchEvent(new Event('visibilitychange'));
            await until(()=>q('activity-report-summary').textContent.includes('Replacement'),'Folded new report');
            // GitHub #1217: the fold is the shared disclosure chevron with its state and label.
            const folded=toggle.getAttribute('aria-expanded')==='false'&&toggle.classList.contains('disclosure')&&!toggle.classList.contains('open')&&!!toggle.getAttribute('aria-label')&&!toggle.textContent.trim()&&!q('activity-report-new').hidden
              &&localStorage.getItem('ac.activity.fold:/tmp/sim/fixture-goal')==='true';
            const fits=report.scrollWidth<=report.clientWidth+1&&timeline.scrollWidth<=timeline.clientWidth+1;
            return {above,badgeNew,newLabel,markdown,history,failedReportCurrent,scrolled,folded,fits,
              clock:firstClock?.textContent.trim(),date:firstClock?.title,judgment:!!judgment?.querySelector('time')};
          })()`);
          assert.match(result.newLabel,language==='en'?/New report/:/새 보고/);
          assert.match(result.clock,/^\d\d:\d\d:\d\d/);
          assert.ok(result.date);
          for(const key of ['above','badgeNew','markdown','history','failedReportCurrent','scrolled','folded','fits','judgment'])assert.ok(result[key],key);
          await browser.goto(pathToFileURL(app).href);
          assert.equal(await browser.eval(`(async()=>{
            const q=id=>document.getElementById(id);
            for(let i=0;i<100&&q('start-tab-tasks').disabled;i++)await new Promise(r=>setTimeout(r,40));
            q('start-tab-tasks').click();
            for(let i=0;i<100&&q('activity-report').hidden;i++)await new Promise(r=>setTimeout(r,40));
            return q('activity-report-toggle').getAttribute('aria-expanded');
          })()`),'false','Goal fold persists across Room reload');
          const completionFixture=fixture+"\nSIM.room.report.tasks[0].status='completed';SIM.room.report.tasks[0].finished_ms=Date.now();SIM.room.report.tasks[0].attempt=2;SIM.room.report.tasks[0].error=null;window.activityFixture.reports[1]={seq:3,at:Date.now()-100,kind:'error',text:'Provider endpoint cannot be reached.'};";
          await browser.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(completionFixture)})`);
          await browser.goto(pathToFileURL(app).href);
          const completed=await browser.eval(`(async()=>{
            const q=id=>document.getElementById(id),until=async(f)=>{for(let i=0;i<125;i++){if(f())return;await new Promise(r=>setTimeout(r,40));}throw Error('Completed handoff report');};
            await until(()=>!q('start-tab-tasks').disabled);AC_I18N.set('${language}');q('start-tab-tasks').click();q('sessions').querySelector('button').click();
            await until(()=>q('activity-report-kind').textContent.trim()==='${language==='en'?'Completed':'완료'}');q('activity-history-toggle').click();
            return {neutral:!q('activity-report').classList.contains('is-error'),history:q('activity-report-history').textContent.includes('Provider endpoint cannot be reached.')};
          })()`);
          assert.ok(completed.neutral,'completed fallback has a neutral current card');
          assert.ok(completed.history,'failed attempt remains in previous reports');
          console.log(language,width,'coordinator Activity passed');
        }
      } finally { await browser.close(); }
    }
  } finally { fs.rmSync(dir,{recursive:true,force:true}); }
})().catch(error=>{console.error(error);process.exitCode=1;});
