// GitHub #1238: after an automatic merge the Review & Merge step keeps the merged summary inline.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('auto merge summary skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-auto-merge-summary-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
// The snapshot report has no candidate (as after the merge); the evidence report still names the merged commit.
const preset="SIM.home.run_available=true;SIM.home.run_state='completed';SIM.room.automatic_merge=true;const r=SIM.room.report;r.state='completed';r.branch='main';r.tasks.forEach(t=>t.status='completed');r.candidate=null;SIM.reply.evidence=()=>({revision:SIM.room.revision,report:{...JSON.parse(JSON.stringify(SIM.room.report)),candidate:{commit:'b'.repeat(40)}},diff:'diff --git a/src/a.rs b/src/a.rs\\n+merged\\ndiff --git a/src/b.rs b/src/b.rs\\n+merged\\n',truncated:false,test_output:[{task:'task-1',exit_code:0,timed_out:false,stdout:'',stderr:''}]});";
(async()=>{try{const browser=await launch(chrome,{width:1280,height:900});try{
 await browser.goto(pathToFileURL(path.join(dir,'app.html')).href+'?run=done');
 await browser.eval("window.__beforePreset=true");
 await browser.eval(`PRESET(${JSON.stringify(preset)})`);
 for(let i=0;i<60;i++){try{if(await browser.eval("!window.__beforePreset && !!document.getElementById('start-tab-tasks')"))break;}catch{}await new Promise(r=>setTimeout(r,50));}
 const result=await browser.eval(`(async()=>{
  const wait=async(f,label,ms=8000)=>{const end=Date.now()+ms;while(!f()&&Date.now()<end)await new Promise(r=>setTimeout(r,30));if(!f())throw Error(label);};
  await wait(()=>!document.getElementById('start-tab-tasks').disabled,'tasks tab enabled');
  document.getElementById('start-tab-tasks').click();
  const box=document.getElementById('review-summary');
  await wait(()=>!box.hidden,'the merged summary is shown inline');
  const text=box.textContent;
  for(const want of ['src/a.rs','src/b.rs',acMessage('room.review_merged_automatically'),acMessage('room.review_auto_merged_note'),'main · '+'b'.repeat(12),acMessage('room.review_tests_passed',{value1:1,value2:1})])
    if(!text.includes(want))throw Error('summary names '+want+': '+text);
  if(box.querySelector('.stat .st .v').textContent!=='2')throw Error('two changed files');
  if(document.getElementById('review-footer').hidden)throw Error('View result stays');
  return text.length;
 })()`);
 console.log('auto merge summary ok',result);
}finally{await browser.close();}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
