// The page's words, in the language the app says macOS is in.
const WORDS = {
	zh: {
		ask: '等你', fail: '出錯了', work: '執行中', done: '做完了', all: '全部',
		permission: '要你同意', question: '在問你', auth: '要登入',
		idle: (n) => `閒著的 agent ${n} 個`, empty: '現在沒有在跑或等你的 agent。', more: (n) => `還有 ${n} 個`, sound: (on) => `音效 ${on ? '開' : '關'}`,
		now: '剛剛', min: (n) => `${n} 分`, hour: (n) => `${n} 時`, day: (n) => `${n} 天`,
		sent: '已送出', failed: '沒有成功',
	},
	en: {
		ask: 'Needs you', fail: 'Error', work: 'Working', done: 'Done', all: 'All',
		permission: 'asks for permission', question: 'has a question', auth: 'needs a sign-in',
		idle: (n) => `${n} idle ${n === 1 ? 'agent' : 'agents'}`, empty: 'No agent is working or waiting for you.', more: (n) => `${n} more`, sound: (on) => `Sounds ${on ? 'on' : 'off'}`,
		now: 'now', min: (n) => `${n}m`, hour: (n) => `${n}h`, day: (n) => `${n}d`,
		sent: 'Sent', failed: 'That did not work',
	},
};
