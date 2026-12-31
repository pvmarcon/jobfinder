import type {
  ItArea,
  LevelFilter,
  MatchLevel,
  ScopeFilter,
  WindowFilter,
  WorkMode,
} from './api';

export function companyInitials(company: string): string {
  const words = company
    .replace(/[^\p{L}\p{N}\s]/gu, ' ')
    .trim()
    .split(/\s+/)
    .filter((w) => w.length > 0);
  if (words.length === 0) return 'JF';
  const first = words[0] ?? '';
  if (words.length === 1) {
    return first.slice(0, 2).toUpperCase();
  }
  const second = words.find((w, idx) => idx > 0 && w.length > 2) ?? words[1] ?? '';
  return `${first.charAt(0)}${second.charAt(0)}`.toUpperCase();
}

export function formatShortHost(rawUrl: string): string {
  try {
    const u = new URL(rawUrl);
    return u.hostname.replace(/^www\./, '');
  } catch {
    return rawUrl;
  }
}

export function scoreToneClass(level: MatchLevel): string {
  switch (level) {
    case 'ALTO':
      return 'tone-high';
    case 'MEDIO':
      return 'tone-med';
    case 'BAIXO':
      return 'tone-low';
  }
}

export function formatWorkMode(mode: WorkMode): string {
  switch (mode) {
    case 'remote':
      return 'Remoto';
    case 'hybrid':
      return 'Híbrido';
    case 'onsite':
      return 'Presencial';
    case 'unknown':
      return 'A confirmar';
  }
}

export function formatArea(area: ItArea): string {
  switch (area) {
    case 'dev':
      return 'Desenvolvimento';
    case 'infra_devops':
      return 'Infra / DevOps';
    case 'support':
      return 'Suporte TI';
    case 'data_ai':
      return 'Dados / IA';
    case 'other_it':
      return 'TI Geral';
  }
}

export function formatRelativePublished(iso: string): string {
  const ts = Date.parse(iso);
  if (Number.isNaN(ts)) return iso;
  const diffHours = Math.max(0, Math.floor((Date.now() - ts) / 3_600_000));
  if (diffHours < 1) return 'agora';
  if (diffHours < 24) return `há ${diffHours}h`;
  const diffDays = Math.floor(diffHours / 24);
  return `há ${diffDays}d`;
}

export function formatFilterSummary(
  win: WindowFilter,
  scope: ScopeFilter,
  level: LevelFilter,
): string {
  const winLabel = win === '24h' ? 'Últimas 24h' : 'Últimos 7 dias';
  const scopeLabel =
    scope === 'all'
      ? 'Todas regiões'
      : scope === 'remote_br'
        ? 'Remoto BR'
        : 'Marília & Região';
  const parts = [winLabel, scopeLabel];
  if (level !== 'all') {
    parts.push(`Match ${level === 'MEDIO' ? 'MÉDIO' : level}`);
  }
  return parts.join(' · ');
}
