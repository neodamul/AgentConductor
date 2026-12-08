const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm');
const source=fs.readFileSync('src/ui/startup.js','utf8'),nodes=new Map(),calls=[];
function q(id){if(!nodes.has(id))nodes.set(id,{children:[],focus(){this.focused=true;}});return nodes.get(id);}
function el(tag,text,cls){return {tag,text:typeof text==='function'?text():text,cls,children:[],dataset:{},append(...items){this.children.push(...items);}};}
const context={q,el,calls,document:{querySelectorAll:()=>[]},goalFields:()=>[],holdGoalFields(){},copy:v=>JSON.parse(JSON.stringify(v)),profiles(){},renderButtons(){},window:{stopRoom(){calls.push('stop');},__acRoomRun:'old'},setTimeout,acMessage:key=>key,notice(){},showStep(name){calls.push(name);},leave(callback){calls.push('leave');callback();},action:async packet=>{calls.push(packet);return context.succeeds?{changed:true}:null;},poll:async()=>{},busy:()=>false,renderPlanPhases(){},AC_I18N:{replace(node,...items){node.children=items;},bind(){}},state:{config:{},run_state:'completed',slugs:[{slug:'ladder_game',goal:'Ladder',active:false,progress:{stage:'completed',phases:[]}},{slug:'marble_game',goal:'Marble',active:true,progress:{stage:'no_plan',phases:[]}}]},succeeds:true};
context.request = async () => ({});
context.state.config.goal = '';
q('goal').value = 'Old Goal text';
context.window.acGoalRows = {
  renderList(goals, row) { q('goal-list').children = goals.map(row); },
  decorate(item, goal, {actions}) { item.append(...actions); }
};
vm.createContext(context);vm.runInContext("let goalChanging=false,profileStamp='',workspaceEpoch=0,draft={},composing=true,dirty=true,planDirty=true,planStamp='old',goalsStamp='',reviewedPlan={},polling=false;const quotaRefreshed=new Map([['claude',123]]);const finishPhasedResult=async()=>{};",context);
const start=source.indexOf('async function changeGoal('),end=source.indexOf('// DD-65:',start);assert(start>=0&&end>start);vm.runInContext(source.slice(start,end),context);
(async()=>{
 await vm.runInContext('changeGoal(null)',context);assert.equal(calls[0].kind,'new_goal');assert.equal(context.window.__acRoomRun,null);assert(q('goal').focused);assert.equal(q('goal').value,'','a new Goal replaces the old Goal text even mid-composition');assert.equal(vm.runInContext('composing',context),false);assert.equal(vm.runInContext('workspaceEpoch',context),1);assert.equal(vm.runInContext('quotaRefreshed.get("claude")',context),123,'goal changes must not reset account refresh cadence');assert.equal(vm.runInContext('reviewedPlan',context),null);
 calls.length=0;await vm.runInContext('changeGoal("ladder_game")',context);assert.deepEqual(JSON.parse(JSON.stringify(calls[0])),{kind:'select_goal',slug:'ladder_game'});
 context.succeeds=false;calls.length=0;const epoch=vm.runInContext('workspaceEpoch',context);context.window.__acRoomRun='kept';await vm.runInContext('changeGoal(null)',context);assert.equal(context.window.__acRoomRun,'kept');assert.equal(vm.runInContext('workspaceEpoch',context),epoch);assert(!calls.includes('stop'));
 vm.runInContext('renderGoals()',context);assert.equal(q('goal-count').textContent,'2','the Goal list button counts the saved goals');assert.equal(q('goal-list').children.length,2);const selector=q('goal-list').children[0].children.find(item=>item.tag==='button');assert(selector,'inactive goal remains selectable');selector.onclick();assert(calls.includes('leave'),'selection uses existing unsaved-edit confirmation');
 console.log('Goal controls route new/select requests, preserve quota cadence, retain failed views, and expose prior goals.');
})().catch(error=>{console.error(error);process.exitCode=1;});
