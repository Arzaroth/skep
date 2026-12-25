import { cellSize, hexagon, line, parts, places, share, short, size, span } from "./lib/comb.ts";

import "./app.css";

const REFRESH = 5000;
const LATE = 60;
const SHOWN_PLACES = 5;
const READ_SETUPS_EVERY = 60;
const RANGES = [
  [1, "Hour"],
  [24, "Day"],
  [168, "Week"],
  [720, "Month"],
];
const SERIES = [
  ["ram", "RAM"],
  ["processor", "Processor"],
  ["vram", "GPU memory"],
];
const CHART = { width: 600, height: 120 };

const view = { hours: 24, ahead: 0, state: null, lost: null, timer: 0, histories: new Map(), setups: null };

function make(name, props = {}, ...children) {
  const isDrawing = ["svg", "polygon", "path", "line", "g", "title"].includes(name);
  const node = isDrawing
    ? document.createElementNS("http://www.w3.org/2000/svg", name)
    : document.createElement(name);
  for (const [key, value] of Object.entries(props)) {
    if (value === undefined || value === false) continue;
    if (key.startsWith("on")) node.addEventListener(key.slice(2), value);
    else node.setAttribute(key, value === true ? "" : value);
  }
  node.append(...children.flat().filter((child) => child !== null && child !== undefined));
  return node;
}

const hubNow = () => Date.now() / 1000 + view.ahead;

function ago(at) {
  return make("time", { "data-at": at }, `${span(hubNow() - at)} ago`);
}

function tick() {
  for (const node of document.querySelectorAll("[data-at]")) {
    const age = hubNow() - Number(node.dataset.at);
    node.textContent = `${span(age)} ago`;
    if (node.matches(".seen time")) node.closest(".machine").classList.toggle("old", age > LATE);
  }
}

async function ask(path, body) {
  const answer = await fetch(path, body && { method: "POST", body: JSON.stringify(body) });
  const value = await answer.json();
  if (!answer.ok) throw Object.assign(new Error(value.error), { status: answer.status });
  return value;
}

function show(...nodes) {
  document.body.replaceChildren(...nodes);
}

function logIn() {
  clearTimeout(view.timer);
  const password = make("input", {
    id: "password",
    type: "password",
    autocomplete: "current-password",
    required: true,
  });
  const error = make("p", { class: "error", role: "alert" });
  const enter = async (event) => {
    event.preventDefault();
    try {
      await ask("/api/login", { password: password.value });
      await refresh();
    } catch (problem) {
      error.textContent = problem.status ? `${problem.message}.` : "The hub does not answer.";
      password.select();
    }
  };
  show(
    make(
      "main",
      { class: "login" },
      make("img", { src: "/icon.svg", alt: "", width: 72, height: 72 }),
      make("h1", {}, "skep"),
      make(
        "form",
        { onsubmit: enter },
        make("label", { for: "password" }, "Password"),
        password,
        make("button", { type: "submit" }, "Log in"),
        error,
      ),
    ),
  );
  password.focus();
}

async function logOut() {
  await ask("/api/logout", {}).catch(() => {});
  logIn();
}

async function refresh() {
  clearTimeout(view.timer);
  try {
    const state = await ask("/api/state");
    view.ahead = state.now - Date.now() / 1000;
    view.state = state;
    view.lost = null;
  } catch (problem) {
    if (problem.status === 401) return logIn();
    view.lost ??= problem.status ? problem.message : "The hub does not answer";
  }
  const isRead = matchMedia("(hover: hover)").matches && document.querySelector(".chart:hover, .comb:hover");
  if (!isRead || view.lost) render();
  await Promise.all([loadHistories(), loadSetups()]);
  clearTimeout(view.timer);
  view.timer = setTimeout(refresh, REFRESH);
}

async function loadSetups() {
  if (view.setups && hubNow() - view.setups.at < READ_SETUPS_EVERY) return;
  const compared = await ask("/api/setups").catch(() => null);
  if (!compared) return;
  view.setups = { ...compared, at: hubNow() };
  if (!document.querySelector(".chart:hover, .comb:hover")) render();
}

async function loadHistories() {
  const step = Math.max(60, (view.hours * 3600) / 240);
  const isStale = (kept) => kept?.hours !== view.hours || hubNow() - kept.end >= step;
  const names = (view.state?.machines ?? []).map((machine) => machine.name);
  const stale = names.filter((name) => isStale(view.histories.get(name)));
  const hours = view.hours;
  await Promise.all(
    stale.map(async (name) => {
      const query = `machine=${encodeURIComponent(name)}&hours=${hours}`;
      const history = await ask(`/api/history?${query}`).catch(() => null);
      if (!history || hours !== view.hours) return;
      if (document.querySelector(`#past-${CSS.escape(name)} .chart:hover`)) return;
      view.histories.set(name, { ...history, hours });
      document.getElementById(`past-${name}`)?.replaceWith(past(name));
    }),
  );
}

function render() {
  const { state } = view;
  if (!state) {
    show(make("main", {}, make("h1", {}, `${view.lost}.`), make("p", {}, "Trying again.")));
    return;
  }
  const focused = document.activeElement?.id;
  const opened = [...document.querySelectorAll("details[open]")].map((node) => node.id);
  const top = window.scrollY;
  show(
    make(
      "header",
      {},
      make("img", { src: "/icon.svg", alt: "", width: 32, height: 32 }),
      make("span", { class: "name" }, "skep"),
      make("span", { class: "read" }, "Read ", ago(state.now)),
      make("button", { id: "log-out", class: "quiet", onclick: logOut }, "Log out"),
    ),
    make(
      "main",
      {},
      view.lost && make("p", { class: "lost", role: "status" }, `${view.lost}. These figures are old.`),
      attention(state.attention, state.machines),
      state.machines.map(machine),
      quotas(state.machines),
      models(state.machines),
      setups(view.setups),
    ),
  );
  for (const id of opened) document.getElementById(id)?.setAttribute("open", "");
  if (focused) document.getElementById(focused)?.focus({ preventScroll: true });
  window.scrollTo(0, top);
}

function attention(alerts, machines) {
  if (machines.length === 0) {
    return make(
      "section",
      { class: "attention" },
      make("h1", {}, "No machine is linked yet"),
      make(
        "ol",
        { class: "steps" },
        make("li", {}, "Here, run ", make("code", {}, "skep hub add <name>"), " to get a token."),
        make(
          "li",
          {},
          "On that machine, run ",
          make("code", {}, `skep join ${location.origin}`),
          " and give it the token.",
        ),
        make("li", {}, "Then keep ", make("code", {}, "skep agent"), " running there."),
      ),
    );
  }
  const title = ["Nothing needs you", "One thing needs a look"][alerts.length];
  const items = alerts.map((alert) =>
    make(
      "li",
      { class: alert.is_urgent ? "urgent" : undefined },
      make("strong", {}, alert.title),
      make("span", {}, short(alert.detail)),
      ago(alert.since),
    ),
  );
  return make(
    "section",
    { class: "attention" },
    make("h1", {}, title ?? `${alerts.length} things need a look`),
    items.length ? make("ul", {}, items) : null,
  );
}

function ranges(name) {
  const pick = (hours) => () => {
    view.hours = hours;
    render();
    loadHistories();
  };
  const buttons = RANGES.map(([hours, label]) =>
    make(
      "button",
      {
        id: `range-${hours}-${name}`,
        "aria-pressed": String(hours === view.hours),
        onclick: pick(hours),
      },
      label,
    ),
  );
  return make("div", { class: "ranges", role: "group", "aria-label": "Time shown" }, buttons);
}

function machine({ name, seen, report, peak }) {
  const title = make("h2", {}, name);
  if (!report) {
    const wait = make("p", {}, "It has not reported yet.");
    return make("section", { class: "machine" }, make("div", { class: "title" }, title), wait);
  }
  const isOld = hubNow() - seen > LATE;
  const heading = make(
    "div",
    { class: "title" },
    title,
    make("span", { class: "seen" }, ago(seen)),
    reservation(report.reserved),
  );
  const body = report.error
    ? make("p", { class: "error" }, report.error)
    : [
        make("div", { class: "now" }, comb(name, report), facts(report, peak)),
        jobs(name, report),
        storage(name, report.storage),
        past(name),
      ];
  return make("section", { class: isOld ? "machine old" : "machine" }, heading, body);
}

function reservation(reserved) {
  if (!reserved) return null;
  const amounts = [
    reserved.ram && `${size(reserved.ram)} of RAM`,
    reserved.vram && `${size(reserved.vram)} of GPU memory`,
    reserved.cpus && `${reserved.cpus} threads`,
  ].filter(Boolean);
  const what = reserved.whole ? "Reserved" : `${amounts.join(", ")} reserved`;
  return make("span", { class: "reserved" }, `${what} for ${span(reserved.until - hubNow())}`);
}

function comb(name, report) {
  const shown = parts(report);
  const cell = cellSize(report.ram_total);
  const cells = Math.max(1, Math.round(report.ram_total / cell));
  const counts = share(shown, cells);
  const { spots, width, height } = places(cells);
  const figure = make("figure", { class: "comb" });
  let next = 0;
  let shade = 0;
  const groups = shown.map((part, index) => {
    const look = part.kind === "held" ? `held held-${Math.min(4, (shade += 1))}` : part.kind;
    const mine = spots.slice(next, (next += counts[index]));
    const pick = (isPicked) => () => {
      figure.classList.toggle("picking", isPicked);
      for (const node of [drawn, listed]) node.classList.toggle("picked", isPicked);
    };
    const picks = { onpointerenter: pick(true), onpointerleave: pick(false) };
    const hexagons = mine.map((spot) => make("polygon", { points: hexagon(spot, 8.4) }));
    const drawn = make("g", { class: look, ...picks }, hexagons);
    const listed = make(
      "li",
      { ...picks },
      make("i", { class: look }),
      make("span", { title: part.where && short(part.where) }, part.name),
      make("b", {}, size(part.bytes)),
    );
    return { drawn, listed };
  });
  figure.append(
    make(
      "svg",
      {
        viewBox: `0 0 ${width.toFixed(1)} ${height}`,
        role: "img",
        "aria-label": `RAM of ${name}, ${size(report.ram_free)} free of ${size(report.ram_total)}`,
      },
      groups.map(({ drawn }) => drawn),
    ),
    make(
      "figcaption",
      {},
      make("p", {}, `${size(report.ram_total)} of RAM, one cell is ${size(cell)}`),
      make("ul", {}, groups.map(({ listed }) => listed)),
    ),
  );
  return figure;
}

function facts(report, peak) {
  const percent = (value) => `${Math.round(value * 100)}%`;
  const high = (key) => peak && `up to ${percent(peak[key])} in the last hour`;
  const used = report.ram_total - report.ram_free;
  const rows = [
    ["RAM", used / report.ram_total, `${size(report.ram_free)} free`, high("ram"), report.ram_free < report.ram_kept],
    ["Processor", report.processor, `${percent(report.processor)} of ${report.threads} threads`, high("processor")],
    ...report.cards.map((card) => [
      card.name.replace(/^NVIDIA (GeForce )?/, ""),
      1 - card.free / card.total,
      `${size(card.free)} free of ${size(card.total)}`,
      report.cards.length === 1 ? high("vram") : null,
    ]),
    ...report.disks.map((disk) =>
      disk.error
        ? [`Disk ${disk.folder}`, null, "cannot be read", disk.error]
        : [
            `Disk ${disk.folder}`,
            1 - disk.free / disk.total,
            `${size(disk.free)} free of ${size(disk.total)}`,
            disk.free < report.disk_kept ? `less than the ${size(report.disk_kept)} to keep` : null,
            disk.free < report.disk_kept,
          ],
    ),
  ];
  return make(
    "dl",
    { class: "facts" },
    rows.map(([name, share, value, note, isLow]) =>
      make(
        "div",
        {},
        make("dt", {}, name),
        make("dd", {}, value),
        note ? make("dd", { class: "note" }, note) : null,
        share === null ? null : make("meter", {
              class: isLow ? "low" : undefined,
              min: 0,
              max: 1,
              value: share.toFixed(3),
              "aria-label": name,
            }),
      ),
    ),
  );
}

function jobs(name, report) {
  const rows = report.jobs.map((job) =>
    make(
      "tr",
      { class: job.state },
      make("td", { class: "state" }, job.state),
      make("td", {}, make("strong", {}, job.program), " ", make("span", {}, short(job.folder))),
      make(
        "td",
        {},
        job.state === "waiting" ? `needs ${job.why}` : `${size(job.ram_used)} of ${size(job.ram)}`,
      ),
      make("td", { class: "age" }, job.since ? span(hubNow() - job.since) : ""),
    ),
  );
  const ended = report.ended.map((run) =>
    make(
      "tr",
      { class: run.killed ? "killed" : "done" },
      make("td", { class: "state" }, run.killed ? "killed" : "ended"),
      make("td", {}, make("strong", {}, run.program), " ", make("span", {}, short(run.project))),
      make("td", {}, `${size(run.peak)} of ${size(run.asked)}, ran ${span(run.seconds)}`),
      make("td", { class: "age" }, ago(run.at)),
    ),
  );
  return make(
    "div",
    { class: "jobs" },
    make("h3", {}, "Jobs"),
    rows.length
      ? make("table", {}, make("tbody", {}, rows))
      : make("p", { class: "none" }, "No job runs or waits."),
    ended.length
      ? make(
          "details",
          { id: `ended-${name}` },
          make("summary", {}, `${ended.length} ended in the last day`),
          make("table", {}, make("tbody", {}, ended)),
        )
      : null,
  );
}

function storage(name, found) {
  if (!found || (found.places.length === 0 && !found.error)) return null;
  const total = found.places.reduce((sum, place) => sum + place.size, 0);
  const rows = found.places.map((place) =>
    make(
      "tr",
      {},
      make("td", { class: "size" }, size(place.size)),
      make("td", {}, make("strong", {}, short(place.folder))),
      make("td", {}, place.what),
      make("td", { class: "age" }, ago(place.used)),
    ),
  );
  const table = (some) => make("table", {}, make("tbody", {}, some));
  const rest = rows.slice(SHOWN_PLACES);
  return make(
    "div",
    { class: "storage" },
    make("h3", {}, "Worth cleaning"),
    make(
      "p",
      { class: found.error ? "error" : "none" },
      found.error ?? `${size(total)} in build output and merged worktrees, read `,
      found.error ? null : ago(found.read_at),
    ),
    table(rows.slice(0, SHOWN_PLACES)),
    rest.length
      ? make(
          "details",
          { id: `storage-${name}` },
          make("summary", {}, `${rest.length} smaller ${rest.length === 1 ? "one" : "ones"}`),
          table(rest),
        )
      : null,
  );
}

const readingsOf = (machines, tool) =>
  machines
    .map(({ name, report }) => ({ name, ...report?.tools?.[tool] }))
    .filter((reading) => reading.read_at);

function problems(tool, readings) {
  const known = readings.map(({ name, error, value }) =>
    error ? `${tool} fails on ${name}: ${error}` : value === null ? `${tool} is not installed on ${name}` : null,
  );
  return known.filter(Boolean).map((text) => make("p", { class: "none" }, `${text}.`));
}

function quotas(machines) {
  const readings = readingsOf(machines, "TokenGauge");
  const logins = readingsOf(machines, "Remuda");
  if (readings.length + logins.length === 0) return null;
  const known = readings.filter(({ value }) => value).sort((a, b) => b.read_at - a.read_at);
  const newest = new Map();
  for (const { value, read_at } of known) {
    for (const row of value.rows) {
      if (!newest.has(row.label)) newest.set(row.label, { ...row, read_at });
    }
  }
  const active = logins.flatMap(({ name, value }) =>
    (value?.credentials ?? []).filter((login) => login.active).map((login) => ({ ...login, machine: name })),
  );
  const cards = [...newest.values()].map((row) => quota(row, active));
  const errors = known[0]?.value.errors.map(({ display }) => make("p", { class: "none" }, `${display}.`));
  return make(
    "section",
    { class: "tools" },
    make("h2", {}, "Quotas"),
    make("div", { class: "quotas" }, cards.filter(Boolean)),
    errors ?? null,
    problems("TokenGauge", readings),
    problems("Remuda", logins),
  );
}

function quota(row, active) {
  const windows = row.overview.filter((window) => window.fraction !== null);
  if (windows.length === 0) return null;
  const used = active
    .filter((login) => login.provider.toLowerCase() === row.label.toLowerCase())
    .map((login) => `${login.label ?? login.name} on ${login.machine}`);
  const cost = row.cost?.monthly_usd;
  return make(
    "article",
    { class: row.stale ? "stale" : undefined },
    make("h3", {}, row.label, " ", make("small", {}, row.plan_label ?? "")),
    make("dl", { class: "facts" }, windows.map(quotaWindow)),
    cost ? make("p", {}, `${dollars(row.cost.today_usd)} today, ${dollars(cost)} this month`) : null,
    used.length ? make("p", {}, `Signed in: ${used.join(", ")}`) : null,
    make("p", { class: "none" }, row.stale ? `Old, ${row.stale_reason ?? "read "} ` : "Read ", ago(row.read_at)),
  );
}

function quotaWindow(window) {
  const pace = window.marker === null ? "" : `, an even pace is ${Math.round(window.marker * 100)}%`;
  const meter = make("meter", {
    class: window.fraction >= 1 ? "low" : undefined,
    min: 0,
    max: 1,
    value: window.fraction,
    "aria-label": window.label,
  });
  return make(
    "div",
    { title: window.tooltip },
    make("dt", {}, window.label),
    make("dd", {}, `${window.value} used`),
    window.reset ? make("dd", { class: "note" }, `resets in ${window.reset}${pace}`) : null,
    meter,
  );
}

const dollars = (value) =>
  `US$${(value ?? 0).toLocaleString("en-US", { maximumFractionDigits: value < 10 ? 2 : 0 })}`;

function models(machines) {
  const readings = readingsOf(machines, "Kiln").filter(({ value, error }) => value || error);
  if (readings.length === 0) return null;
  const groups = readings.map(({ name, value, read_at }) => {
    if (!value) return null;
    const loaded = value.models.filter((model) => model.loaded);
    const broken = Object.entries(value.services).filter(
      ([, service]) => service.running === false || service.health === "unhealthy",
    );
    const idle = value.models.length - loaded.length;
    return make(
      "article",
      {},
      make("h3", {}, name),
      loaded.length
        ? make("ul", {}, loaded.map((model) => make("li", { class: "loaded" }, model.id)))
        : make("p", {}, "No model is loaded."),
      make("p", {}, `${idle} ${idle === 1 ? "other is" : "others are"} installed`),
      broken.map(([service]) => make("p", { class: "error" }, `${service} is down`)),
      make("p", { class: "none" }, "Read ", ago(read_at)),
    );
  });
  return make(
    "section",
    { class: "tools" },
    make("h2", {}, "Models"),
    make("div", { class: "quotas" }, groups),
    problems("Kiln", readings),
  );
}

const WHAT = { missing: "missing", extra: "only there", differs: "differs", unreadable: "cannot be read" };

function setups(compared) {
  const machines = Object.entries(compared?.machines ?? {});
  if (machines.length === 0) return null;
  const { baseline } = compared;
  const isRead = Boolean(compared.baseline_at);
  return make(
    "section",
    { class: "setups" },
    make("h2", {}, "Agent setups"),
    isRead
      ? make("p", {}, "Compared with ", make("strong", {}, baseline), ", read ", ago(compared.baseline_at), ". Nothing is changed.")
      : make("p", {}, baseline ? `${baseline} has not sent its setup yet.` : "Choose the machine to compare with: ", baseline ? null : make("code", {}, "skep hub baseline <machine>")),
    isRead ? machines.map(([name, { at, differences }]) => setup(name, at, differences)) : null,
  );
}

function setup(name, at, differences) {
  const agents = [...new Set(differences.map(({ agent }) => agent))];
  return make(
    "div",
    { class: "setup" },
    make("h3", {}, name, " ", make("small", {}, "read ", ago(at))),
    agents.length === 0 ? make("p", { class: "none" }, "The same.") : null,
    agents.map((agent) => {
      const own = differences.filter((difference) => difference.agent === agent);
      if (!own[0].item) return make("p", {}, `${agent} is ${own[0].what === "extra" ? "only set up there" : "not set up there"}.`);
      return make(
        "details",
        { id: `setup-${name}-${agent}` },
        make("summary", {}, `${agent}: ${own.length} ${own.length === 1 ? "difference" : "differences"}`),
        make("ul", {}, own.map(difference)),
      );
    }),
  );
}

function difference({ item, what, parts, lines }) {
  const side = (value) => value ?? "nothing";
  return make(
    "li",
    {},
    make("strong", {}, item),
    ` ${WHAT[what]}`,
    parts.length || lines.length
      ? make(
          "pre",
          {},
          parts.map((part) => `${part.name}: ${side(part.found)} there, ${side(part.wanted)} wanted\n`),
          lines.map((line) => make(line.startsWith("+ ") ? "ins" : line.startsWith("- ") ? "del" : "span", {}, `${line}\n`)),
        )
      : null,
  );
}

function past(name) {
  const history = view.histories.get(name);
  const title = make("div", { class: "over" }, make("h3", {}, "Highest use"), ranges(name));
  const box = make("div", { class: "past", id: `past-${name}` }, title);
  const known = history?.points.filter(Boolean) ?? [];
  if (known.length === 0) {
    box.append(make("p", { class: "none" }, history ? "Nothing was recorded in this time." : "Reading."));
    return box;
  }
  const { width, height } = CHART;
  const { points, start, end } = history;
  const highest = (key) => Math.max(...known.map((point) => point[key]));
  const shown = SERIES.filter(([key]) => key !== "vram" || highest("vram") > 0);
  const marker = make("line", { class: "marker", y1: 0, y2: height, visibility: "hidden" });
  const when = make("span", { class: "when" });
  const values = shown.map(([key, label]) => {
    const value = make("b");
    return { key, value, node: make("li", {}, make("i", { class: key }), label, " ", value) };
  });
  const rest = () => {
    marker.setAttribute("visibility", "hidden");
    when.textContent = "whole time";
    for (const { key, value } of values) value.textContent = `${Math.round(highest(key) * 100)}%`;
  };
  const read = (event) => {
    const area = chart.getBoundingClientRect();
    const part = Math.min(1, Math.max(0, (event.clientX - area.left) / area.width));
    const index = Math.round(part * (points.length - 1));
    const x = (index / Math.max(1, points.length - 1)) * width;
    marker.setAttribute("x1", x);
    marker.setAttribute("x2", x);
    marker.setAttribute("visibility", "visible");
    const at = new Date((start + ((index + 0.5) / points.length) * (end - start)) * 1000);
    const day = view.hours > 24 ? { weekday: "short", day: "numeric", month: "short" } : {};
    when.textContent = at.toLocaleString("en-GB", { ...day, hour: "2-digit", minute: "2-digit" });
    for (const { key, value } of values) {
      value.textContent = points[index] ? `${Math.round(points[index][key] * 100)}%` : "none";
    }
  };
  const chart = make(
    "svg",
    {
      viewBox: `0 0 ${width} ${height}`,
      preserveAspectRatio: "none",
      role: "img",
      "aria-label": shown.map(([key, label]) => `${label} up to ${Math.round(highest(key) * 100)}%`).join(", "),
      onpointermove: read,
      onpointerleave: rest,
    },
    [0, 0.5, 1].map((part) =>
      make("line", { class: "grid", x1: 0, x2: width, y1: part * height, y2: part * height }),
    ),
    shown.map(([key]) => make("path", { class: key, d: line(points, key, width, height) })),
    marker,
  );
  rest();
  box.append(
    make("ul", { class: "legend" }, make("li", {}, when), values.map(({ node }) => node)),
    make("div", { class: "chart" }, chart, make("span", {}, "100%"), make("span", {}, "50%"), make("span", {}, "0")),
    make("p", { class: "axis" }, make("span", {}, `${span(end - start)} ago`), make("span", {}, "now")),
  );
  return box;
}

setInterval(tick, 1000);
document.addEventListener("visibilitychange", () => document.hidden || refresh());
refresh();
