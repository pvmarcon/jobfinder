export type MatchLevel = 'ALTO' | 'MEDIO' | 'BAIXO';

export type LocationScope = 'remote_br' | 'marilia_region' | 'other';

export type WorkMode = 'remote' | 'hybrid' | 'onsite' | 'unknown';

export type ItArea = 'dev' | 'infra_devops' | 'support' | 'data_ai' | 'other_it';

export type UserActionState = 'inbox' | 'saved' | 'applied' | 'dismissed';

export type WindowFilter = '24h' | '7d';
export type ScopeFilter = 'all' | 'remote_br' | 'marilia_region';
export type LevelFilter = 'all' | MatchLevel;

export interface JobCard {
  id: string;
  title: string;
  company: string;
  location_label: string;
  location_scope: LocationScope;
  work_mode: WorkMode;
  area: ItArea;
  match_level: MatchLevel;
  fit_score: number;
  req_summary: string;
  match_reason: string;
  matched_skills: string[];
  url_direct: string;
  source_name: string;
  published_at: string;
  is_last_24h: boolean;
  deadline_label: string | null;
  action_state: UserActionState;
}

export interface ChannelStatus {
  name: string;
  public_url: string;
  last_success_at: string | null;
}

export interface JobsFeedResponse {
  jobs: JobCard[];
  updated_channels: ChannelStatus[];
  empty_24h_message: string | null;
}

export interface JobsQuery {
  window?: WindowFilter;
  scope?: ScopeFilter;
  level?: LevelFilter;
  area?: ItArea;
  q?: string;
}

const TRACKING_PARAMS = new Set([
  'fbclid',
  'gclid',
  'mc_cid',
  'mc_eid',
  'ref',
  'ref_src',
  'source',
  'igshid',
]);

export function cleanDirectUrl(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return '#';
  try {
    const parsed = new URL(trimmed);
    const keys = [...parsed.searchParams.keys()];
    for (const key of keys) {
      const lower = key.toLowerCase();
      if (lower.startsWith('utm_') || TRACKING_PARAMS.has(lower)) {
        parsed.searchParams.delete(key);
      }
    }
    return parsed.toString();
  } catch {
    return trimmed;
  }
}

export function matchLevelLabel(level: MatchLevel): string {
  switch (level) {
    case 'ALTO':
      return 'ALTO';
    case 'MEDIO':
      return 'MÉDIO';
    case 'BAIXO':
      return 'BAIXO';
  }
}

export function formatMobileCard(job: JobCard): string {
  const line1 = `- [${matchLevelLabel(job.match_level)}] ${job.title.trim()} • ${job.company.trim()} (${job.location_label.trim()})`;
  const line2 = `- Req.: ${job.req_summary.trim()} • ${job.match_reason.trim()}`;
  const cleanUrl = cleanDirectUrl(job.url_direct);
  const deadline = job.deadline_label?.trim();
  const line3 = deadline
    ? `- Link: ${cleanUrl} | ${job.source_name.trim()} | Prazo: ${deadline}`
    : `- Link: ${cleanUrl} | ${job.source_name.trim()}`;
  return `${line1}\n${line2}\n${line3}`;
}

export function formatMobileDigest(
  jobs: readonly JobCard[],
  channels: readonly ChannelStatus[],
): string {
  if (jobs.length === 0) {
    const header = 'Sem novidades relevantes nas últimas 24h';
    const lines = channels
      .slice(0, 2)
      .map((ch) => `- ${ch.name} — ${cleanDirectUrl(ch.public_url)}`);
    return lines.length > 0 ? `${header}\n${lines.join('\n')}` : header;
  }
  return jobs.map(formatMobileCard).join('\n\n');
}

function buildJobsQueryString(query: JobsQuery): string {
  const params = new URLSearchParams();
  if (query.window) params.set('window', query.window);
  if (query.scope && query.scope !== 'all') params.set('scope', query.scope);
  if (query.level && query.level !== 'all') params.set('level', query.level);
  if (query.area) params.set('area', query.area);
  const q = query.q?.trim();
  if (q) params.set('q', q);
  const qs = params.toString();
  return qs ? `?${qs}` : '';
}

export async function fetchJobs(
  query: JobsQuery = {},
  signal?: AbortSignal,
): Promise<JobsFeedResponse> {
  const res = await fetch(`/api/jobs${buildJobsQueryString(query)}`, {
    method: 'GET',
    headers: { Accept: 'application/json' },
    signal,
  });
  if (!res.ok) {
    const detail = await res.text().catch(() => '');
    throw new Error(detail || `Erro ao carregar vagas (${res.status})`);
  }
  return (await res.json()) as JobsFeedResponse;
}

export async function fetchDigest(
  query: JobsQuery = {},
  signal?: AbortSignal,
): Promise<string> {
  const res = await fetch(`/api/digest${buildJobsQueryString(query)}`, {
    method: 'GET',
    headers: { Accept: 'text/plain' },
    signal,
  });
  if (!res.ok) {
    throw new Error(`Erro ao gerar digest (${res.status})`);
  }
  return await res.text();
}

export async function postJobAction(
  id: string,
  state: UserActionState,
  dismissReason?: string,
): Promise<void> {
  const res = await fetch(`/api/jobs/${encodeURIComponent(id)}/action`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      state,
      dismiss_reason: dismissReason ?? null,
    }),
  });
  if (!res.ok) {
    const detail = await res.text().catch(() => '');
    throw new Error(detail || `Falha ao atualizar vaga (${res.status})`);
  }
}
