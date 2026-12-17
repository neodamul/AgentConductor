"""GitHub #1339: the Agents tab models tag lists the newest model first and hides Claude's `default` alias."""
import json, pathlib, subprocess, unittest
ROOT = pathlib.Path(__file__).resolve().parents[1]
class ModelsTagOrder(unittest.TestCase):
    def test_newest_first_without_claude_default(self):
        lib = (ROOT / "src/ui/i18n.js").read_text(encoding="utf-8")
        helper = next(line for line in lib.splitlines() if line.startswith("function acNewestModels("))
        cases = """
const eq=(p,want)=>{const got=JSON.stringify(acNewestModels(p));if(got!==JSON.stringify(want))throw Error(got);};
eq({parser:'claude',catalog:{models:['default','claude-opus-4-1','sonnet[1m]','claude-opus-4-5']}},['claude-opus-4-5','claude-opus-4-1','sonnet[1m]']);
eq({parser:'codex',catalog:{models:['gpt-5','gpt-5.1-codex','gpt-5.2-codex','default']}},['gpt-5.2-codex','gpt-5.1-codex','gpt-5','default']);
eq(undefined,[]);
"""
        subprocess.run(["node", "-e", helper + "\n" + cases], check=True, capture_output=True, text=True)
        script = (ROOT / "src/ui/startup.js").read_text(encoding="utf-8")
        self.assertIn("function modelsFact(p,query,index){const models=acNewestModels(p),", script)
if __name__ == '__main__': unittest.main()
