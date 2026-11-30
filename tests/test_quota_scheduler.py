from ui_messages import js_prelude, translated_message
import re
import subprocess
import unittest
from pathlib import Path

class QuotaSchedulerTests(unittest.TestCase):
    def test_inflight_metadata_does_not_skip_the_other_agent_or_block_editing(self):
        source = Path("src/ui/startup.js").read_text(encoding="utf-8")
        auto = re.search(r"function autoDiscover\(\)\{[^\n]+\}", source).group(0)
        busy = re.search(r"const busy=\(\)=>[^;]+;", source).group(0)
        script = r"""
const assert=require('node:assert/strict');let mutating=false,maintenance=false,goalChanging=false,planStarting=0,startPending=false;
const state={metadata_job:{state:'running',kind:'quota:codex'},quota_job:{state:'running',kind:'quota:codex'},quota_refresh_due:{codex:false,claude:true},job:null,config:{repository:'C:/project',profiles:[{id:'codex',parser:'codex'},{id:'claude',parser:'claude'}]}};
const quotaRefreshed=new Map([['codex',Date.now()]]),addedAgents=new Set();let calls=[];
const action=p=>calls.push(p),background=action,refreshQuota=agent=>action({kind:'quota',agent}),dirty=false,planDirty=false,draft={profiles:[]};
"""+busy+auto+r"""
assert.equal(busy(),false);autoDiscover();assert.equal(calls.length,0);assert.equal(quotaRefreshed.has('claude'),false);
state.quota_job.state='completed';state.metadata_job.state='completed';autoDiscover();assert.equal(calls.length,1);assert.equal(calls[0].agent,'claude');
planStarting=Date.now();assert.equal(busy(),true);const beforePlanning=calls.length;autoDiscover();assert.equal(calls.length,beforePlanning);planStarting=0;
startPending=true;assert.equal(busy(),true);const beforeStart=calls.length;autoDiscover();assert.equal(calls.length,beforeStart);startPending=false;
maintenance=true;assert.equal(busy(),true);const count=calls.length;autoDiscover();assert.equal(calls.length,count);maintenance=false;
goalChanging=true;assert.equal(busy(),true);const beforeGoal=calls.length;autoDiscover();assert.equal(calls.length,beforeGoal);goalChanging=false;
state.job={state:'running',kind:'plan'};assert.equal(busy(),true);
"""
        subprocess.run(["node","-e",js_prelude()+script],check=True)

    def test_rejected_refresh_does_not_advance_the_cooldown(self):
        source = Path("src/ui/startup.js").read_text(encoding="utf-8")
        refresh = re.search(r"async function refreshQuota\(agent\)\{[^\n]+\}", source).group(0)
        script = "const assert=require('node:assert/strict'),quotaRefreshed=new Map();let workspaceEpoch=0,result=null;const background=async()=>result;"+refresh+"(async()=>{await refreshQuota('claude');assert.equal(quotaRefreshed.has('claude'),false);result={started:true};await refreshQuota('claude');assert.equal(quotaRefreshed.has('claude'),true);})();"
        subprocess.run(["node","-e",js_prelude()+script],check=True)

    def test_background_refresh_never_disables_the_buttons(self):
        # GitHub #1112: automatic refreshes run beside the operator's buttons and never set `mutating`.
        source = Path("src/ui/startup.js").read_text(encoding="utf-8")
        background = re.search(r"async function background\(packet\)\{[^\n]+\}", source).group(0)
        script = "const assert=require('node:assert/strict');let mutating=false,maintenance=false,seen=[];const state={revision:'r1'};const request=async(p,limit,watched)=>{seen.push([mutating,p.revision,watched]);if(p.fail)throw Error('x');return {ok:true};};"+background+"(async()=>{assert.deepEqual(await background({kind:'quota'}),{ok:true});assert.equal(await background({kind:'quota',fail:true}),null);assert.deepEqual(seen,[[false,'r1',true],[false,'r1',true]]);assert.equal(mutating,false);})().catch(e=>{console.error(e);process.exit(1);});"
        subprocess.run(["node","-e",js_prelude()+script],check=True)

if __name__ == "__main__":
    unittest.main()
