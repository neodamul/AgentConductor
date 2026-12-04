// GitHub #1169: Goal token usage, summed from every usage report of each task, by agent and by task.
const tokenUsageFixture=[{task:'task-1',input:182340,output:12480},{task:'task-2',input:96210,output:8905},{task:'task-3',input:null,output:null}];
const tokenNumber=value=>value==null?'보고되지 않음':value.toLocaleString('ko-KR');
function tokenUsageFor(id){return tokenUsageFixture.find(row=>row.task===id)||{input:null,output:null};}
function openTokenUsage(goal){
 const dialog=document.getElementById('token-usage-dialog'),cell=(tag,text,cls)=>{const el=document.createElement(tag);el.textContent=text;if(cls)el.className=cls;return el;};
 const rows=outlineTasks.map((task,index)=>({...task,index,...tokenUsageFor(task.id)})),reported=rows.filter(row=>row.input!=null);
 const sum=(list,key)=>list.reduce((total,row)=>total+(row[key]||0),0),input=sum(reported,'input'),output=sum(reported,'output');
 const stat=document.getElementById('token-usage-total');stat.replaceChildren();
 for(const [label,value] of [['입력',input],['출력',output],['합계',input+output]]){const part=cell('div','','st');part.append(cell('span',label,'l'),cell('span',tokenNumber(value),'v'));stat.append(part);}
 const table=(id,head,lines)=>{const body=document.getElementById(id);body.replaceChildren();const tr=document.createElement('tr');head.forEach((h,i)=>tr.append(cell('th',h,i>1?'tn':'')));body.append(tr);lines.forEach(line=>{const row=document.createElement('tr');line.forEach((value,i)=>row.append(cell('td',value,i>1?'tn':'')));body.append(row);});};
 const agents=[...new Set(rows.map(row=>row.agent))].map(agent=>{const mine=rows.filter(row=>row.agent===agent),seen=mine.filter(row=>row.input!=null),none=!seen.length;return [agent,mine.length+'개',none?'보고되지 않음':tokenNumber(sum(seen,'input')),none?'—':tokenNumber(sum(seen,'output')),none?'—':tokenNumber(sum(seen,'input')+sum(seen,'output'))];});
 table('token-usage-agents',['에이전트','작업','입력','출력','합계'],agents);
 table('token-usage-tasks',['작업','에이전트','입력','출력','합계'],rows.map(row=>['T'+(row.index+1)+' '+row.title,row.agent,tokenNumber(row.input),row.input==null?'—':tokenNumber(row.output),row.input==null?'—':tokenNumber(row.input+row.output)]));
 document.getElementById('token-usage-note').textContent=`작업 ${rows.length}개 중 ${reported.length}개가 사용량을 보고했습니다. 재시도를 포함해 작업마다 보고된 사용량을 모두 더합니다.`;
 document.getElementById('token-usage-goal').textContent='Goal · '+(goal?.name||document.getElementById('saved-goal-title')?.textContent||'');
 dialog.showModal();
}
document.getElementById('token-usage-close').onclick=()=>document.getElementById('token-usage-dialog').close();
