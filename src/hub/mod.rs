mod asked;
pub mod attention;
pub mod auth;
mod days;
mod events;
pub mod history;
pub mod jobs;
mod limits;
pub mod notify;

use std::{
    borrow::Cow,
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::PathBuf,
    sync::{Mutex, MutexGuard},
    thread,
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tiny_http::{Header, Method, Request, Response, Server};

use crate::{
    asked::Question,
    machine::Sources,
    report::Report,
    run::now,
    setups::{Kept, Read as ReadSetup, Setup},
    store,
    tools::USAGE,
};
use asked::Asked;
use attention::{Alert, Known, alerts, date};
use auth::Auth;
use days::{DAYS_KEPT, Days};
use events::{Event, of_report, of_setup, over, started};
use history::{Sample, peaks};
use jobs::Jobs;
use limits::{Limit, changed, courses, limits};

pub const REPORT_EVERY: u64 = 10;
const HANDLERS: usize = 64;
const MOST_BYTES: u64 = 4 << 20;
const MOST_LOGIN_BYTES: u64 = 4 << 10;
const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;
const MOST_EVENTS: usize = 500;
const POINTS: u64 = 240;
const COOKIE: &str = "skep_session";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Seen {
    pub at: u64,
    pub report: Report,
}

pub struct Hub {
    folder: PathBuf,
    pub auth: Auth,
    history: Days,
    limits: Days,
    events: Days,
    last_limits: Mutex<Vec<Limit>>,
    seen: Mutex<BTreeMap<String, Seen>>,
    known: Mutex<BTreeMap<String, Known>>,
    jobs: Jobs,
    asked: Asked,
}

#[derive(Debug, Default)]
pub struct Ask {
    pub method: String,
    pub path: String,
    pub query: String,
    pub token: Option<String>,
    pub session: Option<String>,
    pub body: String,
}

#[derive(Debug)]
pub struct Answer {
    pub status: u16,
    pub kind: &'static str,
    pub body: Cow<'static, [u8]>,
    pub cookie: Option<String>,
    pub file: Option<File>,
}

impl Ask {
    fn field(&self, name: &str) -> Option<&str> {
        let mut fields = self
            .query
            .split('&')
            .filter_map(|field| field.split_once('='));
        fields.find(|(key, _)| *key == name).map(|(_, value)| value)
    }

    fn number(&self, name: &str) -> Option<u64> {
        self.field(name)?.parse().ok()
    }
}

impl Answer {
    fn file(kind: &'static str, body: &'static [u8]) -> Self {
        Self {
            status: 200,
            kind,
            body: Cow::Borrowed(body),
            cookie: None,
            file: None,
        }
    }

    fn json(status: u16, value: &Value) -> Self {
        Self {
            status,
            kind: "application/json",
            ..Self::bytes(value.to_string().into_bytes())
        }
    }

    fn bytes(body: Vec<u8>) -> Self {
        Self {
            status: 200,
            kind: "application/octet-stream",
            body: Cow::Owned(body),
            cookie: None,
            file: None,
        }
    }

    fn refused(status: u16, why: &str) -> Self {
        Self::json(status, &json!({ "error": why }))
    }
}

pub fn folder(sources: &Sources) -> Result<PathBuf, String> {
    sources.keeps("hub")
}

impl Hub {
    pub fn open(sources: &Sources) -> Result<Self, String> {
        let folder = &folder(sources)?;
        Ok(Self {
            folder: folder.to_path_buf(),
            auth: Auth::new(folder),
            history: Days::new(folder, "history"),
            limits: Days::new(folder, "limits"),
            events: Days::new(folder, "events"),
            last_limits: Mutex::default(),
            seen: Mutex::new(store::read(folder, "seen")?),
            known: Mutex::new(store::read(folder, "attention")?),
            jobs: Jobs::new(folder, sources.poll),
            asked: Asked::new(sources.poll),
        })
    }

    fn seen(&self) -> MutexGuard<'_, BTreeMap<String, Seen>> {
        self.seen.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn known(&self) -> MutexGuard<'_, BTreeMap<String, Known>> {
        self.known.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn known_machines(&self) -> Result<BTreeMap<String, Seen>, String> {
        let machines = self.auth.machines()?;
        let mut seen = self.seen().clone();
        seen.retain(|name, _| machines.contains(name));
        Ok(seen)
    }

    pub fn attention(&self, now: u64) -> Result<Vec<Alert>, String> {
        let seen = self.known_machines()?;
        let mut alerts = alerts(&seen, now);
        let mut past = Vec::new();
        self.change_known(|known| past = date(&mut alerts, known, now))?;
        self.record(&over(past, now));
        Ok(alerts)
    }

    fn record(&self, events: &[Event]) {
        if let Err(error) = self.keep_events(events) {
            eprintln!("skep: could not record activity: {error}");
        }
    }

    fn keep_events(&self, events: &[Event]) -> Result<(), String> {
        let times = || events.iter().map(|event| event.at);
        let (Some(first), Some(last)) = (times().min(), times().max()) else {
            return Ok(());
        };
        let known: Vec<Event> = self.events.since(first, last)?;
        let mut new = events.iter().filter(|event| !known.contains(event));
        new.try_for_each(|event| self.events.add(event))
    }

    pub fn untold<'a>(&self, alerts: &'a [Alert], before: u64) -> Vec<&'a Alert> {
        let known = self.known();
        let is_new = |alert: &&Alert| {
            let known = known.get(&alert.key);
            known.is_some_and(|known| !known.told && known.since <= before)
        };
        alerts.iter().filter(is_new).collect()
    }

    pub fn told(&self, alert: &Alert) -> Result<(), String> {
        self.change_known(|known| {
            if let Some(known) = known.get_mut(&alert.key) {
                known.told = true;
            }
        })
    }

    fn change_known(
        &self,
        change: impl FnOnce(&mut BTreeMap<String, Known>),
    ) -> Result<(), String> {
        let mut known = self.known();
        let before = known.clone();
        change(&mut known);
        if *known == before {
            return Ok(());
        }
        store::update(&self.folder, "attention", |kept: &mut BTreeMap<_, _>| {
            kept.clone_from(&known);
            Ok(())
        })
    }

    pub fn answer(&self, ask: &Ask, body: &mut dyn Read) -> Answer {
        let answer = if is_about_jobs(&ask.path) {
            self.about_jobs(ask, body)
        } else {
            self.route(ask)
        };
        answer.unwrap_or_else(|error| {
            eprintln!("skep: {} {}: {error}", ask.method, ask.path);
            Answer::refused(500, "the hub failed, its log says why")
        })
    }

    fn trusted(&self, ask: &Ask) -> Result<Result<String, Answer>, String> {
        let token = ask.token.as_deref().unwrap_or_default();
        let Some(machine) = self.auth.machine(token)? else {
            return Ok(Err(Answer::refused(401, "this token is not known")));
        };
        if self.auth.only_reports(&machine)? {
            let why = format!("{machine} may only report to this hub");
            return Ok(Err(Answer::refused(403, &why)));
        }
        Ok(Ok(machine))
    }

    fn about_jobs(&self, ask: &Ask, body: &mut dyn Read) -> Result<Answer, String> {
        let machine = match self.trusted(ask)? {
            Ok(machine) => machine,
            Err(refused) => return Ok(refused),
        };
        self.jobs
            .answer(&machine, ask, body, &|| self.known_machines())
    }

    fn route(&self, ask: &Ask) -> Result<Answer, String> {
        match (ask.method.as_str(), ask.path.as_str()) {
            ("POST", "/api/report") => return self.take_report(ask),
            ("POST", "/api/login") => return self.log_in(ask),
            ("POST", "/api/setup") => return self.take_setup(ask),
            ("GET", "/api/setup") => return self.own_setup(ask),
            ("GET", "/api/asked") => {
                return Ok(match self.trusted(ask)? {
                    Ok(machine) => self.asked.next(&machine),
                    Err(refused) => refused,
                });
            }
            ("POST", "/api/asked") => {
                return Ok(match self.trusted(ask)? {
                    Ok(machine) => self.asked.take(&machine, ask),
                    Err(refused) => refused,
                });
            }
            _ => {}
        }
        let session = ask.session.as_deref().unwrap_or_default();
        if ask.path.starts_with("/api/") && !self.auth.is_logged_in(session)? {
            return Ok(Answer::refused(401, "log in first"));
        }
        match (ask.method.as_str(), ask.path.as_str()) {
            ("POST", "/api/logout") => {
                self.auth.log_out(session)?;
                let mut answer = Answer::json(200, &json!({}));
                answer.cookie = Some(cookie("", 0));
                Ok(answer)
            }
            ("GET", "/api/state") => self.state(now()),
            ("POST", "/api/ask") => self.ask_all(ask),
            ("GET", "/api/ask") => Ok(self.asked.so_far(ask.field("id").unwrap_or_default())),
            ("GET", "/api/history") => self.past(ask, now()),
            ("GET", "/api/usage") => self.usage(ask, now()),
            ("GET", "/api/activity") => self.activity(ask, now()),
            ("GET", "/api/setups") => Ok(Answer::json(200, &json!(self.setups()?.compared()))),
            ("GET", path) => Ok(page(path)),
            _ => Ok(Answer::refused(404, "there is nothing here")),
        }
    }

    fn ask_all(&self, ask: &Ask) -> Result<Answer, String> {
        let question: Question = match serde_json::from_str(&ask.body) {
            Ok(question) => question,
            Err(error) => return Ok(Answer::refused(400, &error.to_string())),
        };
        if question.is_empty() {
            return Ok(Answer::refused(400, "say what to ask"));
        }
        let seen = self.known_machines()?;
        let mut only_report = Vec::new();
        for name in seen.keys() {
            if self.auth.only_reports(name)? {
                only_report.push(name.clone());
            }
        }
        let id = self.asked.open(question, &seen, &only_report)?;
        Ok(Answer::json(200, &json!({ "id": id })))
    }

    fn setups(&self) -> Result<Kept, String> {
        let machines = self.auth.machines()?;
        let mut kept: Kept = store::read(&self.folder, "setups")?;
        kept.keep_only(&machines);
        Ok(kept)
    }

    pub fn set_baseline(&self, name: &str) -> Result<(), String> {
        if !self.auth.machines()?.iter().any(|known| known == name) {
            return Err(format!("there is no machine named `{name}`"));
        }
        store::update(&self.folder, "setups", |kept: &mut Kept| {
            kept.baseline = Some(name.to_owned());
            Ok(())
        })
    }

    fn take_setup(&self, ask: &Ask) -> Result<Answer, String> {
        let token = ask.token.as_deref().unwrap_or_default();
        let Some(machine) = self.auth.machine(token)? else {
            return Ok(Answer::refused(401, "this token is not known"));
        };
        let setup: Setup = match serde_json::from_str(&ask.body) {
            Ok(setup) => setup,
            Err(error) => return Ok(Answer::refused(400, &error.to_string())),
        };
        let machines = self.auth.machines()?;
        let at = now();
        let event = store::update(&self.folder, "setups", |kept: &mut Kept| {
            kept.keep_only(&machines);
            let before = kept.machines.get(&machine);
            let event = before.and_then(|before| of_setup(&machine, &before.setup, &setup, at));
            kept.machines.insert(machine, ReadSetup { at, setup });
            Ok(event)
        })?;
        self.record(event.as_slice());
        Ok(Answer::json(200, &json!({})))
    }

    fn own_setup(&self, ask: &Ask) -> Result<Answer, String> {
        let machine = match self.trusted(ask)? {
            Ok(machine) => machine,
            Err(refused) => return Ok(refused),
        };
        let mut compared = self.setups()?.compared();
        compared.machines.retain(|name, _| *name == machine);
        Ok(Answer::json(200, &json!(compared)))
    }

    fn take_report(&self, ask: &Ask) -> Result<Answer, String> {
        let token = ask.token.as_deref().unwrap_or_default();
        let Some(machine) = self.auth.machine(token)? else {
            return Ok(Answer::refused(401, "this token is not known"));
        };
        let report: Report = match serde_json::from_str(&ask.body) {
            Ok(report) => report,
            Err(error) => return Ok(Answer::refused(400, &error.to_string())),
        };
        let at = now();
        let sample = report
            .error
            .is_none()
            .then(|| Sample::of(&machine, at, &report));
        let last = Seen { at, report };
        let mut seen = self.seen();
        let before = seen.insert(machine.clone(), last.clone());
        drop(seen);
        let read = last
            .report
            .tools
            .get("TokenGauge")
            .map(|tool| limits(&machine, tool));
        self.record(&of_report(&machine, before.as_ref(), at, &last.report));
        if before.is_none_or(|before| before.at / 60 != at / 60) {
            if let Some(sample) = &sample {
                self.history.add(sample)?;
            }
            store::update(&self.folder, "seen", |kept: &mut BTreeMap<_, _>| {
                kept.insert(machine, last);
                Ok(())
            })?;
        }
        if let Some(read) = read {
            self.keep_limits(read)?;
        }
        Ok(Answer::json(200, &json!({ "every": REPORT_EVERY })))
    }

    fn knows(&self, ask: &Ask) -> bool {
        let token = ask.token.as_deref().unwrap_or_default();
        self.auth.machine(token).is_ok_and(|name| name.is_some())
    }

    fn log_in(&self, ask: &Ask) -> Result<Answer, String> {
        let body: Value = serde_json::from_str(&ask.body).unwrap_or_default();
        let password = body["password"].as_str().unwrap_or_default();
        Ok(match self.auth.log_in(password)? {
            Ok(session) => {
                let mut answer = Answer::json(200, &json!({}));
                answer.cookie = Some(cookie(&session, 30 * 86400));
                answer
            }
            Err(pause) if pause.is_zero() => Answer::refused(403, "wrong password"),
            Err(pause) => {
                let wait = format!("too many tries, wait {} seconds", pause.as_secs() + 1);
                Answer::refused(429, &wait)
            }
        })
    }

    fn keep_limits(&self, read: Vec<Limit>) -> Result<(), String> {
        let last = || self.last_limits.lock().unwrap_or_else(|e| e.into_inner());
        for limit in read {
            if changed(&mut last(), vec![limit.clone()]).is_empty() {
                continue;
            }
            if let Err(error) = self.limits.add(&limit) {
                last().retain(|known| known != &limit);
                return Err(error);
            }
        }
        Ok(())
    }

    fn usage(&self, ask: &Ask, now: u64) -> Result<Answer, String> {
        let days = ask.number("days").unwrap_or(8).clamp(1, DAYS_KEPT);
        let machines = self.known_machines()?;
        let mut limits: Vec<Limit> = self.limits.since(now.saturating_sub(days * DAY), now)?;
        limits.retain(|limit| machines.contains_key(&limit.machine));
        let machines = machines.into_iter().filter_map(|(name, mut seen)| {
            let usage = seen.report.tools.remove(USAGE)?;
            Some((name, usage))
        });
        let machines: BTreeMap<_, _> = machines.collect();
        Ok(Answer::json(
            200,
            &json!({ "now": now, "machines": machines, "limits": courses(limits) }),
        ))
    }

    fn activity(&self, ask: &Ask, now: u64) -> Result<Answer, String> {
        let days = ask.number("days").unwrap_or(1).clamp(1, DAYS_KEPT);
        let machines = self.auth.machines()?;
        let mut events: Vec<Event> = self.events.since(now.saturating_sub(days * DAY), now)?;
        events.retain(|event| event.machine.is_empty() || machines.contains(&event.machine));
        events.sort_by_key(|event| std::cmp::Reverse(event.at));
        let left_out = events.len().saturating_sub(MOST_EVENTS);
        events.truncate(MOST_EVENTS);
        Ok(Answer::json(
            200,
            &json!({ "now": now, "events": events, "left_out": left_out }),
        ))
    }

    fn state(&self, now: u64) -> Result<Answer, String> {
        let mut seen = self.seen().clone();
        for seen in seen.values_mut() {
            seen.report.tools.remove(USAGE);
        }
        let known = self.auth.machines()?;
        let last_hour: Vec<Sample> = self.history.since(now.saturating_sub(HOUR), now)?;
        let machines = known.iter().map(|name| {
            let mine: Vec<_> = last_hour
                .iter()
                .filter(|sample| sample.machine == *name)
                .cloned()
                .collect();
            let peak = peaks(&mine, now.saturating_sub(HOUR), now, 1)
                .pop()
                .flatten();
            let seen = seen.get(name);
            json!({
                "name": name,
                "seen": seen.map(|seen| seen.at),
                "report": seen.map(|seen| &seen.report),
                "peak": peak,
            })
        });
        let machines: Vec<_> = machines.collect();
        let attention = self.attention(now)?;
        Ok(Answer::json(
            200,
            &json!({ "now": now, "machines": machines, "attention": attention }),
        ))
    }

    fn past(&self, ask: &Ask, now: u64) -> Result<Answer, String> {
        let hours = ask.number("hours").unwrap_or(1).clamp(1, DAYS_KEPT * 24);
        let start = now.saturating_sub(hours * HOUR);
        let points = POINTS.min(hours * 60);
        let machine = ask.field("machine").unwrap_or_default();
        let mut samples: Vec<Sample> = self.history.since(start, now)?;
        samples.retain(|sample| sample.machine == machine);
        let points = peaks(&samples, start, now, points);
        Ok(Answer::json(
            200,
            &json!({ "start": start, "end": now, "points": points }),
        ))
    }
}

fn is_about_jobs(path: &str) -> bool {
    path == "/api/work" || path == "/api/jobs" || path.starts_with("/api/jobs/")
}

macro_rules! built {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/page/", $name))
    };
}

fn page(path: &str) -> Answer {
    match path {
        "/app.js" => Answer::file("text/javascript", built!("app.js")),
        "/app.css" => Answer::file("text/css", built!("app.css")),
        "/icon.svg" => Answer::file("image/svg+xml", include_bytes!("../../icon.svg")),
        "/familjen-grotesk.woff2" => Answer::file("font/woff2", built!("familjen-grotesk.woff2")),
        _ if is_view(path) => Answer::file("text/html", built!("index.html")),
        _ => Answer::refused(404, "there is nothing here"),
    }
}

const VIEWS: [&str; 12] = [
    "/machines",
    "/jobs",
    "/storage",
    "/tokens",
    "/quotas",
    "/models",
    "/agents",
    "/search",
    "/activity",
    "/router",
    "/maintenance",
    "/setups",
];

fn is_view(path: &str) -> bool {
    let machine = path.strip_prefix("/machines/");
    path == "/"
        || VIEWS.contains(&path)
        || machine.is_some_and(|name| !name.is_empty() && !name.contains('/'))
}

fn cookie(session: &str, seconds: u64) -> String {
    format!("{COOKIE}={session}; Path=/; HttpOnly; SameSite=Strict; Max-Age={seconds}")
}

pub fn serve(
    hub: &Hub,
    sources: &Sources,
    listen: &str,
    tell: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let server = Server::http(listen).map_err(|e| format!("{listen}: {e}"))?;
    hub.jobs.forget_all()?;
    tell(&format!(
        "the hub listens on http://{}",
        server.server_addr()
    ));
    thread::scope(|scope| {
        let handlers: Vec<_> = (0..HANDLERS)
            .map(|_| {
                scope.spawn(|| {
                    while let Ok(request) = server.recv() {
                        respond(hub, request);
                    }
                })
            })
            .collect();
        let mut last = hub.keep_events(&[started(now())]).err();
        if let Some(error) = &last {
            tell(error);
        }
        while !handlers.iter().any(|handler| handler.is_finished()) {
            let error = notify::notify(hub, sources, now()).err();
            if let Some(error) = error.as_ref().filter(|_| error != last) {
                tell(error);
            }
            last = error;
            thread::sleep(sources.poll * REPORT_EVERY as u32);
        }
        (0..HANDLERS).for_each(|_| server.unblock());
    });
    Err("the hub stopped listening".into())
}

pub fn respond(hub: &Hub, mut request: Request) {
    let ask = read(hub, &mut request);
    let answer = ask.map_or_else(
        |status| Answer::refused(status, "cannot read this request"),
        |ask| hub.answer(&ask, request.as_reader()),
    );
    let response = match answer.file {
        Some(file) => Response::from_file(file).boxed(),
        None => Response::from_data(answer.body).boxed(),
    };
    let mut response = response.with_status_code(answer.status);
    let headers = [
        ("Content-Type", answer.kind),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
        ("X-Frame-Options", "DENY"),
        ("Referrer-Policy", "no-referrer"),
        (
            "Content-Security-Policy",
            "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; \
             font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'",
        ),
    ];
    for (name, value) in headers {
        response = add(response, name, value);
    }
    if let Some(cookie) = &answer.cookie {
        response = add(response, "Set-Cookie", cookie);
    }
    let _ = request.respond(response);
}

fn add<R: Read>(response: Response<R>, name: &str, value: &str) -> Response<R> {
    match Header::from_bytes(name, value) {
        Ok(header) => response.with_header(header),
        Err(()) => response,
    }
}

fn read(hub: &Hub, request: &mut Request) -> Result<Ask, u16> {
    let method = match request.method() {
        Method::Get => "GET",
        Method::Post => "POST",
        _ => "",
    };
    let (path, query) = request.url().split_once('?').unwrap_or((request.url(), ""));
    let header = |name: &'static str| {
        let mut headers = request.headers().iter();
        let found = headers.find(|header| header.field.equiv(name));
        found.map(|header| header.value.as_str().to_owned())
    };
    let cookies = header("Cookie").unwrap_or_default();
    let mut ask = Ask {
        method: method.to_owned(),
        path: path.to_owned(),
        query: query.to_owned(),
        token: header("Authorization")
            .and_then(|value| Some(value.strip_prefix("Bearer ")?.to_owned())),
        session: cookies
            .split("; ")
            .find_map(|cookie| Some(cookie.strip_prefix(COOKIE)?.strip_prefix('=')?.to_owned())),
        body: String::new(),
    };
    let most = match ask.path.as_str() {
        "/api/login" | "/api/ask" => MOST_LOGIN_BYTES,
        "/api/report" | "/api/setup" | "/api/asked" if hub.knows(&ask) => MOST_BYTES,
        _ => return Ok(ask),
    };
    let mut body = request.as_reader().take(most + 1);
    match body.read_to_string(&mut ask.body) {
        Ok(size) if size as u64 <= most => Ok(ask),
        Ok(_) => Err(413),
        Err(_) => Err(400),
    }
}
