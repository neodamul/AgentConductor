module.exports = String.raw`
SIM.home.run_available=true; SIM.home.run_state='running';
SIM.room.phase={slug:'fixture-goal',goal_root:'/tmp/sim/fixture-goal'};
const at=Date.now();
window.activityFixture={
  entries:Array.from({length:20},(_,i)=>({seq:i+1,at:at-600000+i*1000,kind:'progress',payload:{type:'text',part:{text:'Provider output '+i}}})),
  reports:[
    {seq:1,at:at-720000,kind:'review',text:'Earlier **report**'},
    {seq:2,at,kind:'verification_failed',text:'**Two checks failed.**\n\n- Review the parser'}
  ]
};
SIM.reply.render_markdown=p=>({html:p.texts.map(t=>t.startsWith('**Two checks failed.**') ?
  '<p><strong>Two checks failed.</strong></p><ul><li>Review the parser</li></ul>' : null)});
SIM.reply.task=p=>({task:SIM.room.report.tasks[p.index],events:activityFixture.entries,reports:activityFixture.reports,
  coordinator_decisions:[{seq:101,at:at-594500,kind:'review',judgment:'revise',task:'task-1',detail:'Retry the checks'}],
  decisions:[],knowledge:[],step_lessons:[],usage:null,stdout:'',stderr:''});
`;
