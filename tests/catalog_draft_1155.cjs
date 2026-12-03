// GitHub #1155: while the startup form is dirty, each snapshot still hands newer discovered catalogs to the draft.
const fs=require('fs'),vm=require('vm'),assert=require('assert');
const src=fs.readFileSync(require('path').join(__dirname,'../src/ui/startup.js'),'utf8');
const start=src.indexOf('function acFreshCatalogs('),end=src.indexOf('async function action(',start);
assert.ok(start>0&&end>start,'acFreshCatalogs exists before action()');
assert.ok(src.includes('if(draft&&(dirty||planDirty))acFreshCatalogs(draft.profiles,state.config?.profiles);'),'the poll merges catalogs into a dirty draft');
const ctx={copy:x=>JSON.parse(JSON.stringify(x))};vm.createContext(ctx);vm.runInContext(src.slice(start,end),ctx);
const cat=(at,models)=>({models,queried_at:at,source:'s'});
const draft=[{id:'codex',parser:'codex',executable:'codex',args:['edited'],catalog:cat(100,['old'])},{id:'claude',parser:'claude',executable:'claude',catalog:cat(500,['mine'])},{id:'other',parser:'codex',executable:'other-codex',catalog:cat(1,['x'])}];
const latest=[{id:'codex',parser:'codex',executable:'codex',args:[],catalog:cat(200,['old','gpt-6.2-sol'])},{id:'claude',parser:'claude',executable:'claude',catalog:cat(400,['older'])},{id:'other',parser:'codex',executable:'codex',catalog:cat(900,['y'])}];
ctx.acFreshCatalogs(draft,latest);
assert.deepStrictEqual(draft[0].catalog.models,['old','gpt-6.2-sol'],'newer catalog reaches the draft');
assert.deepStrictEqual(draft[0].args,['edited'],'unsaved edits stay');
assert.deepStrictEqual(draft[1].catalog.models,['mine'],'an older backend catalog does not replace a newer draft one');
assert.deepStrictEqual(draft[2].catalog.models,['x'],'a different executable keeps its own catalog');
latest[0].catalog.models.push('later');assert.strictEqual(draft[0].catalog.models.length,2,'the draft gets a copy');
console.log('catalog draft merge ok');
