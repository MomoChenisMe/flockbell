//! What the island shows, worked out from herdr-core's facts. No windows, no processes: everything here is tested as
//! plain data.
//!
//! Two things come in: the terminals of herdr-core (their status, labels and turn) and one document per app, named
//! `flockbell-<source>`, in which that app adds what a status cannot say (a progress, a button, a job without a
//! terminal). Out comes the `View`, and the `Notice`s for what just happened.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The label that names the app a terminal belongs to, the one with the address a click opens, and the one that says up
/// to which turn the user has looked.
pub const SOURCE: &str = "flockbell.source";
pub const OPEN: &str = "flockbell.open";
pub const SEEN: &str = "flockbell.seen";
/// An app's document is this followed by its source.
pub const DOC: &str = "flockbell-";

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Status {
    pub state: String,
    pub kind: Option<String>,
    pub progress: Option<f64>,
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub msg: String,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Terminal {
    pub address: String,
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub state: String,
    pub name: Option<String>,
    #[serde(default)]
    pub title: String,
    pub parent: Option<String>,
    pub status: Option<Status>,
    #[serde(default)]
    pub records: BTreeMap<String, Status>,
    pub status_ms: Option<u64>,
    #[serde(default)]
    pub turn: u64,
}

impl Terminal {
    /// The program's own status; before its first report, a part of it that is blocked (a trust question at the start).
    fn active(&self) -> Option<&Status> {
        self.status.as_ref().or_else(|| self.records.values().find(|s| s.state == "blocked"))
    }

    fn looked_at(&self, label: &str) -> bool {
        self.labels.get(label).and_then(|v| v.parse::<u64>().ok()).is_some_and(|turn| turn >= self.turn)
    }

    fn state(&self) -> Option<State> {
        Some(match self.active()?.state.as_str() {
            "blocked" => State::Ask,
            "error" => State::Fail,
            "working" => State::Work,
            // Herdr writes the turn the user saw in its own window; it calls such an agent idle, and so does the island
            "done" if !self.looked_at("herdr.seen") => State::Done,
            _ => State::Idle,
        })
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Ask,
    Fail,
    Work,
    Done,
    Idle,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Doc {
    pub name: Option<String>,
    pub color: Option<String>,
    #[serde(default)]
    pub items: Vec<Item>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Item {
    pub id: String,
    /// The terminal this adds to; without one the item is a row of its own.
    pub terminal: Option<String>,
    pub title: Option<String>,
    pub state: Option<State>,
    pub detail: Option<String>,
    pub progress: Option<f64>,
    pub open: Option<String>,
    pub since_ms: Option<u64>,
    /// Not shown after this moment, so a job of an app that crashed does not stay.
    pub until_ms: Option<u64>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Action {
    pub label: String,
    /// Text for the row's agent, or an address to open.
    pub send: Option<String>,
    pub open: Option<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub key: String,
    pub source: String,
    pub state: State,
    pub title: String,
    pub address: Option<String>,
    pub folder: Option<String>,
    pub kind: Option<String>,
    pub detail: Option<String>,
    pub progress: Option<f64>,
    pub since_ms: Option<u64>,
    pub seen: bool,
    pub actions: Vec<String>,
    /// It has an address of its own to open.
    pub link: bool,
    #[serde(skip)]
    pub open: Option<String>,
    #[serde(skip)]
    pub acts: Vec<Action>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub color: String,
    pub hidden: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct View {
    pub rows: Vec<Row>,
    pub sources: Vec<Source>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub key: String,
    pub state: State,
}

/// What an event asks for beyond the change it made.
#[derive(Debug, PartialEq)]
pub enum Need {
    Nothing,
    Draw,
    /// The terminals must be read again: one came, went or was replaced.
    Terminals,
    /// This source's document changed.
    Document(String),
}

#[derive(Default)]
pub struct Model {
    terminals: BTreeMap<String, Terminal>,
    docs: BTreeMap<String, Doc>,
    /// Sources that were ever seen: herdr-core cannot list documents, so they are asked for by name.
    pub known: BTreeSet<String>,
    pub hidden: BTreeSet<String>,
    /// Rows without a terminal the user has looked at (a terminal's is a label on it).
    seen: BTreeSet<String>,
    before: HashMap<String, State>,
}

/// A source is part of a document's name, so it takes the characters herdr-core allows there: 1-22 of a-z 0-9 - _.
pub fn is_source(s: &str) -> bool {
    (1..=22).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// `acme-studio` said as a name, until the app gives its own.
fn spoken(source: &str) -> String {
    match source {
        "herdr" => "Herdr".into(),
        "hc" => "hc".into(),
        _ => source
            .split(['-', '_'])
            .filter(|w| !w.is_empty())
            .map(|w| w[..1].to_uppercase() + &w[1..])
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// A colour for the source's tag: the app's own if it is a plain #rrggbb, otherwise always the same one for that name.
fn color(source: &str, wanted: Option<&str>) -> String {
    if let Some(c) = wanted.filter(|c| c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())) {
        return c.to_lowercase();
    }
    const COLORS: [&str; 6] = ["#5ac8b8", "#b79cff", "#ff9db0", "#8fc7ff", "#ffd27a", "#a8dd7e"];
    match source {
        "herdr" => "#d9d4c5".into(),
        "hc" => "#9a9aa2".into(),
        _ => COLORS[source.bytes().fold(7usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize)) % COLORS.len()].into(),
    }
}

/// Only an address with a scheme that hands over to an app: never a file or a script.
pub fn is_link(s: &str) -> bool {
    let Some((scheme, rest)) = s.split_once(':') else { return false };
    let named = scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c));
    named && rest.starts_with("//") && !["file", "javascript", "data"].contains(&scheme.to_lowercase().as_str()) && !s.chars().any(char::is_control)
}

/// A terminal's title without the spinner agents put in front of it.
fn plain(title: &str) -> &str {
    title.trim_start_matches(|c: char| c.is_whitespace() || c == '✳' || ('\u{2800}'..='\u{28ff}').contains(&c)).trim_end()
}

fn text(s: &str) -> Option<String> {
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

impl Model {
    pub fn new(known: BTreeSet<String>, hidden: BTreeSet<String>) -> Self {
        Model { known, hidden, ..Default::default() }
    }

    pub fn snapshot(&mut self, terminals: &Value) {
        let list: Vec<Terminal> = terminals.as_array().into_iter().flatten().filter_map(|t| serde_json::from_value(t.clone()).ok()).collect();
        self.terminals = list.into_iter().filter(|t| t.state != "finished").map(|t| (t.address.clone(), t)).collect();
        for t in self.terminals.values() {
            if let Some(s) = t.labels.get(SOURCE).filter(|s| is_source(s)) {
                self.known.insert(s.clone());
            }
        }
    }

    /// One event of `events.subscribe`.
    pub fn apply(&mut self, event: &Value) -> Need {
        let (kind, data) = (event["type"].as_str().unwrap_or(""), &event["data"]);
        if kind == "doc" {
            let source = data["name"].as_str().and_then(|n| n.strip_prefix(DOC)).filter(|s| is_source(s));
            return source.map_or(Need::Nothing, |s| {
                self.known.insert(s.into());
                Need::Document(s.into())
            });
        }
        if matches!(kind, "foreground" | "size" | "keep") {
            return Need::Nothing;
        }
        let Some(t) = event["terminal"].as_str().and_then(|a| self.terminals.get_mut(a)) else { return Need::Terminals };
        match kind {
            "status" => {
                t.status = serde_json::from_value(data["status"].clone()).ok();
                t.records = serde_json::from_value(data["records"].clone()).unwrap_or_default();
                t.status_ms = data["status_ms"].as_u64().or(t.status_ms);
                if let Some(turn) = data["turn"].as_u64() {
                    t.turn = turn;
                }
            }
            "turn" => match data["turn"].as_u64().or(data.as_u64()) {
                Some(turn) => t.turn = turn,
                None => return Need::Terminals,
            },
            "title" => match data["title"].as_str().or(data.as_str()) {
                Some(title) => t.title = title.into(),
                None => return Need::Terminals,
            },
            "labels" => {
                t.labels = serde_json::from_value(data["labels"].clone()).unwrap_or_default();
                if let Some(s) = t.labels.get(SOURCE).filter(|s| is_source(s)) {
                    // its document may have been written before anyone listened
                    if self.known.insert(s.clone()) {
                        return Need::Document(s.clone());
                    }
                }
            }
            _ => return Need::Terminals,
        }
        Need::Draw
    }

    /// A source's document as herdr-core has it now; null when it was taken away. False: it is not one we can read.
    pub fn document(&mut self, source: &str, value: &Value) -> bool {
        if value.is_null() {
            self.docs.remove(source);
            return true;
        }
        match serde_json::from_value::<Doc>(value.clone()) {
            Ok(doc) => {
                self.docs.insert(source.into(), doc);
                true
            }
            Err(_) => false,
        }
    }

    /// Which app a terminal came from: what it says itself, Herdr if Herdr arranged it, otherwise that of the agent that
    /// started it. What is left was started with hc by hand.
    fn source(&self, t: &Terminal) -> String {
        let mut at = t;
        for _ in 0..8 {
            if let Some(s) = at.labels.get(SOURCE).filter(|s| is_source(s)) {
                return s.clone();
            }
            if at.labels.contains_key("herdr.space") || at.labels.contains_key("herdr.tab") {
                return "herdr".into();
            }
            match at.parent.as_ref().and_then(|p| self.terminals.get(p)) {
                Some(parent) => at = parent,
                None => break,
            }
        }
        "hc".into()
    }

    pub fn view(&self, now_ms: u64) -> View {
        let mut rows: Vec<Row> = vec![];
        for t in self.terminals.values() {
            let (Some(status), Some(state)) = (t.active(), t.state()) else { continue }; // a shell, not an agent
            let title = t.name.as_deref().and_then(text).or_else(|| text(plain(&t.title))).or_else(|| text(&status.title)).or_else(|| text(&status.app));
            rows.push(Row {
                key: t.address.clone(),
                source: self.source(t),
                state,
                title: title.unwrap_or_else(|| t.address.clone()),
                address: Some(t.address.clone()),
                folder: t.cwd.trim_end_matches('/').rsplit('/').next().and_then(text),
                kind: status.kind.clone(),
                detail: text(&status.msg),
                progress: status.progress,
                since_ms: t.status_ms,
                seen: t.looked_at(SEEN),
                actions: vec![],
                link: false,
                open: t.labels.get(OPEN).filter(|o| is_link(o)).cloned(),
                acts: vec![],
            });
        }
        for (source, doc) in &self.docs {
            for item in doc.items.iter().filter(|i| i.until_ms.is_none_or(|until| until > now_ms)) {
                let at = item.terminal.as_ref().and_then(|a| rows.iter().position(|r| r.address.as_ref() == Some(a)));
                if item.terminal.is_some() && at.is_none() {
                    continue; // its agent is gone, and what was said about it with it
                }
                let i = at.unwrap_or_else(|| {
                    let key = format!("{source}/{}", item.id);
                    rows.push(Row {
                        seen: self.seen.contains(&key),
                        key,
                        source: source.clone(),
                        state: item.state.unwrap_or(State::Work),
                        title: item.id.clone(),
                        address: None,
                        folder: None,
                        kind: None,
                        detail: None,
                        progress: None,
                        since_ms: item.since_ms,
                        actions: vec![],
                        link: false,
                        open: None,
                        acts: vec![],
                    });
                    rows.len() - 1
                });
                let row = &mut rows[i];
                // an agent's state stays what herdr-core says: an app's document can be behind
                if let Some(title) = item.title.as_deref().and_then(text) {
                    row.title = title;
                }
                row.detail = item.detail.as_deref().and_then(text).or(row.detail.take());
                row.progress = item.progress.or(row.progress);
                row.open = item.open.clone().filter(|o| is_link(o)).or(row.open.take());
                row.acts = item.actions.iter().filter(|a| a.open.as_deref().is_some_and(is_link) || (a.send.is_some() && row.address.is_some())).take(2).cloned().collect();
                row.actions = row.acts.iter().map(|a| a.label.clone()).collect();
            }
        }
        for r in &mut rows {
            r.link = r.open.is_some();
            r.progress = r.progress.filter(|p| p.is_finite()).map(|p| p.clamp(0.0, 100.0).round());
        }
        let mut present: BTreeSet<String> = rows.iter().map(|r| r.source.clone()).collect();
        present.extend(self.hidden.iter().cloned());
        let sources = present
            .into_iter()
            .map(|id| {
                let doc = self.docs.get(&id);
                Source {
                    name: doc.and_then(|d| d.name.as_deref()).and_then(text).unwrap_or_else(|| spoken(&id)),
                    color: color(&id, doc.and_then(|d| d.color.as_deref())),
                    hidden: self.hidden.contains(&id),
                    id,
                }
            })
            .collect();
        rows.retain(|r| !self.hidden.contains(&r.source));
        // most urgent first; within a state what is new before what was looked at, then the longest wait
        rows.sort_by(|a, b| (a.state, a.seen, a.since_ms.unwrap_or(u64::MAX), &a.key).cmp(&(b.state, b.seen, b.since_ms.unwrap_or(u64::MAX), &b.key)));
        View { rows, sources }
    }

    /// What happened since the last call. `quiet`: only take note, for the state found at the start.
    pub fn notices(&mut self, view: &View, quiet: bool) -> Vec<Notice> {
        let mut out = vec![];
        let now: HashMap<String, State> = view.rows.iter().map(|r| (r.key.clone(), r.state)).collect();
        for r in &view.rows {
            let was = self.before.get(&r.key).copied();
            if r.address.is_none() && r.state != State::Done {
                self.seen.remove(&r.key);
            }
            let news = match r.state {
                State::Ask | State::Fail => was != Some(r.state),
                State::Done => was == Some(State::Work) || was == Some(State::Ask),
                _ => false,
            };
            if news && !quiet {
                out.push(Notice { key: r.key.clone(), state: r.state });
            }
        }
        self.before = now;
        out
    }

    /// The user looked at the list: everything done in it has been seen. Returns the terminals to label, with their turn.
    pub fn look(&mut self, view: &View) -> Vec<(String, u64)> {
        let mut label = vec![];
        for r in view.rows.iter().filter(|r| r.state == State::Done && !r.seen) {
            match r.address.as_ref().and_then(|a| self.terminals.get_mut(a)) {
                Some(t) => {
                    t.labels.insert(SEEN.into(), t.turn.to_string());
                    label.push((t.address.clone(), t.turn));
                }
                None => {
                    self.seen.insert(r.key.clone());
                }
            }
        }
        label
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn terminal(address: &str, state: &str, labels: Value) -> Value {
        json!({"address": address, "labels": labels, "cwd": "/work/acme-web", "state": "live", "title": "✳ Fix login", "turn": 3,
               "status": if state.is_empty() { Value::Null } else { json!({"state": state, "app": "claude"}) }, "status_ms": 1000})
    }
    fn model(list: Value) -> Model {
        let mut m = Model::default();
        m.snapshot(&list);
        m
    }
    fn row<'a>(v: &'a View, key: &str) -> &'a Row {
        v.rows.iter().find(|r| r.key == key).unwrap_or_else(|| panic!("no row {key}"))
    }

    #[test]
    fn a_shell_is_not_an_agent() {
        let v = model(json!([terminal("t1", "", json!({})), terminal("t2", "working", json!({}))])).view(0);
        assert_eq!(v.rows.len(), 1);
        assert_eq!((v.rows[0].title.as_str(), v.rows[0].folder.as_deref()), ("Fix login", Some("acme-web")));
    }

    #[test]
    fn a_source_is_the_label_then_herdr_then_the_parent_then_hc() {
        let mut child = terminal("t4", "working", json!({}));
        child["parent"] = json!("t1");
        let v = model(json!([
            terminal("t1", "working", json!({"flockbell.source": "acme-studio", "herdr.space": "sp1"})),
            terminal("t2", "working", json!({"herdr.space": "sp1"})),
            terminal("t3", "working", json!({"flockbell.source": "Not Allowed!"})),
            child
        ]))
        .view(0);
        let of = |k| row(&v, k).source.as_str();
        assert_eq!((of("t1"), of("t2"), of("t3"), of("t4")), ("acme-studio", "herdr", "hc", "acme-studio"));
        assert_eq!(v.sources.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Acme Studio", "hc", "Herdr"]);
    }

    #[test]
    fn a_hidden_source_leaves_the_rows_but_stays_in_the_list_of_sources() {
        let mut m = model(json!([terminal("t1", "blocked", json!({"flockbell.source": "acme-studio"})), terminal("t2", "working", json!({}))]));
        m.hidden.insert("acme-studio".into());
        let v = m.view(0);
        assert_eq!(v.rows.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["t2"]);
        assert!(v.sources.iter().any(|s| s.id == "acme-studio" && s.hidden));
        assert!(m.notices(&v, false).is_empty());
    }

    #[test]
    fn an_item_adds_to_its_agent_but_does_not_change_its_state() {
        let mut m = model(json!([terminal("t1", "done", json!({"flockbell.source": "acme-studio"}))]));
        assert!(m.document("acme-studio", &json!({"name": "Acme", "color": "#167873", "items": [
            {"id": "x", "terminal": "t1", "title": "add-invites", "state": "work", "progress": 140, "open": "acme://t1",
             "actions": [{"label": "Archive", "send": "/archive"}, {"label": "Bad", "open": "file:///etc"}]},
            {"id": "gone", "terminal": "t9", "title": "left over"}]})));
        let v = m.view(0);
        assert_eq!(v.rows.len(), 1);
        let r = &v.rows[0];
        assert_eq!((r.title.as_str(), r.state, r.progress, r.open.as_deref()), ("add-invites", State::Done, Some(100.0), Some("acme://t1")));
        assert_eq!(r.actions, ["Archive"]);
        assert_eq!((v.sources[0].name.as_str(), v.sources[0].color.as_str()), ("Acme", "#167873"));
    }

    #[test]
    fn an_item_without_a_terminal_is_a_row_until_it_expires() {
        let mut m = model(json!([]));
        m.document("acme-studio", &json!({"items": [{"id": "render-12", "title": "Render", "progress": 64, "until_ms": 500, "actions": [{"label": "No agent", "send": "x"}]}]}));
        let v = m.view(100);
        assert_eq!((v.rows[0].key.as_str(), v.rows[0].state, v.rows[0].actions.len()), ("acme-studio/render-12", State::Work, 0));
        assert!(m.view(500).rows.is_empty());
        assert!(m.document("acme-studio", &Value::Null));
        assert!(m.view(100).rows.is_empty());
        assert!(!m.document("acme-studio", &json!({"items": "nonsense"})));
    }

    #[test]
    fn news_is_waiting_failing_or_ending_after_work() {
        let mut m = model(json!([terminal("t1", "blocked", json!({})), terminal("t2", "working", json!({})), terminal("t3", "done", json!({}))]));
        let v = m.view(0);
        assert!(m.notices(&v, true).is_empty());
        let status = |a: &str, s: &str| json!({"type": "status", "terminal": a, "data": {"status": {"state": s}, "status_ms": 2000}});
        assert_eq!(m.apply(&status("t2", "done")), Need::Draw);
        assert_eq!(m.apply(&status("t3", "idle")), Need::Draw);
        let v = m.view(0);
        assert_eq!(m.notices(&v, false), [Notice { key: "t2".into(), state: State::Done }]);
        assert!(m.notices(&v, false).is_empty());
        m.apply(&status("t2", "error"));
        let v = m.view(0);
        assert_eq!(m.notices(&v, false), [Notice { key: "t2".into(), state: State::Fail }]);
    }

    #[test]
    fn looking_marks_what_is_done_until_the_next_turn() {
        let mut m = model(json!([terminal("t1", "done", json!({})), terminal("t2", "done", json!({"herdr.seen": "3"}))]));
        m.document("acme-studio", &json!({"items": [{"id": "r", "state": "done"}]}));
        let v = m.view(0);
        assert_eq!(row(&v, "t2").state, State::Idle);
        assert_eq!(m.look(&v), [("t1".to_string(), 3)]);
        let v = m.view(0);
        assert!(row(&v, "t1").seen && row(&v, "acme-studio/r").seen);
        assert!(m.look(&v).is_empty());
        m.apply(&json!({"type": "turn", "terminal": "t1", "data": {"turn": 4}}));
        assert!(!row(&m.view(0), "t1").seen);
    }

    #[test]
    fn events_say_what_to_read_again() {
        let mut m = model(json!([terminal("t1", "working", json!({}))]));
        assert_eq!(m.apply(&json!({"type": "doc", "data": {"name": "flockbell-acme-studio", "version": 2}})), Need::Document("acme-studio".into()));
        assert_eq!(m.apply(&json!({"type": "doc", "data": {"name": "herdr-app", "version": 2}})), Need::Nothing);
        assert_eq!(m.apply(&json!({"type": "created", "terminal": "t9", "data": {}})), Need::Terminals);
        assert_eq!(m.apply(&json!({"type": "finished", "terminal": "t1", "data": {}})), Need::Terminals);
        assert_eq!(m.apply(&json!({"type": "size", "terminal": "t1", "data": {}})), Need::Nothing);
        assert_eq!(m.apply(&json!({"type": "labels", "terminal": "t1", "data": {"labels": {"flockbell.source": "new-app"}}})), Need::Document("new-app".into()));
    }

    #[test]
    fn urgent_first_then_new_before_seen() {
        let v = model(json!([
            terminal("t1", "done", json!({"flockbell.seen": "3"})),
            terminal("t2", "done", json!({})),
            terminal("t3", "working", json!({})),
            terminal("t4", "blocked", json!({}))
        ]))
        .view(0);
        assert_eq!(v.rows.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["t4", "t3", "t2", "t1"]);
    }

    #[test]
    fn links_open_apps_and_never_files() {
        assert!(is_link("acme-studio://agent/t1") && is_link("https://example.com/a?b=c"));
        for bad in ["file:///Applications", "javascript://x", "JavaScript://x", "acme:t1", "-a Calculator", "", "https://a\nb"] {
            assert!(!is_link(bad), "{bad}");
        }
    }
}
