// GitHub #1201: opening an agent card's Tasks or Models list keeps it inside the card, so the
// narrow Agents panel never gains a horizontal scrollbar; light and dark.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('agent chip rail skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-agent-chip-rail-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
(async()=>{try{const browser=await launch(chrome,{width:800,height:600});try{
 await browser.goto(pathToFileURL(path.join(dir,'app.html')).href);
 const result=await browser.eval(`(async()=>{
  const wait=async(f,why)=>{const end=Date.now()+8000;while(!f()&&Date.now()<end)await new Promise(r=>setTimeout(r,30));if(!f())throw Error(why);};
  SIM.home.proposal=SIM.proposal('ready');SIM.home.revision='r-1201';
  await wait(()=>document.querySelector('.startup-team .startup-profile .fact.tasks'),'task tag in the Agents panel');
  const checked=[];
  for(const theme of ['light','dark']){
   document.documentElement.dataset.theme=theme;
   for(const chip of document.querySelectorAll('.startup-team .startup-profile .fact.tasks,.startup-team .startup-profile .fact.models')){
    document.querySelectorAll('.startup-profile .fact.open').forEach(c=>c.classList.remove('open'));chip.classList.add('open');
    const list=chip.querySelector('.model-list'),team=chip.closest('.startup-team'),card=chip.closest('.startup-profile').getBoundingClientRect(),box=list.getBoundingClientRect(),at=chip.getBoundingClientRect();
    if(getComputedStyle(list).display!=='block')throw Error('open list shows');
    if(team.scrollWidth>team.clientWidth)throw Error(theme+' '+chip.className+' scrolls the panel: '+team.scrollWidth+'>'+team.clientWidth);
    if(box.left<card.left||box.right>card.right)throw Error(theme+' '+chip.className+' leaves its card');
    if(box.top<at.bottom||box.top-at.bottom>8)throw Error(theme+' '+chip.className+' opens right under the chip: '+(box.top-at.bottom));
    checked.push(theme);
   }
  }
  if(checked.length<4)throw Error('checked '+checked.length+' lists');
  return 'ok '+checked.length;
 })()`);
 console.log('agent chip rail',result);
}finally{await browser.close();}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
