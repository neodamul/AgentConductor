// GitHub #1314: a new agent's untouched default fallback never sits in its own quota group, where saving
// would fail; it moves to an agent in another group, or to none when no such agent exists.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('default fallback 1314 skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-default-fallback-1314-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms)),fail=m=>{throw Error(m);};
(async()=>{try{const b=await launch(chrome,{width:1280,height:900});try{
 await b.goto(pathToFileURL(path.join(dir,'app.html')).href);await wait(1500);
 const until=async(code,name)=>{for(let i=0;i<150;i++){if(await b.eval(code).catch(()=>false))return;await wait(100);}fail('timed out: '+name);};
 await until("document.querySelectorAll('#start-profiles .startup-profile').length===2",'two agent cards');
 const register=async(id,executable)=>{
  await b.eval("document.getElementById('start-add').click()");await until("document.getElementById('start-agent-dialog').open",'dialog for '+id);
  await b.eval(`{SIM.log.length=0;const q=id=>document.getElementById(id);q('start-agent-id').value=${JSON.stringify(id)};q('start-executable').value=${JSON.stringify(executable)};q('start-agent-apply').click()}`);
  await until("SIM.log.some(x=>x.kind==='save_profiles')",id+' saved');
  return JSON.parse(await b.eval("JSON.stringify(Object.fromEntries(SIM.log.find(x=>x.kind==='save_profiles').p.profiles.map(p=>[p.id,p.fallback&&p.fallback.agent])))"));
 };
 // Same CLI as the Claude Code card: the default (Claude Code) moves to Codex, another account.
 const same=await register('claude-2','/usr/local/bin/claude');
 if(same['claude-2']!=='codex')fail('default fallback stayed in the same quota group: '+JSON.stringify(same));
 if(same.codex!=='claude-2')fail('the new target does not fall back to the new agent: '+JSON.stringify(same));
 // Only agents of the same CLI: no fallback rather than a refused save.
 await b.eval("SIM.home.config.profiles=SIM.home.config.profiles.filter(p=>p.parser==='claude').map(p=>({...p,fallback:null}))");
 await until("document.querySelectorAll('#start-profiles .startup-profile').length===1",'one Claude card');
 const alone=await register('claude-3','/usr/local/bin/claude');
 if(alone['claude-3']!==null||alone.claude!==null)fail('a same-group fallback was saved: '+JSON.stringify(alone));
 console.log('default fallback 1314: a new agent never defaults to a fallback in its own quota group');
}finally{await b.close();}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
