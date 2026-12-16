"""GitHub #1331: the Room's automatic quota refresh waits while a decision is being confirmed or sent,
so a tool decision is not refused as "another UI action is still running"."""
import re
import subprocess
import unittest
from pathlib import Path


class RoomQuotaDecisionTests(unittest.TestCase):
    def test_auto_refresh_waits_for_an_open_decision(self):
        source = Path("src/ui/room.js").read_text(encoding="utf-8")
        auto = re.search(r"function autoQuotaRefresh\(\)\{[^\n]+\}", source).group(0)
        script = r"""
const assert=require('node:assert/strict');let roomStopped=false,toolBusy=false,calls=[];
const dialog={open:false},$=id=>id==='decision-dialog'?dialog:{},busy=()=>false,refreshQuota=agent=>calls.push(agent);
const snapshot={coordinator_busy:false,quota_refresh_due:{claude:true},report:{state:'waiting_approval',plan:{agents:[{id:'claude',parser:'claude'}]}}};
""" + auto + r"""
dialog.open=true;autoQuotaRefresh();assert.deepEqual(calls,[]);dialog.open=false;
toolBusy=true;autoQuotaRefresh();assert.deepEqual(calls,[]);toolBusy=false;
autoQuotaRefresh();assert.deepEqual(calls,['claude']);
"""
        subprocess.run(["node", "-e", script], check=True)

    def test_a_listed_request_holds_the_refresh_from_click_to_send(self):
        source = Path("src/ui/room_render.js").read_text(encoding="utf-8")
        click = re.search(r"button\.onclick=async\(\)=>\{[^\n]+", source).group(0)
        self.assertIn("if(toolBusy)return;toolBusy=true;try{", click)
        self.assertIn("finally{toolBusy=false;}", click)


if __name__ == "__main__":
    unittest.main()
