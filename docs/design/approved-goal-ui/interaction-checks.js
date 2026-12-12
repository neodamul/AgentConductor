// Design-reference browser regression checks; never exercise real CLI or disk actions.
(async()=>{
 const checks=[];
 function check(name,pass){checks.push({name,pass:!!pass});}
 const wait=()=>new Promise(resolve=>setTimeout(resolve,260));
 async function closeDialog(dialog,value){const closed=new Promise(resolve=>dialog.addEventListener('close',resolve,{once:true}));dialog.close(value);await closed;}
 const initialTheme=document.documentElement.dataset.theme;
 const inspector=document.getElementById('task-inspector-panel');
 {const view=i;i=3;show();const notice=document.getElementById('preview-live-write');
  notice.focus();
  const focusText=getComputedStyle(notice.parentElement,'::after').content;
  check('#1163 keyboard focus discloses the complete notice',document.activeElement===notice&&focusText.includes('tests/auth/'));
  notice.blur();i=view;show();
 }
 check('right inspector defaults closed',inspector.hidden);
 check('right inspector has no close button',!inspector.querySelector('.panel-close,[data-panel-close]'));
 check('no body Details tab',![...document.querySelectorAll('.ttabs>*')].some(el=>el.textContent==='상세'));
 for(let index=0;index<8;index++){
  i=index;show();
  const card=[...document.querySelectorAll('.main>.card')].find(el=>getComputedStyle(el).display!=='none');
  const body=card.querySelector('.card-body'),head=card.querySelector('.cardhead'),footer=card.querySelector('.dir');
  const spacer=document.createElement('div');spacer.style.height='1400px';body.append(spacer);
  const before=[head.getBoundingClientRect().top,footer.getBoundingClientRect().top];
  body.scrollTop=500;
  check('view '+index+' scrolls only body',body.scrollTop===500&&document.querySelector('.main').scrollTop===0);
  check('view '+index+' header/footer stationary',head.getBoundingClientRect().top===before[0]&&footer.getBoundingClientRect().top===before[1]);
  check('view '+index+' footer inside frame',footer.getBoundingClientRect().bottom<=card.getBoundingClientRect().bottom);
  spacer.remove();body.scrollTop=0;
 }
 i=3;show();
 const main=document.querySelector('.main'),fullWidth=main.getBoundingClientRect().width;
 document.getElementById('right-panel-toggle').click();
 check('dock shrinks center',main.getBoundingClientRect().width<fullWidth);
 check('dock does not overlap',Math.abs(main.getBoundingClientRect().right-inspector.getBoundingClientRect().left)<1);
 check('dock is nonmodal',!document.querySelector('.shell').inert&&document.getElementById('side-panel-backdrop').hidden);
 check('right and left visual parity',getComputedStyle(inspector).backgroundColor===getComputedStyle(document.querySelector('.rail')).backgroundColor);
 document.getElementById('sidebar-toggle').click();
 check('independent left toggle',!inspector.hidden&&document.querySelector('.win').classList.contains('sidebar-collapsed'));
 document.getElementById('sidebar-toggle').click();
 selectedOutlineTask=1;renderOutlineSelection('b');
 check('selection updates open dock',inspector.querySelector('[data-detail-field="ownership"]').textContent==='tests/auth/');
 {const was=i;i=5;show();selectedOutlineTask=1;renderOutlineSelection('h');const a=inspector.querySelector('[data-detail-assign]');check('usage-limited task leads with Reassign',a.classList.contains('p')&&a.closest('.detail-inline').classList.contains('needs-agent')&&!inspector.querySelector('[data-detail-guide]').hidden);selectedOutlineTask=0;renderOutlineSelection('h');check('other task keeps a quiet Reassign',inspector.querySelector('[data-detail-assign]').classList.contains('q')&&inspector.querySelector('[data-detail-guide]').hidden);i=was;show();selectedOutlineTask=1;renderOutlineSelection('b');}
 document.getElementById('right-panel-toggle').click();
 check('toggle restores center width',inspector.hidden&&main.getBoundingClientRect().width===fullWidth);
 selectRail('agents');await wait();
 const quota=document.querySelector('.usage-button[data-usage="claude"]');quota.click();await wait();
 const windows=[...document.querySelectorAll('.usage-item')],rings=[...quota.querySelectorAll('.usage-value')];
 check('quota windows have distinct colors',getComputedStyle(rings[0]).stroke!==getComputedStyle(rings[1]).stroke);
 check('quota ring and popup colors match',windows.every((item,index)=>getComputedStyle(item.querySelector('.usage-meter>span')).backgroundColor===getComputedStyle(rings[index]).stroke));
 check('quota legend matches meter',windows.every(item=>getComputedStyle(item.querySelector('.usage-line>span'),'::before').backgroundColor===getComputedStyle(item.querySelector('.usage-meter>span')).backgroundColor));
 document.querySelector('.usage-close').click();
 const icon=document.querySelector('.status-icon'),toolbar=document.querySelector('#right-panel-toggle svg');
 const sizes=[icon.getBoundingClientRect().width,getComputedStyle(icon).borderTopWidth,toolbar.getBoundingClientRect().width];
 const fill=document.documentElement.dataset.previewFill;document.documentElement.dataset.previewFill='true';
 check('full-window preserves icon and border sizes',JSON.stringify(sizes)===JSON.stringify([icon.getBoundingClientRect().width,getComputedStyle(icon).borderTopWidth,toolbar.getBoundingClientRect().width]));
 document.documentElement.dataset.previewFill=fill;
 for(const id of ['workspace-overview','team-brief-dialog','coordinator-chat-panel','settings-panel']){
  openSidePanel(id);check(id+' no focus scrolling',document.querySelector('.win').scrollLeft===0);
  closeSidePanel(id);openSidePanel(id);await wait();
  check(id+' rapid reopen survives timer',!document.getElementById(id).hidden&&document.getElementById(id).classList.contains('is-open'));
  closeSidePanel(id);await wait();
  check(id+' releases background',document.getElementById(id).hidden&&!document.querySelector('.shell').inert);
 }
 const themeSelect=document.getElementById('mock-theme');
 themeSelect.value=initialTheme==='dark'?'light':'dark';themeSelect.dispatchEvent(new Event('change'));
 check('theme changes locally',document.documentElement.dataset.theme!==initialTheme);
 themeSelect.value=initialTheme;themeSelect.dispatchEvent(new Event('change'));
 for(const index of [2,3,4,5,6,7]){
  i=index;show();renderTeamBriefing();
  const cards=[...document.querySelectorAll('.briefing-session')];
  check('view '+index+' factual briefing fields',cards.length===3&&cards.every(card=>['세션:','모델:','시도','프로세스:','메모리 보고','다음 단계:'].every(text=>card.textContent.includes(text))));
 }
 i=0;show();const originalProfile=JSON.stringify(profileFixtures.claude);openProfileEditor('claude');
 check('executable is visible editable',!profileField('executable').readOnly&&profileField('executable').value==='claude');profileField('executable').value='example-cli';
 await closeDialog(profileDialog,'cancel');check('profile cancel preserves values',JSON.stringify(profileFixtures.claude)===originalProfile);
 openProfileEditor('claude');profileField('executable').value='example-cli';profileField('args').value='not JSON';document.getElementById('profile-edit-form').requestSubmit();check('profile rejects invalid args',profileDialog.open&&!!profileField('edit-error').textContent);
 profileField('args').value='[]';let profileClosed=new Promise(resolve=>profileDialog.addEventListener('close',resolve,{once:true}));document.getElementById('profile-edit-form').requestSubmit();await profileClosed;check('profile applies and closes',!profileDialog.open&&profileFixtures.claude.executable==='example-cli');
 openProfileEditor('claude');const providerButton=nativeSelectionButtons.get(profileField('provider'));providerButton.click();check('choice menu belongs to active modal',!selectionMenu.hidden&&selectionMenu.closest('dialog')===profileDialog);closeSelectionMenu();await closeDialog(profileDialog,'cancel');
 i=3;show();openClosePreview();const closing=document.getElementById('close-run-dialog');check('close default keeps background',closing.open&&document.activeElement.value==='keep');await closeDialog(closing,'cancel');check('close cancel recorded safely',document.documentElement.dataset.lastCloseChoice==='cancel');
 openClosePreview();await closeDialog(closing,'keep');check('background choice does not stop preview',document.documentElement.dataset.lastCloseChoice==='keep');openClosePreview();await closeDialog(closing,'stop');check('stop choice only simulates close',document.documentElement.dataset.lastCloseChoice==='stop');
 const priorCoordinator=JSON.stringify(workspaceCoordinator);
 openAssignmentPicker('coordinator','agent');check('Claude Code display name',[...document.querySelectorAll('#assignment-options button')].some(button=>button.dataset.value==='claude'&&button.textContent.includes('Claude Code')));
 closeSelectionMenu(true);check('dismiss preserves assignment',JSON.stringify(workspaceCoordinator)===priorCoordinator);
 openAssignmentPicker('coordinator','agent');document.querySelector('#assignment-options [data-value="claude"]').click();
 check('coordinator selection immediate',selectionMenu.hidden&&workspaceCoordinator.agent==='claude'&&roleAssignments[0].agent==='claude');
 openAssignmentPicker('coordinator','model');check('agent-specific model catalog',!!document.querySelector('#assignment-options [data-value="sonnet"]'));
 document.querySelector('#assignment-options [data-value="sonnet"]').click();check('model selection immediate',workspaceCoordinator.model==='sonnet');
 i=1;show();openAssignmentPicker('role-1','fallback');
 check('fallback excludes primary',!document.querySelector('#assignment-options [data-value="claude"]'));
 document.querySelector('#assignment-options [data-value="custom-cli"]').click();check('fallback applies and resets model',roleAssignments[1].fallback==='custom-cli'&&roleAssignments[1].fallbackModel==='');
 const fallbackButton=document.querySelector('[data-assignment-target="role-1"][data-assignment-field="fallback"]');
 check('fallback arrow separates pairs',fallbackButton.previousElementSibling.classList.contains('assignment-fallback-arrow'));
 openAssignmentPicker('role-1','fallbackModel');check('unsupported catalog offers default/manual',document.querySelectorAll('#assignment-options button').length===2);
 document.querySelector('#assignment-options [data-value="__custom"]').click();
 const manual=document.getElementById('assignment-manual-model');check('manual requires value',!document.getElementById('assignment-manual-form').checkValidity());manual.value='team-fallback-example';document.getElementById('assignment-manual-form').requestSubmit();
 check('fallback model saved',roleAssignments[1].fallbackModel==='team-fallback-example'&&selectionMenu.hidden);
 openAssignmentPicker('role-1','effort');check('effort offers the agent default and five levels',document.querySelectorAll('#assignment-options button').length===6);document.querySelector('#assignment-options [data-value="high"]').click();check('role effort applies',roleAssignments[1].effort==='high'&&document.querySelector('[data-assignment-target="role-1"][data-assignment-field="effort"]').textContent.includes('high'));openAssignmentPicker('role-1','fallbackEffort');document.querySelector('#assignment-options [data-value="medium"]').click();check('fallback effort applies',roleAssignments[1].fallbackEffort==='medium');
 openAssignmentPicker('role-1','fallback');document.querySelector('#assignment-options [data-value=""]').click();check('no fallback disables its model',document.querySelector('[data-assignment-target="role-1"][data-assignment-field="fallbackModel"]').disabled);
 {const saved=roleAssignments.map(item=>({...item})),coordinator={...workspaceCoordinator};document.querySelector('[data-role-defaults]').click();check('apply agent role defaults assigns every role',roleAssignments.every(item=>item.agent&&item.fallback&&item.agent!==item.fallback&&!item.model)&&roleAssignments[1].agent==='codex'&&document.querySelector('[data-assignment-target="role-1"][data-assignment-field="agent"] span').textContent==='Codex');saved.forEach((item,k)=>Object.assign(roleAssignments[k],item));Object.assign(workspaceCoordinator,coordinator);refreshAssignmentChoices();}
 openSidePanel('settings-panel');await wait();
 const themeButton=nativeSelectionButtons.get(document.getElementById('mock-theme'));themeButton.click();
 check('settings uses same anchored menu',!selectionMenu.hidden&&selectionAnchor===themeButton&&!selectionMenu.hasAttribute('aria-modal'));
 const bounds=selectionMenu.getBoundingClientRect(),anchor=themeButton.getBoundingClientRect();check('choice menu anchored',Math.abs(bounds.left-anchor.left)<2&&Math.abs(bounds.top-anchor.bottom-6)<2);
 closeSelectionMenu();closeSidePanel('settings-panel');await wait();
 i=7;show();showGoalResult('rotation');document.getElementById('goal-result-dialog').close();openWorkspace();await wait();
 {
  const search=document.getElementById('workspace-goal-search'),sort=document.getElementById('workspace-goal-sort');
  check('#1102: Goal history has search and sort',search&&sort);
  if(search&&sort){
   const list=document.getElementById('workspace-goal-list');
   const rows=()=>Array.from(list.querySelectorAll('.goal-list-row'));
   const query=value=>{search.value=value;search.dispatchEvent(new Event('input'));};
   const extra=previewGoalHistoryFixtures();
   workspaceGoals.push(...extra);renderWorkspaceGoals();
   check('#1102: one page shows ten rows',rows().length===10);
   check('#1102: list uses creation time by default',sort.value==='created-desc'&&rows()[0].querySelector('time').dateTime.startsWith('2026-11-26')&&rows()[1].textContent.includes('AUTH-22'));
   sort.value='created-asc';sort.dispatchEvent(new Event('change'));
   check('#1102: creation date can be sorted oldest first',rows()[0].textContent.includes('Jira: AUTH-2 ·'));
   sort.value='created-desc';sort.dispatchEvent(new Event('change'));

   document.getElementById('workspace-goal-next').click();
   check('#1102: page two shows the remaining rows',rows().length===2);
   query('jira: auth-1102');
   check('#1102: Jira search resets the page',rows().length===1&&/AUTH-1102/.test(rows()[0].textContent));
   query('9876543210');
   check('#1102: Confluence number is visible and searchable',rows().length===1&&/Confluence: 9876543210/.test(rows()[0].textContent));
   query('no matching record');check('#1102: no results are explained',rows().length===0&&/검색/.test(list.textContent));
   query('');sort.value='jira-asc';sort.dispatchEvent(new Event('change'));
   const firstRef=row=>row.querySelector('.goal-history-refs').textContent.split(' · ')[0];
   check('#1102: Jira order is numeric',firstRef(rows()[0])==='Jira: AUTH-2'&&firstRef(rows()[1])==='Jira: AUTH-4');
   sort.value='confluence-desc';sort.dispatchEvent(new Event('change'));
   check('#1102: Confluence order is numeric',rows()[0].textContent.includes('Confluence: 9876543230'));
   sort.value='created-desc';sort.dispatchEvent(new Event('change'));workspaceGoals.splice(1,extra.length);renderWorkspaceGoals();
  }
 }
 const resultButton=document.querySelector('.goal-row-main');resultButton.click();
 check('list uses shared result popup',document.getElementById('goal-result-dialog').open);
 {const sections=[...document.querySelectorAll('#result-detail details.result-section')];check('result sections start collapsed',sections.length===3&&sections.every(d=>!d.open));sections[0].querySelector('summary').click();check('a result section expands on click',sections[0].open&&sections[0].querySelector('li').offsetHeight>0);sections[0].querySelector('summary').click();check('a result section collapses again',!sections[0].open);}
 document.getElementById('goal-result-dialog').close();
 check('result leaves list in place',document.getElementById('workspace-overview').classList.contains('is-open'));
 const trash=document.querySelector('.goal-trash'),row=trash.closest('.goal-list-row');
 check('trash separated from result/folder',!row.querySelector('.goal-row-actions').contains(trash)&&trash.parentElement.classList.contains('goal-row-tools')&&trash.previousElementSibling?.classList.contains('goal-row-actions'));
 trash.click();const deletion=document.getElementById('delete-goal-dialog');
 check('delete confirmation and safe focus',deletion.open&&document.activeElement.value==='cancel');
 await closeDialog(deletion,'cancel');check('cancel preserves goal',workspaceGoals.length===1);
 trash.click();await closeDialog(deletion,'delete');check('mock last-goal removal works',workspaceGoals.length===0);
 document.getElementById('overview-new-goal').click();
 check('new goal after empty',selectedGoalId==='draft');
 document.getElementById('goal-entry').value='A replacement Goal';
 document.querySelector('section.card[data-show="j e"] .btn.p').click();
 check('save new goal returns to roles',workspaceGoals.length===1&&i===1);
 const arrowPositions=[];
 for(let index=0;index<views.length;index++){
  if(document.getElementById('goal-result-dialog').open)document.getElementById('goal-result-dialog').close();
  i=index;show();
  arrowPositions.push(['prev','next'].map(id=>{const r=document.getElementById(id).getBoundingClientRect();return[r.x,r.y]}));
 }
 {const view=i,steps=[0,1,2,3,6,7];
  check('#1163 all six workflow tabs share compact heading spacing',steps.every(step=>{
   i=step;show();
   const goal=document.getElementById('preview-goal-info'),tabs=document.querySelector('.tabs');
   const header=[...document.querySelectorAll('.main>.card>.cardhead')].find(header=>header.offsetHeight);
   const title=header.querySelector('h2'),description=header.querySelector('.sub');
   return (goal.hidden||tabs.getBoundingClientRect().top-goal.getBoundingClientRect().bottom<=6)
    &&Number.parseFloat(getComputedStyle(header).paddingBottom)<=6
    &&description.getBoundingClientRect().top-title.getBoundingClientRect().bottom<=6;
  }));
  i=view;show();
 }
 check('preview arrows stable',arrowPositions.every(pos=>JSON.stringify(pos)===JSON.stringify(arrowPositions[0])));
 check('pager below image',getComputedStyle(document.querySelector('.pager')).position==='static');
 check('ellipsis labels retain title', [...document.querySelectorAll('.tab-label')].every(el=>getComputedStyle(el).textOverflow==='ellipsis'&&el.title.endsWith(el.textContent)));
 check('phase groups share distinct backgrounds',new Set([...document.querySelectorAll('.step-group')].map(group=>getComputedStyle(group).backgroundColor)).size===3&&[...document.querySelectorAll('.step-group')].map(group=>group.querySelectorAll('.tab').length).join('/')==='3/2/1');
 check('phase group icons retain names',[...document.querySelectorAll('.tabs-group-name')].map(el=>el.getAttribute('aria-label')).join('/')==='준비/실행/마무리');
 check('enabled buttons use pointer',[...document.querySelectorAll('button:not(:disabled):not(.workspace-home):not(.is-busy)')].every(button=>getComputedStyle(button).cursor==='pointer'));
 check('agent trash uses shared SVG',[...document.querySelectorAll('.agent-remove')].every(button=>button.querySelector('svg path').getAttribute('d')==='M3 6h18M9 6V4h6v2M5 6l1 14h12l1-14M10 10v6M14 10v6'));
 check('agent brands replace card initials',document.querySelectorAll('.agent .status-icon .agent-brand-logo').length===2);
 check('agent trash balances tools',[...document.querySelectorAll('.agent-remove svg')].every(svg=>getComputedStyle(svg).width==='13px'));
 check('inspector title is not a tab',getComputedStyle(document.querySelector('#task-inspector-title')).borderTopWidth==='0px'&&getComputedStyle(document.querySelector('#task-inspector-title')).backgroundColor==='rgba(0, 0, 0, 0)');
 check('evidence summary has no KPI tiles',[...document.querySelectorAll('.result-stats>div')].every(item=>getComputedStyle(item).backgroundColor==='rgba(0, 0, 0, 0)'&&getComputedStyle(item.querySelector('strong')).fontSize==='16px'));
 check('goal counts stay synchronized',[...document.querySelectorAll('[data-goal-count]')].every(badge=>badge.textContent===String(workspaceGoals.length)));
 check('goal list looks like a button',getComputedStyle(document.getElementById('goal-picker')).borderTopWidth==='1px');
 check('briefing icon beside goal list',document.getElementById('goal-picker').nextElementSibling.id==='team-brief-button'&&!!document.querySelector('#team-brief-button svg'));
 check('tab captions left aligned',[...document.querySelectorAll('.tabs .tab-label,.ttabs>button,.rail-tabs button')].every(tab=>getComputedStyle(tab).textAlign==='left'));
 check('card actions have leading icons',[...document.querySelectorAll('.main>.card button')].filter(button=>!button.closest('.ttabs')&&!button.classList.contains('file-diff-toggle')&&!button.querySelector('svg')).every(button=>!!button.dataset.actionIcon));
 i=3;show();check('task rows show progress tags',[...document.querySelectorAll('.outline-state-badge')].map(tag=>tag.textContent).join('/')==='실행 중/대기/완료');
 {const rect=el=>el.getBoundingClientRect(),status=document.querySelector('.status'),view=i;
  selectedOutlineTask=0;show();
  const activity=document.getElementById('preview-task-activity'),notice=document.getElementById('preview-live-write');
  check('#1163 footer shows full tool and ownership text',
   !!activity&&!!notice&&!activity.parentElement.hidden&&!notice.parentElement.hidden&&activity.closest('.status')===status
   &&activity.title===activity.textContent&&notice.title===notice.textContent&&notice.title.includes('tests/auth/'));
  if(notice){
   check('#1163 footer stays single-line beside the connection',rect(status).height===30
    &&getComputedStyle(notice).textOverflow==='ellipsis'&&rect(notice).left>rect(status.querySelector('.status-connection')).right);
   i=6;show();
   check('#1163 verification keeps applicable guidance in the same footer',!notice.parentElement.hidden&&activity.parentElement.hidden);
   i=view;show();
   document.getElementById('preview-live-write-dismiss').click();
   document.querySelector('[data-task-index="1"]').click();
   check('#1163 dismiss hides only guidance and pending task status remains',notice.parentElement.hidden&&activity.textContent.includes('대기'));
   i=7;show();check('#1163 transient messages clear after the run',notice.parentElement.hidden&&activity.parentElement.hidden);
   i=view;selectedOutlineTask=0;show();
  }
 }
 check('tasks look selectable',document.querySelectorAll('.outline-task .outline-open-icon').length===3);
 check('task avatars stay compact beside tags',[...document.querySelectorAll('.outline-agent')].every(icon=>getComputedStyle(icon).width==='28px')&&document.querySelectorAll('.outline-agent .agent-brand-logo').length===2);
 i=5;show();const blockedTag=document.querySelectorAll('.outline-state-badge')[2],tone=document.createElement('span');tone.style.cssText='color:var(--err);background:var(--err-bg)';document.body.append(tone);check('blocked task keeps red semantic tag',blockedTag.textContent==='막힘'&&getComputedStyle(blockedTag).color===getComputedStyle(tone).color&&getComputedStyle(blockedTag).backgroundColor===getComputedStyle(tone).backgroundColor);tone.remove();
 check('Goal list buttons share icon',[...document.querySelectorAll('.goal-list-button')].length===1&&document.querySelectorAll('.goal-list-button .goal-list-icon').length===1);
 {const view=i;i=0;show();const head=document.querySelector('.head'),section=document.querySelector('.workspace-goal-section');check('Workspace step shows Goal list and team briefing in the top bar',getComputedStyle(document.getElementById('goal-picker')).display!=='none'&&getComputedStyle(document.getElementById('team-brief-button')).display!=='none'&&head.contains(document.getElementById('goal-picker')));check('Workspace Goal section keeps only New Goal',section.querySelectorAll('.goal-section-actions button').length===1&&section.querySelector('#workspace-new-goal')&&!section.querySelector('.goal-list-button,.team-brief-button'));i=view;show();}
 {const saved=mcpServers.map(server=>({...server,secrets:server.secrets.map(pair=>[...pair]),tools:[...server.tools]})),delay=mcpDiscoverDelay;mcpDiscoverDelay=0;document.getElementById('mcp-open').click();
  check('MCP list opens from Settings',mcpDialog.open&&document.querySelectorAll('#mcp-servers .mcp-server').length===2&&mcpField('edit-view').hidden&&!mcpField('list-view').hidden);
  check('MCP settings has no manual binding form or duplicate tool list',!document.getElementById('mcp-jira')&&!document.getElementById('mcp-confluence')&&!document.getElementById('mcp-tools')&&mcpServers[0].tools.length>0);
  mcpField('add').click();check('MCP add form keeps raw JSON in Advanced',!mcpField('edit-view').hidden&&mcpField('list-view').hidden&&!mcpField('edit-view').querySelector('textarea'));
  mcpField('kind').value='local';mcpField('kind').dispatchEvent(new Event('change'));check('local MCP form asks for command and environment',mcpField('url-label').hidden&&!mcpField('command-label').hidden&&mcpField('secret-title').textContent==='환경 변수');
  mcpField('edit-cancel').click();mcpField('close').click();check('MCP dialog closes',!mcpDialog.open);mcpServers.splice(0,mcpServers.length,...saved);mcpDiscoverDelay=delay;}
 {const added=!workspaceGoals.some(item=>item.id==='rotation');if(added)workspaceGoals.push({id:'rotation',name:'리프레시 토큰 회전을 추가한다',slug:'refresh-token-rotation',state:'running',step:3,position:'Phase 1/2',summary:'',commit:'3f9a1c2'});const goal=workspaceGoals.find(item=>item.id==='rotation'),saved={state:goal.state,step:goal.step,position:goal.position,summary:goal.summary},view=i;goal.nextPhase={number:2,total:2};showGoalResult('rotation');
  const sections=[...document.querySelectorAll('#result-detail .result-section')];check('result sections show counts and explicit expand toggles',sections.length===3&&sections.every(section=>{const summary=section.querySelector('summary'),count=summary.querySelector('.result-section-count'),toggle=summary.querySelector('.result-section-toggle');return !section.open&&summary.getAttribute('aria-expanded')==='false'&&count.textContent.trim().endsWith(String(section.querySelectorAll('li').length))&&toggle.getAttribute('aria-label')==='펼치기'&&!toggle.textContent&&toggle.classList.contains('disclosure');}));
  const first=sections[0],summary=first.querySelector('summary');summary.click();await wait();check('result heading expands and updates accessible state',first.open&&summary.getAttribute('aria-expanded')==='true'&&summary.querySelector('.result-section-toggle').getAttribute('aria-label')==='접기'&&summary.querySelector('.result-section-toggle').classList.contains('open'));summary.click();await wait();check('result heading collapses and updates accessible state',!first.open&&summary.getAttribute('aria-expanded')==='false'&&summary.querySelector('.result-section-toggle').getAttribute('aria-label')==='펼치기');
  const action=document.getElementById('result-to-workspace');check('a Phase with Phases left offers the next Phase plan',document.getElementById('goal-result-eyebrow').textContent==='Phase 1/2 완료'&&action.textContent.trim()==='다음 Phase 계획 (2/2)');
  action.click();check('the next Phase plan opens step 3',!document.getElementById('goal-result-dialog').open&&i===2&&!document.getElementById('workspace-overview').classList.contains('is-open'));
  delete goal.nextPhase;showGoalResult('rotation');check('the last Phase offers the Goal list',document.getElementById('goal-result-eyebrow').textContent==='목표 완료'&&action.textContent.trim()==='목표 목록으로');
  document.getElementById('goal-result-dialog').close();Object.assign(goal,saved);if(added)workspaceGoals.splice(workspaceGoals.indexOf(goal),1);i=view;show();}
 {selectRail('agents');await wait();const coord=document.querySelector('.agent.coordinator'),role=coord.querySelector('.fact.role'),css=getComputedStyle(document.documentElement);
  check('the coordinator tag leads its card in the role color with a role band',coord.querySelector('.work-facts').firstElementChild===role&&getComputedStyle(role).color!==getComputedStyle(coord.querySelector('.fact.info')).color&&getComputedStyle(coord).boxShadow.includes('inset')&&document.querySelectorAll('.fact.role').length===1);
  const tags=[...document.querySelectorAll('.agent .fact')];check('every tag has a thin border and 4px corners',tags.length>8&&tags.every(t=>{const c=getComputedStyle(t);return c.borderTopWidth==='1px'&&c.borderTopStyle==='solid'&&c.borderTopLeftRadius==='4px';}));
  check('tags never cover the card tools',[...document.querySelectorAll('#rail-agents-panel .agent')].every(card=>{const facts=[...card.querySelectorAll('.facts')].pop().getBoundingClientRect(),tools=card.querySelector('.tools').getBoundingClientRect(),box=card.getBoundingClientRect();return facts.bottom<=tools.top+0.5&&tools.bottom<=box.bottom+0.5;}));
  check('work states use their state colors, info tags stay neutral',getComputedStyle(document.querySelector('.tally-row.state-failed')).color!==getComputedStyle(document.querySelector('.tally-row.state-done')).color&&getComputedStyle(document.querySelector('.agent .fact.info')).color!==getComputedStyle(document.querySelector('.tally-row.state-running')).color);
  const models=document.querySelector('[data-sessions="claude"]').closest('.agent').querySelector('.fact.models'),list=models.querySelector('.model-list');
  check('the model list is hidden until the models tag is hovered or focused',getComputedStyle(list).display==='none');
  models.focus();models.dispatchEvent(new FocusEvent('focusin',{bubbles:true}));check('focusing the models tag lists its models, capped with a remainder line',getComputedStyle(list).display==='block'&&list.querySelectorAll('span:not(.model-default)').length===9&&[...list.querySelectorAll('.model-default')].map(e=>e.textContent).join()==='claude-opus-5-5,Effort high'&&list.querySelector('.more').textContent==='+4개 더'&&models.getAttribute('aria-describedby')===list.id);
  models.blur();models.dispatchEvent(new FocusEvent('focusout',{bubbles:true}));check('leaving the models tag closes the list',getComputedStyle(list).display==='none');}
 {const saved=JSON.parse(JSON.stringify(agentSessions));selectRail('agents');await wait();
  const button=document.querySelector('[data-sessions="claude"]');check('agent cards count their sessions',button.querySelector('.session-count').textContent==='3'&&[...button.querySelectorAll('.tally-row')].map(t=>t.textContent).join(',')==='실행 중1,실패1,완료1'&&document.querySelector('[data-sessions="custom-cli"] .session-count').textContent==='0');
  button.click();check('sessions open per agent with a state summary',sessionsDialog.open&&sessionsField('title').textContent==='Claude Code · 세션'&&document.querySelectorAll('#sessions-list .session-row').length===3&&sessionsField('summary').textContent.includes('실행 중 1'));
  const rows=[...document.querySelectorAll('#sessions-list .session-row')];check('each row shows state, task, Goal and times',rows[0].querySelector('.session-state.running')&&rows[0].textContent.includes('T1 토큰 회전 구현')&&rows[0].textContent.includes('시작 21:02')&&rows[2].querySelector('.session-state.stale'));
  check('running sessions stop, finished ones clean up',rows[0].querySelector('button').textContent==='중지'&&rows[1].querySelector('button').textContent==='정리'&&sessionsField('clean-finished').textContent==='끝난 세션 정리 (2)');
  rows[0].querySelector('button').click();check('stopping keeps the session as stopped',document.querySelector('#sessions-list .session-row .session-state').textContent==='중지됨'&&sessionsField('clean-finished').textContent==='끝난 세션 정리 (3)'&&!button.querySelector('.tally-row.state-running'));
  sessionsField('clean-finished').click();check('cleanup asks for confirmation first',!sessionsField('confirm').hidden&&document.querySelectorAll('#sessions-list .session-row').length===3);
  sessionsField('confirm-cancel').click();check('cancel keeps every session',sessionsField('confirm').hidden&&document.querySelectorAll('#sessions-list .session-row').length===3);
  sessionsField('clean-finished').click();sessionsField('confirm-ok').click();check('confirmed cleanup removes finished sessions and updates the card',document.querySelectorAll('#sessions-list .session-row').length===0&&button.querySelector('.session-count').textContent==='0'&&sessionsField('clean-finished').disabled);
  sessionsField('close').click();document.querySelector('[data-sessions="custom-cli"]').click();check('an agent without sessions shows an empty state',document.querySelector('#sessions-list .panel-note')?.textContent.includes('세션이 없습니다'));sessionsField('close').click();
  Object.keys(agentSessions).forEach(k=>agentSessions[k]=saved[k]);renderSessionButtons();check('sessions close',!sessionsDialog.open);}
 {const view=i;i=3;show();openWorkspace();const entry=document.querySelector('.goal-list-row .goal-tokens');check('#1169 token usage opens from the Goal list row',!!entry&&!entry.hidden&&entry.getAttribute('aria-label').endsWith('토큰 사용량')&&entry.textContent.trim()==='토큰'&&!!entry.querySelector('svg'));entry.click();const dialog=document.getElementById('token-usage-dialog'),agents=[...document.querySelectorAll('#token-usage-agents tr')].slice(1);check('#1169 token usage sums reported tasks by agent and by task',dialog.open&&document.getElementById('token-usage-total').textContent.includes('299,935')&&agents.length===3&&agents[0].textContent.includes('194,820')&&agents[2].textContent.includes('보고되지 않음')&&document.querySelectorAll('#token-usage-tasks tr').length===4);dialog.close();closeSidePanel('workspace-overview');i=view;show();}
 {const view=i;i=3;show();const toggle=document.getElementById('goal-title-toggle'),text=document.getElementById('goal-title-text');
  check('the task step shows the Goal folded with an Expand toggle',getComputedStyle(toggle).display!=='none'&&toggle.getAttribute('aria-label')==='펼치기'&&!toggle.textContent&&text.hidden&&getComputedStyle(document.getElementById('saved-goal-title')).whiteSpace==='nowrap');
  const head=toggle.closest('.head'),info=document.querySelector('.goal-info'),tabs=document.querySelector('.main>.tabs');
  const top=tabs.getBoundingClientRect().top;
  check('#1105: folded header seats status with Goal List and briefing',info.hidden&&!!head.querySelector('.pill[data-show="b"]')&&tabs.getBoundingClientRect().top-head.getBoundingClientRect().bottom<=6);
  toggle.click();check('Expand shows the whole Goal',!text.hidden&&text.textContent===(selectedGoal().description||selectedGoal().name)&&text.textContent.length>0&&toggle.getAttribute('aria-label')==='접기'&&toggle.classList.contains('open')&&toggle.getAttribute('aria-expanded')==='true');
  check('#1105: expanding restores Goal metadata and moves the stepper down',!info.hidden&&!!info.querySelector('.pill[data-show="b"]')&&tabs.getBoundingClientRect().top>top+24);
  toggle.click();check('Collapse folds it again',text.hidden&&toggle.getAttribute('aria-label')==='펼치기'&&!toggle.classList.contains('open'));
  const row=document.querySelector('.card[data-show="b"] .ev');
  check('#1105: activity reduces separator padding',row&&parseFloat(getComputedStyle(row).paddingTop)<=6&&parseFloat(getComputedStyle(row.querySelector('b')).marginBottom)<=1);
  openRawLogs();check('#1105: logs show Markdown and preserved line breaks',document.querySelector('#preview-stdout strong')&&document.querySelector('#preview-stdout br')&&document.querySelector('#preview-stdout pre').textContent.includes('이전 토큰'));
  document.querySelector('.card[data-show="b"] .ttabs button').click();
  i=0;show();check('the Workspace step has no Goal toggle',getComputedStyle(toggle).display==='none'&&getComputedStyle(text).display==='none');i=view;show();}
 {const view=i;i=7;show();showGoalResult('rotation');const files=document.querySelector('#result-detail .result-section');files.open=true;const row=files.querySelector('.file-diff-toggle'),pre=files.querySelector('.file-diff');
  check('changed file rows are buttons with a folded diff',!!row&&row.getAttribute('aria-expanded')==='false'&&pre.hidden&&row.textContent.length>0);
  row.click();check('a click unfolds that file\'s diff with added and removed lines',!pre.hidden&&pre.querySelector('.diff-line.hunk')&&pre.querySelector('.diff-line.add')&&row.getAttribute('aria-expanded')==='true'&&files.querySelectorAll('.file-diff:not([hidden])').length===1);
  row.click();check('a second click folds it again',pre.hidden&&row.getAttribute('aria-expanded')==='false');
  document.getElementById('goal-result-dialog').close();i=view;show();}
 {const view=i;i=2;show();const card=[...document.querySelectorAll('.main>.card')].find(el=>getComputedStyle(el).display!=='none');const button=[...card.querySelectorAll('.actions .btn')].find(b=>!b.disabled);
  const before=getComputedStyle(button).backgroundColor;button.click();const bar=getComputedStyle(button,'::after');
  check('a pressed step action shows a moving bar on its bottom edge',button.classList.contains('is-busy')&&button.getAttribute('aria-busy')==='true'&&bar.animationName==='ac-busy'&&bar.height==='3px'&&bar.bottom==='0px'&&bar.position==='absolute'&&getComputedStyle(button).cursor==='progress');
  check('the busy action keeps its own colors',getComputedStyle(button).backgroundColor===before&&!button.disabled);
  const cancel=document.getElementById('profile-edit-cancel');check('every work action can show the bar, openers and Cancel cannot',[...document.querySelectorAll('.btn')].filter(startsWork).length>=25&&!startsWork(cancel)&&!startsWork(document.getElementById('mcp-open')));
  await new Promise(resolve=>setTimeout(resolve,1300));check('the bar ends when the work finishes',!button.classList.contains('is-busy')&&!button.hasAttribute('aria-busy'));i=view;show();}
 check('duplicate menu commands are absent (#865–867)',!document.getElementById('submenu-agents')&&!document.getElementById('submenu-view')&&!document.getElementById('menu-workspace-settings')&&!!document.getElementById('profile-add')&&!!document.getElementById('sidebar-toggle')&&!!document.getElementById('right-panel-toggle'));

 for(const id of ['coordinator-chat-panel','settings-panel','workspace-overview']){openSidePanel(id);await wait();document.getElementById('side-panel-backdrop').click();await wait();check('#1038: a click outside '+id+' closes it',document.getElementById(id).hidden);}
 {openSidePanel('coordinator-chat-panel');await wait();const close=document.getElementById('chat-preview-close'),send=close.nextElementSibling;check('#1038: the coordinator chat has a bottom Close button beside Send',close.textContent==='닫기'&&send?.type==='submit'&&close.getBoundingClientRect().top>document.getElementById('chat-preview-input').getBoundingClientRect().bottom);close.click();await wait();check('#1038: the bottom Close button closes the chat',document.getElementById('coordinator-chat-panel').hidden);}
 {const t=document.getElementById('mock-verifier-timeout');check('#1033: Settings holds the tool check timeout as a 5-600 second field defaulting to 60',t&&t.type==='number'&&t.min==='5'&&t.max==='600'&&t.value==='60'&&t.closest('#settings-panel')&&document.getElementById('mock-verifier-timeout-note').textContent.includes('Git'));}
 {const previous=window.open;let opened;try{window.open=(url,target,features)=>{opened={url,target,features};return null;};document.getElementById('menu-report-bug').click();const bug=document.getElementById('bug-report-dialog');const files=[...bug.querySelectorAll('[data-bug-file]')];check('#1027: Report a bug first lists the log files to zip, version info always included',bug.open&&!opened&&files.length===4&&files[0].disabled&&files.every(f=>f.checked));await closeDialog(bug,'zip');check('Help opens a standard GitHub bug draft in the browser',opened?.url.startsWith('https://github.com/neodamul/AgentConductor/issues/new?body=')&&decodeURIComponent(opened.url).includes('## Steps to reproduce')&&opened.target==='_blank'&&opened.features==='noopener');check('#1027: the draft says to drag the zip from Downloads',!!opened&&decodeURIComponent(opened.url).includes('## Logs')&&decodeURIComponent(opened.url).includes('.zip from your Downloads folder'));opened=null;document.getElementById('menu-report-bug').click();await closeDialog(bug,'plain');check('#1027: reporting without logs leaves the Logs section out',opened&&!decodeURIComponent(opened.url).includes('## Logs'));}finally{window.open=previous;}}
 {const previous=window.open;let opened;try{window.open=(url,target,features)=>{opened={url,target,features};return null;};const items=[...document.querySelectorAll('#submenu-help > button')].map(b=>b.id);document.getElementById('menu-release-notes').click();check('#921: Release notes sits between Check for updates and Report a bug and opens the release page',items.indexOf('menu-release-notes')===items.indexOf('menu-update')+1&&items.indexOf('menu-report-bug')===items.indexOf('menu-release-notes')+1&&opened?.url.startsWith('https://github.com/neodamul/AgentConductor/releases/tag/v')&&opened.target==='_blank');}finally{window.open=previous;}}
 {show();const option=document.querySelector('.auto-merge-option'),singleHidden=option.hidden&&getComputedStyle(option).display==='none';workspaceGoals[0].nextPhase={number:2,total:2};showGoalResult('rotation');document.getElementById('result-to-workspace').click();const shown=!option.hidden&&getComputedStyle(option).display!=='none';check('#954: Merge automatically is hidden on a single-phase plan and shown when there is a next phase to re-plan',singleHidden&&shown);delete workspaceGoals[0].nextPhase;show();}
 {workspaceGoals[0].nextPhase={number:3,total:3,pending:true};showGoalResult('rotation');document.getElementById('result-to-workspace').click();const heading=document.getElementById('plan-heading').textContent,rows=[...document.querySelectorAll('#plan-rows .row')],approve=[...document.querySelectorAll('#plan-card .dir .btn')];check('#958: while Phase 3 is re-planned from Phase 2 the card says so and shows no previous-phase rows or approval',heading.includes('Phase 2 결과로 Phase 3')&&heading.includes('중')&&rows.length===1&&rows[0].classList.contains('plan-pending')&&approve.length>0&&approve.every(b=>b.disabled));delete workspaceGoals[0].nextPhase;show();}
 {i=2;show();const box=id=>document.getElementById(id).getBoundingClientRect(),tabs=document.querySelector('.tabs');
  previewReplan(4,5,false,true);
  const gaps=[tabs.getBoundingClientRect().top-box('preview-goal-info').bottom,box('plan-heading').top-box('plan-eyebrow').bottom,
   box('plan-sub').top-box('plan-heading').bottom,document.querySelector('.row.plan-pending').getBoundingClientRect().top-box('plan-sub').bottom];
  check('#1163 pending replan keeps all text with compact gaps',gaps.every((gap,index)=>gap>=0&&gap<=[6,6,6,12][index])
   &&document.getElementById('plan-heading').textContent.includes('Phase 3 결과로 Phase 4'));
  check('#1163 pending Phase has no stale task list',document.getElementById('outline-total').textContent.includes('Phase 4/5')
   &&getComputedStyle(document.querySelector('#rail-tasks-panel .phase-tree')).display==='none');
  show();
 }
 {const view=i;i=7;show();const rows=[...document.querySelectorAll('.files .file-diff-row')],first=rows[0],button=first?.querySelector('.file-diff-toggle'),pre=first?.querySelector('.file-diff');const counts=!!button?.querySelector('.add')&&!!button?.querySelector('.del');const closed=pre?.hidden;button?.click();const opened=!pre?.hidden&&button?.getAttribute('aria-expanded')==='true'&&!!pre?.querySelector('.diff-line.add')&&getComputedStyle(pre).display!=='none';button?.click();check('#957: Step 6 changed files keep +/- counts and unfold the file diff in place on click, folding again on a second click',rows.length===4&&counts&&closed&&opened&&pre.hidden);i=view;show();}
 {workspaceGoals[0].nextPhase={number:2,total:2};showGoalResult('rotation');document.getElementById('result-to-workspace').click();const rows=[...document.querySelectorAll('#plan-rows .row')];const tags=rows.map(r=>r.querySelector('.plan-change')?.dataset.change);const box=document.getElementById('auto-merge');const before=document.getElementById('plan-approve-note').textContent;box.click();const after=document.getElementById('plan-approve-note').textContent;check('#943: the next phase is re-planned from the merged result with changed/added/removed tasks and reasons, and Merge automatically keeps the blocking gates',document.getElementById('plan-heading').textContent.includes('다시 계획')&&tags.join()==='changed,added,removed'&&rows.every(r=>r.querySelector('.plan-change-reason')?.textContent.trim())&&box.checked&&before!==after&&after.includes('검증 실패')&&after.includes('도구 승인'));box.click();delete workspaceGoals[0].nextPhase;i=2;show();workspaceGoals[0].nextPhase={number:2,total:2,unchanged:true};showGoalResult('rotation');document.getElementById('result-to-workspace').click();check('#943: an unchanged re-plan skips the plan stop and starts the next phase',views[i][0]==='b'&&document.getElementById('run-meta').textContent.includes('변경이 없어 바로 시작'));delete workspaceGoals[0].nextPhase;i=2;show();check('#943: the first plan has no change tags',!document.querySelector('#plan-rows .plan-change')&&!document.getElementById('plan-heading').textContent.includes('다시'));}
 {const hint=document.getElementById('mcp-import-format'),advanced=document.getElementById('mcp-advanced');
  check('the JSON apply control explains that it saves editor contents and only uses OpenCode MCP servers',!!hint&&advanced.contains(hint)&&hint.previousElementSibling.querySelector('#mcp-import')&&hint.textContent.includes('입력란의 JSON을 저장합니다')&&hint.textContent.includes('OpenCode 설정에서는 "mcp" 아래의 서버만 적용합니다')&&document.getElementById('mcp-import').textContent.trim()==='JSON 적용(저장)'&&document.getElementById('mcp-json').getAttribute('aria-describedby')==='mcp-import-format');}
 {const hint=document.getElementById('mcp-secret-hint');check('#887: the server form says API tokens must be registered as environment variables',!!hint&&document.getElementById('mcp-edit-view').contains(hint)&&hint.textContent.includes('API 토큰')&&hint.textContent.includes('{env:VARIABLE}')&&hint.previousElementSibling.id==='mcp-secrets');}
 // #890: approved states for the 0.2.5 fixes must be reachable, not only described.
 {i=2;show();enablePhaseHistory();document.querySelector('[data-history-task]').click();
 check('#880: selecting an earlier Phase opens its read-only task',!document.getElementById('history-detail').hidden&&document.getElementById('history-detail').textContent.includes('리프레시 토큰')&&!document.getElementById('history-detail').querySelector('input,textarea'));
 document.querySelector('[data-history-task]').click();check('#880: reselecting the same history keeps it open',!document.getElementById('history-detail').hidden);
 document.querySelector('[data-current-history-task]').click();check('#880: current Phase restores the editable plan',document.getElementById('history-phase').hidden);}
 {i=3;show();openRawLogs();const log=document.getElementById('preview-stdout');check('#879: raw logs retain multiline text and metadata',log.textContent.includes('리프레시 토큰\n이전 토큰 무효화')&&log.textContent.includes('session_id')&&getComputedStyle(log).whiteSpace==='pre-wrap');document.querySelector('.card[data-show="b"] .ttabs button').click();}
 {openMessengerPreview();messengerPreviewState('saving');check('#881: pending save keeps the form open and disabled',messengerPreview.open&&document.getElementById('messenger-preview-save').disabled);messengerPreviewState('error');check('#881: failed save retains draft and inline error',messengerPreview.open&&!document.getElementById('messenger-preview-save').disabled&&!document.getElementById('messenger-preview-error').hidden&&getComputedStyle(document.getElementById('messenger-preview-error')).position==='static');messengerPreview.close();}
 {const view=i;const kinds=new Map();for(const v of [0,3,6]){i=v;show();for(const t of document.querySelectorAll('.pill,.outline-state-badge,.plan-tag'))if(t.getClientRects().length)kinds.set(t.className.split(' ')[0]+':'+(t.dataset.state||t.className),t);}
  openSessions('claude');for(const t of document.querySelectorAll('#sessions-list .session-state'))kinds.set('session:'+t.className,t);
  const tags=[...kinds.values()];check('#892: every status tag has a thin border and 4px corners',tags.length>=6&&tags.every(t=>{const c=getComputedStyle(t);return c.borderTopWidth==='1px'&&c.borderTopStyle==='solid'&&c.borderTopLeftRadius==='4px';}));
  const run=document.querySelector('#sessions-list .session-state.running'),fact=document.querySelector('.tally-row.state-running');check('#892: running uses the same info color everywhere',!!run&&!!fact&&getComputedStyle(run).color===getComputedStyle(fact).color);
  sessionsField('close').click();i=view;show();}
 {const input=document.getElementById('goal-entry'),before=input.value;i=0;show();input.value='😀 [Jira:EMM-51214] [Confluence:2571110463]';input.dispatchEvent(new Event('input'));const tags=[...document.querySelectorAll('#reference-goal-tags mark')];check('#898: bracketed source tags keep their exact text and visible background',tags.length===2&&tags[0].textContent==='[Jira:EMM-51214]'&&getComputedStyle(input).backgroundColor==='rgba(0, 0, 0, 0)'&&getComputedStyle(tags[0]).backgroundColor!=='rgba(0, 0, 0, 0)');input.value=before;input.dispatchEvent(new Event('input'));}
 {i=0;show();const goalInput=document.getElementById('goal-entry'),goalBefore=goalInput.value;goalInput.value='[Jira:EMM-52599] [Confluence:53553565] [Jira:EMM-52611]';goalInput.dispatchEvent(new Event('input'));document.getElementById('workspace-preview-documents').click();const d=document.getElementById('source-review'),cards=[...d.querySelectorAll('.source-doc')];
  check('#903: preview opens with the guide and one card per reference',d.open&&document.getElementById('source-guide').open&&cards.length===3&&document.getElementById('source-retry').hidden);
  check('#903: the running card shows its step and live log',cards[1].classList.contains('running')&&cards[1].querySelector('.source-step.current').textContent==='원문 조회'&&cards[1].querySelector('.source-log').textContent.includes('제한 300초'));
  check('#903: the Goal status names the running document',document.getElementById('source-status').textContent.includes('confluence:53553565'));
  document.getElementById('source-guide').querySelector('summary').click();renderSourceReview('running');check('#916: manual collapse survives progress refresh',!document.getElementById('source-guide').open);document.getElementById('source-guide').querySelector('summary').click();
  openSourceReview('review');check('#916: manual expansion survives completion',document.getElementById('source-guide').open);const done=[...d.querySelectorAll('.source-doc')];
  check('#903: review cards carry summaries and the failed step',done[0].querySelector('.source-summary')&&done[2].querySelector('.source-step.failed')&&done[2].querySelector('.source-error')&&!document.getElementById('source-retry').hidden&&document.getElementById('source-apply').disabled);
  document.getElementById('source-close').click();check('#903: Close leaves the lookup running',!d.open);goalInput.value=goalBefore;goalInput.dispatchEvent(new Event('input'));}
 {i=0;show();const input=document.getElementById('goal-entry'),before=input.value;input.value='Implement [Jira:AC-1]';input.dispatchEvent(new Event('input'));document.getElementById('workspace-save-only').click();check('#905: plain Save stays on Workspace and guides source preview',i===0&&!document.getElementById('workspace-source-reminder').hidden);input.value='';input.dispatchEvent(new Event('input'));check('#906: an empty Goal has the error border',input.getAttribute('aria-invalid')==='true');input.value=before;input.dispatchEvent(new Event('input'));check('#906: correcting the Goal clears its invalid state',input.getAttribute('aria-invalid')==='false');document.getElementById('workspace-source-reminder').hidden=true;}
 {i=0;show();const input=document.getElementById('goal-entry'),before=input.value,set=v=>{input.value=v;input.dispatchEvent(new Event('input'));},status=document.getElementById('source-status');
  set('[Jira:A-1] [Jira:A-2] [Confluence:3] [Confluence:4]');check('#907: four references show the count and allow adding',status.textContent==='참조 4/5'&&!document.getElementById('source-reference').disabled&&!document.getElementById('workspace-preview-documents').disabled);
  set('[Jira:A-1] [Jira:A-2] [Confluence:3] [Confluence:4] [Jira:A-1] [Jira:A-5]');check('#907: five distinct references stop adding but still preview',status.textContent==='참조 5/5'&&document.getElementById('source-reference').disabled&&!document.getElementById('workspace-preview-documents').disabled);
  set('[Jira:A-1] [Jira:A-2] [Confluence:3] [Confluence:4] [Jira:A-5] [Jira:A-6]');check('#907: a sixth reference blocks preview with an inline error',status.classList.contains('over')&&status.textContent.includes('5개까지')&&document.getElementById('workspace-preview-documents').disabled&&getComputedStyle(status).color!==getComputedStyle(document.getElementById('goal-entry')).color);
  set(before);check('#907: removing references restores the controls',!document.getElementById('source-reference').disabled&&status.textContent==='');document.getElementById('workspace-preview-documents').disabled=false;}
 check('no script errors',!document.documentElement.dataset.designError);
 document.documentElement.dataset.interactionResult=JSON.stringify({theme:initialTheme,width:innerWidth,checks});
})().catch(error=>document.documentElement.dataset.designError=error.message);
