function acModelCatalogEditor({q,el,getDraft,getAgent,catalogStamp,busy,action,notice,manualModelCatalog}) {
 function catalogChecks(){
  const profile=getDraft().profiles.find(a=>a.id===getAgent());
  const [job,,queued]=profile?catalogStamp(profile):[];
  const running=job==='running'||queued;
  AC_I18N.replace(q('catalog-checks'),...(profile?.catalog?.models||[]).map(model=>{
   const check=profile.catalog.checks?.[model],current=check?.executable===profile.executable;
   const ok=current&&check.verified,bad=current&&!check.verified;
   const row=el('li',undefined,'catalog-check '+(ok?'ok':bad?'failed':'pending'));
   row.append(el('span',ok?'✓':bad?'✗':'•','catalog-mark'),el('code',model),
    el('span',()=>running?acMessage('startup.model_verifying'):ok?acMessage('startup.model_verified'):bad?check.reason:acMessage('startup.model_unverified'),'small muted'));
   if(current&&check.checked_at>0)row.title=acMessage('startup.model_checked_at',{time:new Date(check.checked_at*1000).toLocaleString()});
   return row;
  }));
  q('catalog-verify').disabled=running||busy();
  q('catalog-apply').disabled=running||busy();
 }
 async function saveModelCatalog(recheck){
  const agent=getAgent(),timeout=q('catalog-probe-timeout');
  if(!timeout.reportValidity())return;
  try{
   const catalog=manualModelCatalog(q('catalog-json').value,Math.floor(Date.now()/1000));
   const saved=await action({kind:'catalog',agent,catalog,probe_timeout_seconds:timeout.valueAsNumber});
   if(saved&&recheck)await action({kind:'discover',agent,recheck:true});
   if(saved&&!recheck)q('catalog-dialog').close();
   catalogChecks();
  }catch(e){notice(e.message,true);}
 }
 q('catalog-verify').onclick=()=>saveModelCatalog(true);
 q('catalog-apply').onclick=()=>saveModelCatalog(false);
 return {catalogChecks};
}
