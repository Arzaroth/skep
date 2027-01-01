export interface Card { name: string; total: number; free: number }
export interface Disk {
  folder: string;
  total: number;
  free: number;
  kept: number | null;
  error: string | null;
}
export interface Held { name: string; ram: number }
export interface Reserved { until: number; whole: boolean; ram: number; vram: number; cpus: number }
export interface Job {
  pid: number;
  started?: string | null;
  program: string;
  folder: string;
  state: string;
  since: number | null;
  ram: number;
  ram_used: number;
  why: string;
}
export interface Ended {
  program: string;
  project: string;
  at: number;
  seconds: number;
  asked: number;
  peak: number;
  killed: boolean;
}
export interface CleanupTarget { path: string; stamp: string; size: number }
export interface Place { folder: string; what: string; size: number; used: number; targets?: CleanupTarget[] }
export interface Storage { places: Place[]; error: string | null; read_at: number }
export interface Tool<Value> { read_at: number; error: string | null; value: Value | null }

export interface QuotaWindow {
  label: string;
  value: string;
  fraction: number | null;
  marker: number | null;
  reset: string | null;
  tooltip?: string;
}
export interface QuotaRow {
  label: string;
  plan_label: string | null;
  stale: boolean;
  stale_reason: string | null;
  overview: QuotaWindow[];
  cost: { today_usd: number | null; monthly_usd: number | null } | null;
}
export interface TokenGauge { profiles?: Record<string, string>; rows: QuotaRow[]; errors: { display: string }[] }
export interface ByModel { model: string; tokens: number; usd: number }
export interface ByDevice { label: string; tokens: number; usd: number }
export interface Day { date: string; tokens: number; usd: number; by_model: ByModel[]; by_device: ByDevice[] }
export interface Series {
  id: string;
  points: { key: string; fraction: number; usd: string; tokens: string; partial: boolean }[];
}
export interface Account {
  label: string;
  cost: { weekly_history: Day[] | null; monthly_models: ByModel[] | null; by_device: ByDevice[] | null } | null;
  history: { series: Series[] } | null;
}
export interface Course { profile?: string; machine: string; account: string; window: string; points: { at: number; used: number }[] }
export interface Trail { profile: string; window: string; points: Course["points"] }
export interface Usage { now: number; machines: Record<string, Tool<{ rows: Account[]; trails?: Trail[] }>>; limits: Course[] }
export interface Login { name: string; label: string | null; provider: string; active: boolean }
export interface Remuda { credentials: Login[] }
export interface Kiln {
  models: { id: string; runtime?: string; loaded: boolean | null; configured?: boolean }[];
  services: Record<string, { running?: boolean; health?: string }>;
}
export interface Tools { TokenGauge?: Tool<TokenGauge>; Remuda?: Tool<Remuda>; Kiln?: Tool<Kiln> }

export interface Report {
  device?: string | null;
  platform?: { os: string; arch: string } | null;
  controls?: boolean | null;
  cleanup?: boolean;
  paused?: boolean;
  require_ac?: boolean;
  report_ms?: number | null;
  vitals?: {
    cpu_c: number | null;
    gpu_c: number | null;
    connection: string | null;
    t3: { running: number; waiting: number } | null;
  } | null;
  power?: { source: string; battery: number | null; battery_watts: number | null; gpu_watts: number | null; uptime: number | null } | null;
  takes?: { projects: string[]; ram: number | null; cpus: number | null } | null;
  error: string | null;
  threads: number;
  processor: number;
  ram_total: number;
  ram_free: number;
  ram_kept: number;
  disk_kept: number;
  cards: Card[];
  disks: Disk[];
  held: Held[];
  reserved: Reserved | null;
  jobs: Job[];
  ended: Ended[];
  tools: Tools;
  storage: Storage | null;
}
export interface Point { ram: number; processor: number; vram: number }
export interface Sharing { disabled: boolean; projects: string[] | null }
export interface Placement { enabled: boolean; balance: boolean; workers: string[]; projects: string[]; tasks: string[] }
export interface Machine { symbol?: string; placement_revision?: number; placement?: Placement | null; sharing?: Sharing | null; allowed?: string[]; name: string; seen: number; report: Report | null; peak: Point | null }
export interface Alert { title: string; detail: string; since: number; is_urgent: boolean; machine: string | null }
export interface State { now: number; machines: Machine[]; attention: Alert[] }
export interface History { start: number; end: number; points: (Point | null)[] }
export interface DriftRule { machine: string; agent: string; item: string; platform: string; fingerprint: string }
export interface Difference {
  fingerprint?: string;
  agent: string;
  item?: string | null;
  what: "missing" | "extra" | "differs" | "unreadable";
  parts: { name: string; found: string | null; wanted: string | null }[];
  lines: string[];
}
export interface SetupFile { agent: string; item: string; unreadable: boolean; shared?: boolean }
export interface SetupInventory { environment?: Record<string, string>; files: SetupFile[]; repositories: Record<string, Record<string, string>> }
export interface Setups {
  rules?: DriftRule[];
  inventory?: Record<string, SetupInventory>;
  baseline: string | null;
  baseline_at: number | null;
  baseline_agents: string[];
  machines: Record<string, { at: number; agents: string[]; differences: Difference[] }>;
}
