// GitHub #1199: a Codex error item the engine recorded as a warning (config notices) shows as a warning row; a real error item stays an error.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('codex warning skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-codex-warning-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms)),fail=m=>{throw Error(m);};
const item=(seq,kind,message)=>`{seq:${seq},kind:'${kind}',payload:{type:'item.completed',item:{id:'item_${seq}',type:'error',message:${JSON.stringify(message)}}}}`;
const preset=`SIM.home.run_available=true;SIM.home.run_state='running';SIM.reply.task=p=>({task:SIM.room.report.tasks[p.index],events:[${item(1,'warning','[features].multi_agent is deprecated.')},${item(2,'error','stream disconnected before completion')}],decisions:[],knowledge:[],step_lessons:[],usage:null,stdout:'',stderr:''});`;
(async()=>{try{const b=await launch(chrome,{width:1280,height:900});try{
 const url=pathToFileURL(path.join(dir,'app.html')).href;await b.goto(url);await b.eval('sessionStorage.setItem("SIM_PRESET",'+JSON.stringify(preset)+')');await b.goto(url);await wait(1200);
 await b.eval("document.getElementById('start-tab-tasks').click()");
 const rows=async()=>JSON.parse(await b.eval("JSON.stringify([...document.querySelectorAll('#activity .event')].map(e=>({cls:e.className,text:e.textContent})))"));
 let list=[];for(let i=0;i<100&&!list.some(r=>/multi_agent/.test(r.text));i++){await wait(100);list=await rows();}
 for(const lang of ['ko','en']){
  await b.eval(`AC_I18N.set('${lang}')`);await wait(200);list=await rows();
  const warn=list.find(r=>/multi_agent/.test(r.text)),err=list.find(r=>/stream disconnected/.test(r.text));
  if(!warn||!err)fail('rows missing: '+JSON.stringify(list));
  const label=await b.eval(`[acMessage('room.cli_warning'),acMessage('room.error')]`);
  if(!/\bwarning\b/.test(warn.cls)||/\berror\b/.test(warn.cls)||!warn.text.includes(label[0]))fail(lang+' config notice is not a warning row: '+JSON.stringify(warn));
  if(!/\berror\b/.test(err.cls)||!err.text.includes(label[1]))fail(lang+' real error is not an error row: '+JSON.stringify(err));
 }
 console.log('codex warning: config notices are warning rows; real errors stay error rows (ko, en)');
}finally{await b.close();}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
