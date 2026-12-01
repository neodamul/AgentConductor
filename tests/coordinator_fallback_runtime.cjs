const assert = require('node:assert/strict');
const fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async()=>{
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-coordinator-fallback-'));
  let browser;
  try {
    const file=path.join(dir,'app.html'), url=pathToFileURL(file).href;
    execFileSync(process.execPath,['tests/ui_sim/build.cjs',process.cwd(),file]);
    browser=await launch(findChrome(),{width:1280,height:900});
    for(const [locale,reason] of [['en','Rate limit reached'],['ko','요청 빈도 제한']]){
      await browser.goto(url);
      const preset=`SIM.home.language='${locale}'; window.route={from:'claude',to:'codex',reason:'rate_limit'};
        SIM.reply.chat_history=()=>({turns:[{role:'assistant',text:'Fallback answer',coordinator:'codex',fallback:route}]});
        SIM.reply.coordinator=()=>({history:[{event:'coordinator_fallback',at:Date.now(),seq:1,payload:route}],judgments:[],stdout:'',stderr:''});`;
      await browser.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(preset)})`);
      await browser.goto(url);
      const result=await browser.eval(`(async()=>{
        const q=id=>document.getElementById(id);
        const until=async(f,label)=>{for(let i=0;i<150;i++){if(f())return;await new Promise(r=>setTimeout(r,40));}throw Error(label);};
        await until(()=>q('start-name').value==='sim','Workspace ready');
        AC_I18N.set('${locale}');
        q('start-chat-button').click();
        await until(()=>q('start-chat-log').textContent.includes('Fallback answer'),'Chat delivered');
        const chat=q('start-chat-log').textContent;
        q('start-chat-button').click();
        SIM.home.run_available=true;
        SIM.home.run_state='running';
        SIM.room.report.tasks.forEach(task=>task.status='completed');
        document.dispatchEvent(new Event('visibilitychange'));
        await until(()=>!q('start-tab-verify').disabled,'Verify enabled');
        q('start-tab-verify').click();
        await until(()=>q('activity').textContent.includes('claude → codex'),'Room route');
        return {chat,activity:q('activity').textContent};
      })()`);
      assert.match(result.chat,/codex.*claude → codex/);
      assert.ok(result.chat.includes(reason),result.chat);
      assert.ok(result.activity.includes(reason),result.activity);
      console.log(locale,'chat and Room coordinator fallback receipt passed');
    }
  } finally {
    if(browser)await browser.close();
    fs.rmSync(dir,{recursive:true,force:true});
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
