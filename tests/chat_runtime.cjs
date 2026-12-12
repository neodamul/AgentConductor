// GitHub #115 / #185: the chat panel restores the stored conversation, sends the question, shows the answer once, keeps typed input and reports failures.
const fs = require('node:fs'), vm = require('node:vm'), assert = require('node:assert/strict');
const source = fs.readFileSync('src/ui/chat.js', 'utf8');
const node = () => ({ children: [], hidden: false, disabled: false, value: '', textContent: '', className: '', scrollTop: 0, scrollHeight: 0, attrs: {}, handlers: {},
  append(...n) { this.children.push(...n); }, replaceChildren(...n) { this.children = n; }, setAttribute(k, v) { this.attrs[k] = v; },
  addEventListener(k, f) { this.handlers[k] = f; }, focus() {} });
const make = () => {
  const els = {}; // Like startup.js, q(id) looks up the element with id start-<id>.
  for (const id of ['chat', 'chat-button', 'chat-close', 'chat-close-bottom', 'chat-new', 'chat-form', 'chat-input', 'chat-send', 'chat-log', 'chat-thread', 'chat-context', 'workspace-name']) els['start-' + id] = node();
  els['start-chat'].hidden = true;
  // Strict: a missing element throws, as null.onclick does in the page.
  return id => { if (!els['start-' + id]) throw new Error('no element start-' + id); return els['start-' + id]; };
};
const tick = () => new Promise(r => setTimeout(r, 0));
const context = vm.createContext({ document: { createElement: node, addEventListener() {} }, Date, acMessage: (id, v = {}) => id + (v.value1 ? ':' + v.value1 : ''), console });
const elapsed = fs.readFileSync('src/ui/i18n.js', 'utf8').split('\n').find(l => l.startsWith('const AC_ELAPSED='));
assert.ok(elapsed, 'AC_ELAPSED exists (GitHub #279)');
vm.runInContext(elapsed + source + ';this.chatUi=chatUi;', context);
// GitHub #1020: turns carry their time (`at`); compare the rest, and check the time separately.
const plain = v => JSON.parse(JSON.stringify(v, (k, x) => (k === 'at' ? undefined : x)));
const key = (q, init) => q('chat-input').handlers.keydown({ preventDefault() {}, isComposing: false, shiftKey: false, altKey: false, ...init });
(async () => {
  const calls = [], notices = []; let current = { revision: 'rev', chat_revision: 'chat-rev', job: { id: 'plan-1', kind: 'plan', state: 'running' }, chat_job: null, chat: null }, stored = [], reply = { id: 'job-1' }, historyDown = false;
  const q = make();
  const ui = context.chatUi({ q, request: async p => { calls.push(p); if (p.kind === 'chat_history') { if (historyDown) throw new Error('timed out'); return { turns: stored }; } if (p.kind === 'chat_reset') return { turns: [] }; if (reply instanceof Error) throw reply; return reply; }, state: () => current, notice: (m, e) => notices.push([m, e]) });
  stored = [{ role: 'operator', text: 'What was built?' }, { role: 'assistant', text: 'A ladder game.' }];
  ui.update(); await tick();
  assert.deepEqual(plain(ui.turns()), stored, 'the stored conversation is shown again');
  assert.equal(q('chat-log').children.length, 2);
  q('chat-button').onclick();
  assert.equal(q('chat').hidden, false, 'the button opens the panel');
  q('chat-input').value = 'How do I run it?\nthen test';
  key(q, { key: 'Enter', shiftKey: true }); await tick();
  assert.equal(calls.filter(c => c.kind === 'chat').length, 0, 'Shift+Enter only breaks the line');
  key(q, { key: 'Enter' }); await tick();
  assert.deepEqual(plain(calls.at(-1)), { kind: 'chat', revision: 'chat-rev', text: 'How do I run it?\nthen test' });
  assert.equal(q('chat-send').disabled, true, 'sending is blocked while the coordinator works');
  assert.equal(q('chat-input').value, '', 'the input is cleared');
  current = { revision: 'rev', chat_revision: 'chat-rev', chat_job: { id: 'job-1', kind: 'chat', state: 'completed' }, chat: { job: 'job-1', answer: 'Run:\n```\nnpm start\n```\nDone.' } };
  ui.update();
  assert.equal(ui.turns().length, 4);
  const answer = q('chat-log').children.at(-1).children[1].children; // GitHub #1020: [name line, bubble]
  assert.ok(answer.some(c => c.className === 'chat-code' && c.textContent === 'npm start'), 'code fences keep their layout');
  ui.update();
  assert.equal(ui.turns().length, 4, 'an answer is shown once');
  // A failed job becomes an error turn; the next question carries only its own text.
  reply = { id: 'job-2' }; q('chat-input').value = 'And tests?'; key(q, { key: 'Enter' }); await tick();
  current = { revision: 'rev', chat_revision: 'chat-rev', chat_job: { id: 'job-2', kind: 'chat', state: 'failed', error: 'no coordinator' }, chat: null };
  ui.update();
  assert.equal(ui.turns().at(-1).error, true);
  assert.ok(ui.turns().at(-1).text.includes('no coordinator'));
  // Up recalls earlier questions and Down returns to the draft.
  q('chat-input').value = ''; key(q, { key: 'ArrowUp' });
  assert.equal(q('chat-input').value, 'And tests?');
  key(q, { key: 'ArrowUp' });
  assert.equal(q('chat-input').value, 'How do I run it?\nthen test');
  key(q, { key: 'ArrowDown' }); key(q, { key: 'ArrowDown' });
  assert.equal(q('chat-input').value, '');
  // A refused request restores the typed text and reports the error.
  reply = new Error('another operation is running'); q('chat-input').value = 'Busy?'; key(q, { key: 'Enter' }); await tick();
  assert.equal(q('chat-input').value, 'Busy?');
  // GitHub #261: the refusal is part of the conversation, where the operator is looking, not only a toast.
  assert.deepEqual(plain(ui.turns().at(-1)), { role: 'assistant', error: true, text: 'another operation is running' });
  assert.equal(typeof ui.turns().at(-1).at, 'number', 'a new turn carries its time');
  assert.equal(notices.length, 0, 'no toast for a chat that is refused');
  // GitHub #197: a request that times out may still have started the job; the page asks the native side before rolling back.
  const savedHistory = stored; reply = new Error('timed out'); q('chat-input').value = 'Run the app';
  stored = [...savedHistory, { role: 'operator', text: 'Run the app' }];
  key(q, { key: 'Enter' }); await tick(); await tick();
  assert.equal(ui.turns().at(-1).text, 'Run the app', 'a question the native side accepted stays in the conversation');
  assert.equal(q('chat-input').value, '', 'and is not put back into the input');
  current = { revision: 'rev', chat_revision: 'chat-rev', chat_job: { id: 'job-7', kind: 'chat', state: 'running' }, chat: null };
  ui.update();
  assert.equal(q('chat-send').disabled, true, 'the running chat is followed after the timeout');
  current = { revision: 'rev', chat_revision: 'chat-rev', chat_job: { id: 'job-7', kind: 'chat', state: 'completed' }, chat: { job: 'job-7', answer: 'Started.' } };
  ui.update();
  assert.deepEqual(plain(ui.turns().at(-1)), { role: 'assistant', text: 'Started.' }, 'the late answer is shown');
  stored = savedHistory; current = { revision: 'rev', chat_revision: 'chat-rev', job: null, chat: null };
  reply = new Error('timed out'); q('chat-input').value = 'Never started'; key(q, { key: 'Enter' }); await tick(); await tick();
  assert.equal(q('chat-input').value, 'Never started', 'a question the native side never saw is restored');
  assert.ok(!ui.turns().some(t => t.text === 'Never started'));
  // GitHub #241: when the stored conversation cannot be read either, the outcome is unknown and nothing is rolled back.
  historyDown = true; reply = new Error('timed out'); q('chat-input').value = 'Slow one'; key(q, { key: 'Enter' }); await tick(); await tick();
  assert.equal(q('chat-input').value, '', 'an unconfirmed send is not put back into the input');
  assert.equal(ui.turns().at(-1).text, 'Slow one', 'and stays in the conversation as pending');
  assert.equal(q('chat-send').disabled, true, 'while sending stays blocked');
  historyDown = false; stored = [...savedHistory, { role: 'operator', text: 'Slow one' }];
  current = { revision: 'rev', chat_revision: 'chat-rev', chat_job: { id: 'job-8', kind: 'chat', state: 'running' }, chat: null };
  ui.update(); await tick();
  assert.equal(q('chat-input').value, '', 'the native side had accepted it: the input stays empty');
  assert.equal(q('chat-send').disabled, true, 'and its job is followed');
  current = { revision: 'rev', chat_revision: 'chat-rev', chat_job: { id: 'job-8', kind: 'chat', state: 'completed' }, chat: { job: 'job-8', answer: 'Late.' } };
  ui.update();
  assert.deepEqual(plain(ui.turns().at(-1)), { role: 'assistant', text: 'Late.' });
  assert.equal(ui.turns().filter(t => t.text === 'Slow one').length, 1, 'the message appears once');
  stored = savedHistory; current = { revision: 'rev', chat_revision: 'chat-rev', job: null, chat: null }; ui.reset(); ui.update(); await tick();
  historyDown = true; q('chat-input').value = 'Lost one'; key(q, { key: 'Enter' }); await tick(); await tick();
  assert.equal(q('chat-input').value, '');
  historyDown = false; ui.update(); await tick();
  assert.equal(q('chat-input').value, 'Lost one', 'the native side never saw it: the text returns once that is known');
  assert.ok(!ui.turns().some(t => t.text === 'Lost one'));
  assert.equal(ui.turns().at(-1).error, true);
  assert.equal(ui.turns().at(-1).text, 'timed out');
  assert.equal(q('chat-send').disabled, false);
  // A new conversation clears the screen and the stored history.
  q('chat-new').onclick(); await tick();
  assert.equal(calls.at(-1).kind, 'chat_reset');
  assert.equal(ui.turns().length, 0);
  q('chat-close').onclick();
  assert.equal(q('chat').hidden, true);
  // Reopening while the coordinator is still working picks the running chat up, then shows its answer.
  const q2 = make(); stored = [{ role: 'operator', text: 'Where are results?' }];
  current = { revision: 'rev', chat_revision: 'chat-rev', chat_job: { id: 'job-9', kind: 'chat', state: 'running', started_ms: Date.now() - 120000 }, chat: null };
  let staleText = '';
  const ui2 = context.chatUi({ q: q2, request: async p => (p.kind === 'chat_history' ? { turns: stored } : { id: 'x' }), state: () => current, notice() {}, stale: () => staleText });
  ui2.update(); await tick();
  assert.equal(q2('chat-send').disabled, true, 'a running chat is adopted');
  // GitHub #279: its time counts from the job's start, and the 1 s tick says when the app sends no new state.
  const working = () => q2('chat-log').children.at(-1).children[1].children[0].textContent; // the status label of the working bubble (GitHub #514)
  assert.match(working(), /2:0[0-1]$/, working());
  staleText = 'no new state for 9s'; ui2.tick();
  assert.match(working(), /2:0[0-1] · no new state for 9s$/, working());
  staleText = '';
  current = { revision: 'rev', chat_revision: 'chat-rev', chat_job: { id: 'job-9', kind: 'chat', state: 'completed' }, chat: { job: 'job-9', answer: '**In dist/.**', html: '<p><strong>In dist/.</strong></p>' } };
  ui2.update();
  assert.deepEqual(plain(ui2.turns().at(-1)), { role: 'assistant', text: '**In dist/.**', html: '<p><strong>In dist/.</strong></p>' });
  assert.equal(q2('chat-send').disabled, false);
  const liveBubble = q2('chat-log').children.at(-1).children[1];
  assert.match(liveBubble.className, /chat-markdown/);
  assert.equal(liveBubble.innerHTML, '<p><strong>In dist/.</strong></p>');
  stored = [{ role: 'assistant', text: '# Restored', html: '<h1>Restored</h1>' }];
  ui2.reset(); ui2.update(); await tick();
  const restored = q2('chat-log').children.at(-1).children[1];
  assert.equal(restored.innerHTML, '<h1>Restored</h1>');
  // Another workspace starts with its own conversation.
  stored = []; ui2.reset(); assert.equal(ui2.turns().length, 0);
  console.log('chat runtime ok');
})().catch(e => { console.error(e); process.exitCode = 1; });

const chatDocument = fs.readFileSync('src/ui/chat.html', 'utf8');
const inputMarkup = chatDocument.match(/<textarea\b[^>]*\bid="start-chat-input"[^>]*>/)?.[0];
const inputName = inputMarkup?.match(/data-i18n-aria-label="([^"]+)"/)?.[1];
assert.ok(inputName, 'coordinator chat input needs an accessible name');
for (const language of ['en', 'ko']) {
  const messages = JSON.parse(fs.readFileSync(`src/ui/messages/${language}.json`, 'utf8'));
  assert.ok(messages[inputName]?.trim(), `accessible name in ${language}`);
}
