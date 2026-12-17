from ui_messages import js_prelude, translated_message
"""Offline checks for operator model IDs when a CLI has no discovery command."""
import json, pathlib, subprocess, unittest
ROOT = pathlib.Path(__file__).resolve().parents[1]
class CustomModels(unittest.TestCase):
    def test_model_ids_are_registered_without_a_cli_or_http_request(self):
        script = (ROOT / "src/ui/startup.js").read_text(encoding="utf-8")
        helper = next((line.strip() for line in script.splitlines() if line.strip().startswith("function manualModelCatalog(")), None)
        self.assertIsNotNone(helper, "missing manual model catalog parser")
        cases = """
const good=manualModelCatalog('company-small\\ncompany-large\\ncompany-small',42);
if(JSON.stringify(good.models)!=='["company-small","company-large"]'||good.queried_at!==42||!good.source.includes('Operator-configured'))throw Error('manual catalog provenance');
for(const bad of ['', 'bad model', '--unsafe', Array.from({length:1025},(_,i)=>'m'+i).join('\\n')]){let rejected=false;try{manualModelCatalog(bad,42)}catch{rejected=true}if(!rejected)throw Error('invalid catalog accepted');}
const observed={models:['observed'],source:'CLI output',queried_at:1,cli_version:'1'};
if(JSON.stringify(manualModelCatalog(JSON.stringify(observed),42))!==JSON.stringify(observed))throw Error('observed provenance changed');
"""
        subprocess.run(["node", "-e", js_prelude()+helper + "\n" + cases], check=True, capture_output=True, text=True)
    def test_ui_discloses_discovery_limit_and_keeps_existing_models(self):
        html=(ROOT / "src/ui/startup.html").read_text(encoding="utf-8")
        script=(ROOT / "src/ui/startup.js").read_text(encoding="utf-8")
        self.assertIn('startup.this_cli_does_not_expose_model_discovery_enter',html)
        self.assertIn("p.catalog?.models.join('\\n')",script)
        editor=(ROOT / "src/ui/model_catalog_editor.js").read_text(encoding="utf-8")
        self.assertIn("manualModelCatalog(q('catalog-json').value",editor)
    def test_pickers_offer_only_verified_custom_ids(self):
        """GitHub #1340: unverified and failed manual IDs stay out of every model picker."""
        lib=(ROOT / "src/ui/i18n.js").read_text(encoding="utf-8")
        helper=next(line for line in lib.splitlines() if line.startswith("function acPickerModels("))
        cases = """
const checks={good:{verified:true,executable:'/x'},bad:{verified:false,reason:'no',executable:'/x'},moved:{verified:true,executable:'/old'}};
const custom={parser:'custom',executable:'/x',catalog:{origin:'manual',models:['good','bad','new','moved'],checks}};
if(JSON.stringify(acPickerModels(custom))!=='["good"]')throw Error('unverified custom id offered');
if(acPickerModels({...custom,model_discovery:{}}).length!==4)throw Error('discovered ids hidden');
if(acPickerModels({parser:'claude',catalog:{origin:'manual',models:['a']}}).length!==1)throw Error('built-in ids hidden');
if(acPickerModels(undefined).length!==0)throw Error('missing profile');
"""
        subprocess.run(["node", "-e", helper + "\n" + cases], check=True, capture_output=True, text=True)
        script=(ROOT / "src/ui/startup.js").read_text(encoding="utf-8")
        for picker in ["function defaultChoices(p){const models=acPickerModels(p)", "const listed=acPickerModels(p)"]:
            self.assertIn(picker, script)
        self.assertIn("ids=acPickerModels(p)", (ROOT / "src/ui/role_choices.js").read_text(encoding="utf-8"))
        self.assertIn("models=acPickerModels(picked)", (ROOT / "src/ui/room_render.js").read_text(encoding="utf-8"))
        self.assertIn('startup.verify_models_cost', (ROOT / "src/ui/startup.html").read_text(encoding="utf-8"))
if __name__ == '__main__': unittest.main()
