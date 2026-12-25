use crate::{
    hub::{Hub, attention::Alert},
    machine::Sources,
    settings::{self, settings},
    web,
};

const SETTLED_AFTER: u64 = 60;

pub fn notify(hub: &Hub, sources: &Sources, now: u64) -> Result<(), String> {
    let wanted = settings(sources)?.hub;
    let alerts = hub.attention(now)?;
    if wanted.notify_url.is_none() {
        return Ok(());
    }
    for alert in hub.untold(&alerts, now.saturating_sub(SETTLED_AFTER)) {
        send(sources, &wanted, alert)?;
        hub.told(alert)?;
    }
    Ok(())
}

pub fn test(sources: &Sources) -> Result<(), String> {
    let alert = Alert {
        title: "skep can reach you".into(),
        detail: "What needs attention will arrive like this.".into(),
        ..Alert::default()
    };
    send(sources, &settings(sources)?.hub, &alert)
}

fn send(sources: &Sources, wanted: &settings::Hub, alert: &Alert) -> Result<(), String> {
    let url = wanted.notify_url.as_ref();
    let url = url.ok_or("set `notify_url` under `[hub]` in config.toml first")?;
    let mut headers = vec![format!("Title: {}", alert.title)];
    if alert.is_urgent {
        headers.push("Priority: high".to_owned());
    }
    if let Some(page) = &wanted.page_url {
        headers.push(format!("Click: {page}"));
    }
    let sent = web::post(&sources.curl, url, &headers, &alert.detail);
    sent.map(|_| ())
        .map_err(|error| format!("cannot send a notification: {error}"))
}
