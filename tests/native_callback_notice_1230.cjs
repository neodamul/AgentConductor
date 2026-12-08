// GitHub #1230: a full-access refusal offers the operator's switch to native_callback, confirmed first.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('native callback notice skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-native-callback-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const preset="SIM.home.run_available=true;SIM.home.run_state='running';SIM.room.report.state='blocked';const t=SIM.room.report.tasks[0],p=SIM.room.report.plan,a=p.agents.find(x=>x.id===p.tasks[0].agent);a.parser='claude';a.permission_mode='full_access';t.status='permission_denied';t.error='Claude permission policy: requested full_access, effective mode=default; no generation prompt was sent.';";
(async()=>{try{const browser=await launch(chrome,{width:1280,height:900});try{
 await browser.goto(pathToFileURL(path.join(dir,'app.html')).href+'?run=blocked');
 await browser.eval("window.__beforePreset=true");
 await browser.eval(`PRESET(${JSON.stringify(preset)})`);
 let ready=false;for(let i=0;i<60;i++){try{ready=await browser.eval("!window.__beforePreset && !!document.getElementById('start-tab-tasks')");}catch{}if(ready)break;await new Promise(r=>setTimeout(r,50));}
 const result=await browser.eval(`(async()=>{
  const wait=async(f,label,ms=8000)=>{const end=Date.now()+ms;while(!f()&&Date.now()<end)await new Promise(r=>setTimeout(r,30));if(!f())throw Error(label);};
  await wait(()=>!document.getElementById('start-tab-tasks').disabled,'tasks tab enabled');
  document.getElementById('start-tab-tasks').click();
  await wait(()=>!(document.getElementById('task-notice')||{hidden:true}).hidden,'notice is shown');
  const box=document.getElementById('task-notice'),button=[...box.querySelectorAll('button')].find(b=>b.textContent.trim()===acMessage('room.notice_native_callback'));
  if(!button)throw Error('switch offered: '+box.textContent);
  if(button.dataset.actionIcon!=='sliders')throw Error('switch has an icon');
  if(!box.querySelector('b').textContent===acMessage('room.notice_permission_refused'))throw Error('heading names the refusal');
  button.click();
  await wait(()=>document.getElementById('decision-dialog').open,'switch asks first');
  if(SIM.log.some(e=>e.kind==='action'&&e.p.action.kind==='native_callback'))throw Error('nothing changes before the confirmation');
  document.getElementById('dialog-confirm').click();
  await wait(()=>SIM.log.some(e=>e.kind==='action'&&e.p.action.kind==='native_callback'),'confirm sends native_callback',5000);
  return SIM.log.find(e=>e.kind==='action'&&e.p.action.kind==='native_callback').p.action.agent;
 })()`);
 if(!result)throw Error('the switch names its agent');
 console.log('native callback notice ok',result);
}finally{await browser.close();}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
