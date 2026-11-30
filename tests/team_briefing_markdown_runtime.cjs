const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

const longCode = 'x'.repeat(900);
const oversized = '# ' + 'y'.repeat(57 * 1024);
const sample = '# Check the run\n\n- Read the evidence\n\n```text\n' + longCode + '\n```\n\n<script>unsafe()</script> <img src=x onerror=unsafe()>';
const html = '<h1>Check the run</h1><ul><li>Read the evidence</li></ul><pre><code>' + longCode +
  '</code></pre><p>&lt;script&gt;unsafe()&lt;/script&gt; &lt;img src=x onerror=unsafe()&gt;</p>';
const response = {
  state:'running', observed_at_ms:1, approvals:[],
  sessions:[{
    agent:'fixture', task:'task-1', state:'running', attempt:1,
    process:{state:'present', observed_at_ms:1},
    work:sample, last_activity:{kind:'progress', freshness:'fresh', text:sample},
    memory_report:{source:'local', freshness:'fresh', summary:'**Memory**'},
    attention:'**Attention**', next_action:'**Next action**'
  },{
    agent:'fixture', task:'task-2', state:'running', attempt:1,
    process:{state:'present', observed_at_ms:1},
    work:'Long fallback', memory_report:{note:'No report'}, next_action:oversized
  }]
};
const rendered = {[sample]:html, '**Memory**':'<p><strong>Memory</strong></p>',
  '**Attention**':'<p><strong>Attention</strong></p>', '**Next action**':'<p><strong>Next action</strong></p>'};
const preset = `
  const briefing=${JSON.stringify(response)};
  const rendered=${JSON.stringify(rendered)};
  SIM.reply.workspace_briefing=()=>briefing;
  SIM.reply.briefing=()=>briefing;
  SIM.reply.render_markdown=packet=>({html:packet.texts.map(text=>rendered[text]??null)});
`;

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-team-briefing-'));
  const app = path.join(dir, 'app.html');
  try {
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), app]);
    for (const width of [840,1280]) {
      const browser = await launch(findChrome(), {width,height:900});
      try {
        for (const theme of ['light','dark']) {
          await browser.goto(pathToFileURL(app).href);
          await browser.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(preset)})`);
          await browser.goto(pathToFileURL(app).href);
          const report = await browser.eval(`(async()=>{
            const q=id=>document.getElementById(id);
            const until=async (ok,name)=>{
              for(let i=0;i<150;i++){if(ok())return;await wait(30);}
              throw Error(name);
            };
            document.documentElement.dataset.theme='${theme}';
            await until(()=>q('start-name').value==='sim','Workspace loaded');
            SIM.home.run_available=true;
            SIM.home.run_state='running';
            document.dispatchEvent(new Event('visibilitychange'));
            const snapshots=[];
            for(const surface of ['workspace','room']){
              if(surface==='room'){
                q('start-tab-tasks').click();
                await until(()=>document.body.classList.contains('on-run'),'open Room');
              }
              await until(()=>!q('brief-team').disabled,'briefing enabled');
              q('brief-team').click();
              const dialog=q('briefing-dialog'), list=q('briefing-sessions');
              await until(()=>dialog.open && list.querySelectorAll('.room-markdown[data-rendered]').length===5,
                'format all five fields in '+surface);
              const card=list.querySelector('.briefing-session');
              snapshots.push({
                route:SIM.log.some(p=>surface==='room'?p.kind==='briefing':p.kind==='workspace_briefing'),
                headings:card.querySelectorAll('.room-markdown h1').length,
                lists:card.querySelectorAll('.room-markdown ul li').length,
                code:card.querySelectorAll('.room-markdown pre code').length,
                inline:[...card.querySelectorAll('strong')].map(n=>n.textContent),
                inert:!card.querySelector('script,img')&&card.textContent.includes('<script>unsafe()</script>')&&card.textContent.includes('<img src=x'),
                label:!card.querySelector('h3').classList.contains('room-markdown'),
                literal:list.lastElementChild.textContent.includes('# '+'y'.repeat(57*1024))&&!SIM.log.some(p=>(p.p.texts||[]).some(t=>t.length>56*1024)),
                fits:dialog.scrollWidth<=dialog.clientWidth+1&&list.scrollWidth<=list.clientWidth+1&&[...card.querySelectorAll('pre')].every(n=>n.scrollWidth>n.clientWidth)
              });
              dialog.close();
              await wait(100);
            }
            return snapshots;
          })()`);
          for (const snapshot of report) assert.deepEqual(snapshot, {
            route:true, headings:2, lists:2, code:2,
            inline:['Memory','Attention','Next action'], inert:true, label:true, literal:true, fits:true
          }, `${theme} ${width}`);
          console.log(theme, width, 'Workspace and Room briefing passed');
        }
      } finally {
        await browser.close();
      }
    }
  } finally {
    fs.rmSync(dir, {recursive:true, force:true});
  }
})().catch(error=>{console.error(error); process.exitCode=1;});
