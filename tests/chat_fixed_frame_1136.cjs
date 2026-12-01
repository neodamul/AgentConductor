// GitHub #1136: in the coordinator chat panel only the conversation scrolls; the header and the input form stay in view.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('chat fixed frame skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-chat-frame-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms)),fail=m=>{throw Error(m);};
const probe=`(()=>{const p=document.getElementById('start-chat'),t=document.getElementById('start-chat-thread'),b=e=>e.getBoundingClientRect();const pb=b(p),h=b(p.querySelector('.chat-head')),f=b(document.getElementById('start-chat-form'));return {panelScroll:p.scrollHeight-p.clientHeight,threadOver:t.scrollHeight-t.clientHeight,threadTop:t.scrollTop,headTop:h.top-pb.top,formGap:pb.bottom-f.bottom,formBottom:f.bottom,vh:innerHeight};})()`;
(async()=>{try{for(const height of [900,560]){const b=await launch(chrome,{width:1280,height});try{
 await b.goto(pathToFileURL(path.join(dir,'app.html')).href);await wait(1500);
 await b.eval(`document.querySelectorAll('dialog[open]').forEach(d=>d.close());document.getElementById('start-chat-button').click()`);await wait(400);
 await b.eval(`(()=>{const log=document.getElementById('start-chat-log'),t=document.getElementById('start-chat-thread');for(let i=0;i<40;i++){const m=document.createElement('div');m.className='chat-msg coordinator';m.innerHTML='<div class="chat-bubble"><p>Message '+i+' with enough text to take a line or two in the panel.</p></div>';log.append(m);}t.scrollTop=t.scrollHeight;})()`);await wait(200);
 const r=await b.eval(probe),tag='h'+height;
 if(r.threadOver<=0)fail(tag+' the conversation must overflow for this check: '+JSON.stringify(r));
 if(r.panelScroll>1)fail(tag+' the panel itself must not scroll: '+JSON.stringify(r));
 if(r.threadTop<=0)fail(tag+' the conversation scrolls on its own: '+JSON.stringify(r));
 if(r.headTop<0||r.headTop>30)fail(tag+' the header stays at the top: '+JSON.stringify(r));
 if(r.formGap<0||r.formGap>30||r.formBottom>r.vh)fail(tag+' the input form stays at the bottom: '+JSON.stringify(r));
 console.log('chat fixed frame',tag,'ok');
}finally{await b.close();}}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
