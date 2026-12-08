// GitHub #1219: Settings switches the Room activity log between details and summaries; warnings and errors keep one line.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('activity details skipped: no Chrome');process.exit(77);}
const fixture=require('./coordinator_activity_fixture.cjs');
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-activity-details-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms)),fail=m=>{throw Error(m);};
const preset=fixture+";SIM.reply.update_settings=p=>({repository:'',default_repository:'x/y',channel:'stable',verifier_timeout:60,activity_details:false});window.sentSettings=[];SIM.reply.set_update_settings=p=>{window.sentSettings.push(p);return {repository:'',default_repository:'x/y',channel:'stable',verifier_timeout:60,activity_details:p.activity_details};};";
(async()=>{try{for(const lang of ['ko','en']){const b=await launch(chrome,{width:1280,height:900});try{
 const url=pathToFileURL(path.join(dir,'app.html')).href;await b.goto(url);await b.eval(`sessionStorage.setItem('SIM_PRESET',${JSON.stringify(preset)})`);await b.goto(url);await wait(1500);
 await b.eval(`AC_I18N.set('${lang}');document.querySelectorAll('dialog[open]').forEach(d=>d.close());document.getElementById('start-tab-tasks').click()`);await wait(1500);
 // Inject one warning row so the one-line rule is exercised next to ordinary rows.
 const state=()=>b.eval(`(()=>{const rows=[...document.querySelectorAll('#activity .event')],warn=document.querySelector('#activity .event.warning');const shown=e=>e&&getComputedStyle(e).display!=='none';const plain=rows.find(r=>!r.matches('.warning,.error')&&r.querySelector('.event-text'));const wt=warn?.querySelector('.event-text');return {mode:document.documentElement.dataset.activityDetails,rows:rows.length,plain:shown(plain?.querySelector('.event-text')),title:shown(plain?.querySelector('.event-head')),warn:shown(wt),oneLine:wt?getComputedStyle(wt).whiteSpace==='nowrap'&&getComputedStyle(wt).textOverflow==='ellipsis':null,report:shown(document.getElementById('activity-report'))};})()`);
 await b.eval(`(()=>{const a=document.createElement('article');a.className='event warning';a.innerHTML='<code class="event-seq">#99</code><div class="event-body"><div class="event-head"><span>Warn</span></div><p class="event-text">first line of a long warning detail that should stay readable</p></div>';document.getElementById('activity').append(a);})()`);
 let s=await state();
 if(s.mode!=='off'||s.rows<2||s.plain||!s.title||!s.warn||!s.oneLine||!s.report)fail(lang+' saved off hides details, keeps titles, one-line warnings and the report: '+JSON.stringify(s));
 // The Settings switch reflects the saved value and saving it updates the open Room at once.
 await b.eval(`document.getElementById('start-settings-button').click()`);await wait(600);
 const box=await b.eval(`(()=>{const c=document.getElementById('start-activity-details');return {checked:c.checked,label:c.parentElement.textContent.trim()};})()`);
 if(box.checked!==false||box.label!==(lang==='ko'?'활동 기록 상세 표시':'Show activity log details'))fail(lang+' Settings shows the saved switch: '+JSON.stringify(box));
 await b.eval(`document.getElementById('start-activity-details').click();document.getElementById('start-settings-save').click()`);await wait(900);
 const sent=await b.eval(`JSON.stringify(window.sentSettings.at(-1)||null)`);
 s=await state();
 if(!sent.includes('"activity_details":true')||s.mode!=='on'||!s.plain||!s.warn)fail(lang+' saving on shows details in the open Room: '+sent+' '+JSON.stringify(s));
 console.log('activity details',lang,'ok');
}finally{await b.close();}}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
