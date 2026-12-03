// GitHub #1151: a long rewrite error (a whole JSON document) stays one line beside the Prompt optimization button
// and never widens the Goal card; the full text is in the status tooltip.
const fs=require('fs'),path=require('path'),os=require('os'),{execFileSync}=require('child_process'),{pathToFileURL}=require('url');
const {findChrome,launch}=require('./design_parity/cdp.cjs');const chrome=findChrome();if(!chrome){console.log('optimize error line skipped: no Chrome');process.exit(77);}
const root=path.resolve(__dirname,'..'),dir=fs.mkdtempSync(path.join(os.tmpdir(),'ac-optimize-error-'));
execFileSync('node',[path.join(root,'tests/ui_sim/build.cjs'),root,path.join(dir,'app.html')]);
const wait=ms=>new Promise(r=>setTimeout(r,ms));
(async()=>{try{for(const width of [1280,840]){const b=await launch(chrome,{width,height:900});try{
 await b.goto(pathToFileURL(path.join(dir,'app.html')).href);await wait(1500);
 const r=await b.eval(`(()=>{document.querySelectorAll('dialog[open]').forEach(d=>d.close());const s=document.getElementById('start-optimize-status'),row=document.getElementById('start-optimize-button').parentElement,card=row.closest('section')||row.parentElement;
  const before={row:row.getBoundingClientRect().width,card:card.scrollWidth};const full=JSON.stringify({type:'result',is_error:true,result:'x'.repeat(600),usage:{input_tokens:1,output_tokens:2}});
  s.textContent=AC_I18N.format('startup.optimize_failed');s.title=full;
  const b=s.getBoundingClientRect(),btn=document.getElementById('start-optimize-button').getBoundingClientRect();
  return {before,row:row.getBoundingClientRect().width,card:card.scrollWidth,cardClient:card.clientWidth,lines:Math.round(b.height/parseFloat(getComputedStyle(s).lineHeight||16)),sameLine:Math.abs((b.top+b.bottom)/2-(btn.top+btn.bottom)/2)<6,ws:getComputedStyle(s).whiteSpace,title:s.title.length};})()`);
 if(r.ws!=='nowrap'||!r.sameLine)throw Error(width+' status must stay one line beside the button: '+JSON.stringify(r));
 if(Math.abs(r.row-r.before.row)>1||r.card>r.cardClient+1)throw Error(width+' status must not widen the row or card: '+JSON.stringify(r));
 // Even a raw long text (older builds) cannot widen the row: it is clipped with an ellipsis.
 const raw=await b.eval(`(()=>{const s=document.getElementById('start-optimize-status'),row=document.getElementById('start-optimize-button').parentElement;s.textContent='{'+'"k":"v",'.repeat(200)+'}';return {row:row.getBoundingClientRect().width,over:s.scrollWidth>s.clientWidth,right:s.getBoundingClientRect().right<=row.getBoundingClientRect().right+1};})()`);
 if(Math.abs(raw.row-r.before.row)>1||!raw.right)throw Error(width+' a long raw text is clipped inside the row: '+JSON.stringify(raw));
 console.log('optimize error line',width,'ok');
}finally{await b.close();}}}finally{fs.rmSync(dir,{recursive:true,force:true});}})().catch(e=>{console.error(e);process.exitCode=1;});
