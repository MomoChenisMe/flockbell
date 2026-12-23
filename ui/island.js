// Draws what the app says (src-tauri/src/model.rs) and tells it what was clicked. The window never has the keyboard, so
// no mouse moves arrive here by themselves: the app says when the pointer comes and where it is.
const {invoke} = window.__TAURI__.core, {listen} = window.__TAURI__.event;
const LIST = 430, TOAST = 370, EAR = 46, TOAST_MS = 6000;
const LOOK_MS = 1000; // a pointer that only passes over the notch has not read the list
const $ = (id) => document.getElementById(id);
const [island, wrap, panel] = [$('island'), $('wrap'), $('panel')];
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;'}[c]));

let W = WORDS.en, notch = null, view = {rows: [], sources: []}, herdr = false, sound = true;
let inside = false, came = 0, rested = false, toast = null, toastTimer = 0, tab = localStorage.getItem('tab') ?? 'all', hot = null;
const said = new Map(); // `key:button` -> what became of a press, for a moment

const age = (since) => {
	if (!since) return '';
	const s = Math.max(0, (Date.now() - since) / 1000);
	return s < 60 ? W.now : s < 3600 ? W.min(Math.floor(s / 60)) : s < 86400 ? W.hour(Math.floor(s / 3600)) : W.day(Math.floor(s / 86400));
};
const sourceOf = (row) => view.sources.find((s) => s.id === row.source) ?? {name: row.source, color: '#9a9aa2'};
const dial = (p) => (p == null ? '<span class="dial"><i class="spin"></i></span>' : `<span class="dial"><i style="--p:${p}"></i>${p < 100 ? `<b>${p}</b>` : ''}</span>`);
const dot = (state, n) => `<i class="dot ${state}"></i>${n}`;

function rowHtml(r) {
	const s = sourceOf(r), seen = r.seen ? ' seen' : '';
	const meta = r.state === 'work' && r.progress != null ? `${r.progress}%` : r.state === 'work' || resting(r) ? age(r.since_ms) : W[r.state];
	const rest = [r.address, r.folder, r.detail ?? (r.state === 'ask' ? W[r.kind] : '')].filter(Boolean).map(esc).join(' · ');
	const free = !r.address || r.state === 'done' || r.state === 'idle';
	const acts = r.actions.map((label, i) => { const what = said.get(`${r.key}:${i}`); return what ? `<button class="sent">${esc(what)}</button>` : free ? `<button data-act="${i}">${esc(label)}</button>` : ''; }).join('');
	return `<div class="row" data-key="${esc(r.key)}"${r.link || (r.address && herdr) ? ' data-open' : ''}><i class="dot ${r.state}${seen}"></i><span class="name">${esc(r.title)}</span><span class="meta ${r.state}${seen}">${esc(meta)}</span>`
		+ `<span class="sub" style="--s:${s.color}"><span class="from"><i class="tag"></i>${esc(s.name)}</span>${rest ? `<span class="rest">· ${rest}</span>` : ''}</span>`
		+ `${r.state === 'work' && r.progress != null ? `<span class="bar" style="--p:${r.progress}"><i></i></span>` : ''}${acts ? `<span class="acts">${acts}</span>` : ''}</div>`;
}

/** Done and looked at: it needs nobody any more. An agent then rests with the idle ones, a finished job is over. */
const over = (r) => r.state === 'done' && r.seen;
const resting = (r) => r.state === 'idle' || (over(r) && !!r.address);

const shown = () => view.sources.filter((s) => !s.hidden && view.rows.some((r) => r.source === s.id));
/** The source whose tab is open, null for all of them. */
const shownTab = () => (shown().length > 1 && shown().some((s) => s.id === tab) ? tab : null);

function listHtml() {
	const sources = shown(), at = shownTab() ?? 'all';
	const count = (rows) => { const ask = rows.filter((r) => r.state === 'ask' || r.state === 'fail').length, busy = rows.filter((r) => r.state !== 'idle' && !over(r)).length; return ask ? `<em class="ask">${ask}</em>` : busy ? `<em>${busy}</em>` : ''; };
	const one = (id, name, rows, color) => `<button data-tab="${esc(id)}" class="${id === at ? 'on' : ''}">${color ? `<i class="tag" style="--s:${color}"></i>` : ''}${esc(name)}${count(rows)}</button>`;
	const tabs = sources.length > 1 ? `<div class="tabs">${one('all', W.all, view.rows)}${sources.map((s) => one(s.id, s.name, view.rows.filter((r) => r.source === s.id), s.color)).join('')}</div>` : '';
	const rows = view.rows.filter((r) => at === 'all' || r.source === at);
	const groups = [[W.ask, (s) => s === 'ask' || s === 'fail'], [W.work, (s) => s === 'work'], [W.done, (s) => s === 'done']]
		.map(([label, of]) => [label, rows.filter((r) => of(r.state) && !over(r))]).filter(([, list]) => list.length);
	const rest = rows.filter(resting), most = at === 'all' ? 4 : Infinity; // a source's own tab has all of them
	return tabs + (groups.map(([label, list]) => `<div class="group">${label}<span>${list.length}</span></div>${list.slice(0, most).map(rowHtml).join('')}${list.length > most ? `<div class="more">${W.more(list.length - most)}</div>` : ''}`).join('') || `<div class="empty">${W.empty}</div>`)
		+ (rest.length ? `<button class="rests${rested ? ' on' : ''}" data-rest>${W.idle(rest.length)}</button>${rested ? rest.map(rowHtml).join('') : ''}` : '') + `<div class="opts"><button data-mute>${W.sound(sound)}</button></div>`;
}

function draw() {
	if (!notch) return; // another app's island is there
	const told = toast && view.rows.find((r) => r.key === toast);
	const open = inside || !!told, only = open ? shownTab() : null;
	const by = (state) => view.rows.filter((r) => r.state === state && (!only || r.source === only));
	const [ask, fail, work] = [by('ask'), by('fail'), by('work')], fresh = by('done').filter((r) => !r.seen);
	const agents = work.filter((r) => r.address); // a job without a terminal is the ring, not a number
	// beside the notch: what is most urgent on the left; a progress, or what runs meanwhile, on the right
	const top = told ? told.state : fail.length ? 'fail' : ask.length ? 'ask' : work.length ? 'work' : fresh.length ? 'done' : '';
	const n = {fail: fail.length + ask.length, ask: ask.length, work: agents.length, done: fresh.length}[top];
	const running = work.find((r) => r.progress != null) ?? work.find((r) => !r.address);
	const ring = running ? dial(running.progress) : '', waits = fail.length + ask.length;
	const right = ring || (waits && agents.length ? `${agents.length}<i class="dot work"></i>` : '');
	const ears = !open && !!top, list = open && !told;
	$('left').innerHTML = list ? '<span class="brand">flockbell</span>' : n ? dot(top, n) : '';
	$('right').innerHTML = list ? [waits && dot(fail.length ? 'fail' : 'ask', waits), agents.length && dot('work', agents.length), ring].filter(Boolean).join('&nbsp;&nbsp;') : right;

	const html = told ? `<div class="toast">${rowHtml(told)}</div>` : open ? listHtml() : panel.dataset.html ?? '';
	if (panel.dataset.html !== html) { const was = panel.scrollTop; panel.innerHTML = html; panel.dataset.html = html; panel.scrollTop = was; hot = null; point(); }

	document.body.classList.toggle('drawn', !notch.real);
	island.classList.toggle('open', open); island.classList.toggle('ears', ears);
	wrap.classList.toggle('wide', open || ears); wrap.classList.toggle('ears', ears);
	for (const s of ['ask', 'fail', 'work', 'done']) for (const el of [island, wrap]) el.classList.toggle(`s-${s}`, s === top);
	const {w: nw, h: nh} = notch;
	document.documentElement.style.setProperty('--nw', `${nw}px`); document.documentElement.style.setProperty('--nh', `${nh}px`);
	const width = open ? (told ? TOAST : LIST) : nw, ear = ears ? EAR : 0;
	if (open) panel.style.width = `${width}px`; // its own width, not the island's while that still grows: the height is measured now
	const height = open ? nh + panel.offsetHeight : nh;
	for (const el of [island, wrap]) { el.style.setProperty('--w', `${width}px`); el.style.setProperty('--ear', `${ear}px`); }
	island.style.setProperty('--h', `${height}px`);
	const now = [open, open || ears || notch.real ? width + 2 * ear : 0, height];
	if (String(now) !== draw.told) { draw.told = String(now); invoke('drawn', {open: now[0], w: now[1], h: now[2]}); }
}

function hover(on) {
	if (inside === on) return;
	inside = on;
	if (on) { came = Date.now(); toast = null; clearTimeout(toastTimer); } else { hot?.classList.remove('hot'); hot = null; spot = null; rested = false; }
	draw();
	if (!on && Date.now() - came >= LOOK_MS) invoke('look', {source: shownTab()}); // what was in the list has been seen; it changes when the list is closed, not under the pointer
}

const PRESS = '[data-act], [data-tab], [data-mute], [data-rest], .row[data-open]';
let spot = null;
function point() {
	const el = spot ? document.elementFromPoint(...spot)?.closest?.(PRESS) ?? null : null;
	if (el === hot) return;
	hot?.classList.remove('hot'); hot = el; hot?.classList.add('hot');
}

document.addEventListener('click', (e) => {
	const el = e.target.closest?.(PRESS);
	if (!el) return;
	if ('mute' in el.dataset) return invoke('mute');
	if ('rest' in el.dataset) { rested = !rested; return draw(); }
	if (el.dataset.tab) { tab = el.dataset.tab; localStorage.setItem('tab', tab); return draw(); }
	const key = el.closest('.row').dataset.key, button = el.dataset.act == null ? null : Number(el.dataset.act);
	const say = (what) => { if (button == null) return; said.set(`${key}:${button}`, what); draw(); setTimeout(() => { said.delete(`${key}:${button}`); draw(); }, 4000); };
	say(W.sent);
	invoke('act', {key, button}).catch((why) => { console.error(why); say(W.failed); });
	if (button == null) { toast = null; draw(); }
});

listen('view', (e) => { view = e.payload; draw(); });
listen('notch', (e) => { notch = e.payload; draw(); });
listen('sound', (e) => { sound = e.payload; draw(); });
listen('hover', (e) => hover(e.payload));
listen('pointer', (e) => { spot = e.payload; point(); });
listen('toast', (e) => {
	if (inside) return; // the list is open and already shows it
	toast = e.payload; clearTimeout(toastTimer); toastTimer = setTimeout(() => { toast = null; draw(); }, TOAST_MS); draw();
});
setInterval(draw, 30000); // the ages
invoke('ready').then((r) => { W = r.chinese ? WORDS.zh : WORDS.en; ({notch, view, herdr, sound} = r); document.documentElement.lang = r.chinese ? 'zh-Hant' : 'en'; draw(); });
