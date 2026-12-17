// GitHub #273: a simulator of the native bridge for checking what the operator sees at each step.
// Assembles the page the way src/ui/setup/document.rs does (without the CSP) and puts the
// scenario-driven fake bridge of sim.js in front of it. Usage:
//   node tests/ui_sim/build.cjs . <dir>/index.html && python3 -m http.server -d <dir> 8765
// then open http://127.0.0.1:8765/index.html, change SIM.home / SIM.room (or PRESET(...)) from the
// console and read the screen with PROBE() / ROOM().
const fs = require('fs'), path = require('path');
const [repo, out] = process.argv.slice(2), ui = f => fs.readFileSync(path.join(repo, 'src/ui', f), 'utf8');
const i18n = 'const AC_MESSAGES={en:' + ui('messages/en.json') + ',ko:' + ui('messages/ko.json') + '};\n' + ui('i18n.js') + '\n' + ui('placeholder_suggestion.js') + '\n' + ui('goal_readonly.js') + '\n' + ui('markdown.js');
const brands = [['claude','claude-code-color.svg'],['codex','codex-color.svg'],['opencode','opencode.svg']].map(([id,file])=>'<template id="ac-brand-'+id+'">'+fs.readFileSync(path.join(repo,'third_party/lobe-icons',file),'utf8')+'</template>').join('');
const home = brands + ui('startup.html') + ui('mcp.html') + ui('chat.html') + ui('optimize.html') + ui('about.html');
const style = [ui('room.css'), ui('markdown.css'), ui('startup.css'), ui('agent_sessions.css'), ui('room_layout.css'), ui('forms.css'), ui('mcp.css'), ui('chat.css'), ui('optimize.css'),ui('anchored_select.css'),ui('role_choices.css'),ui('about.css'),ui('titlebar.css'), ui('run_screen.css'), ui('run_cards.css'), ui('room_timeline.css'), ui('plan_review.css'), ui('modal.css')].join('\n');
const script = [ui('dialog_focus.js'), ui('modal.js'), ui('app_menu.js'), ui('overflow_tooltip.js'), i18n,ui('role_choices.js'), 'window.startRoom=function(){ ' + ui('room_activity.js') + ui('room_timeline.js') + ui('room_result.js') + ui('room_rail.js') + ui('room_review.js') + ui('room_verify.js') + ui('room_recovery.js') + ui('room_transfer.js') + ui('room_render.js') + ui('room.js') + ' };', ui('workspace_controls.js'),ui('mcp.js'), ui('chat.js'), ui('optimize.js'), ui('result_view.js'), ui('goal_rows.js'), ui('action_icons.js'), ui('stepper.js'), ui('rail.js'),ui('plan_review.js'), ui('agent_status.js'), ui('quota_ring.js'), ui('status_repository.js'), ui('brand_avatar.js'), ui('team_briefing.js'), ui('agent_sessions.js'), ui('about.js'), ui('manual.js'), ui('update_ui.js'), ui('startup_settings.js'),ui('model_catalog_editor.js'), ui('startup.js'),ui('anchored_select.js')].join('\n');
const sim = fs.readFileSync(path.join(__dirname, 'sim.js'), 'utf8');
const page = ui('room.html').replace('<html lang="en">', '<html lang="ko" data-theme="light">')
  .replace('<link rel="stylesheet" href="/ui.css"><script src="/ui.js" defer></script>', '<style>' + style + '</style>')
  .replace('<body>', '<body><section id="startup-screen">' + home + '</section><section id="run-screen" hidden><button id="startup-home" class="small-button room-home"><span data-i18n="startup.workspace"></span></button>')
  .replace('</body>', '</section><script>' + sim + '</script><script>' + script + '</script></body>')
  .replace('{{APP_VERSION}}', 'sim');
fs.writeFileSync(out, page);
console.log('wrote', out, page.length);
