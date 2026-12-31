import {
  cleanDirectUrl,
  matchLevelLabel,
  type JobCard as JobCardModel,
  type MatchLevel,
} from '../lib/api';
import { copyJobCard, setAction } from '../state/jobs';

interface JobCardProps {
  job: JobCardModel;
  selected: boolean;
  onSelect: (id: string) => void;
}

function badgeClass(level: MatchLevel): string {
  switch (level) {
    case 'ALTO':
      return 'match-badge match-high';
    case 'MEDIO':
      return 'match-badge match-med';
    case 'BAIXO':
      return 'match-badge match-low';
  }
}

function formatShortHost(rawUrl: string): string {
  try {
    const u = new URL(rawUrl);
    return u.hostname.replace(/^www\./, '');
  } catch {
    return rawUrl;
  }
}

export function JobCard({ job, selected, onSelect }: JobCardProps) {
  const cleanUrl = cleanDirectUrl(job.url_direct);
  const isSaved = job.action_state === 'saved';
  const isApplied = job.action_state === 'applied';

  return (
    <article
      class={`job-card${selected ? ' is-selected' : ''}`}
      data-job-id={job.id}
      tabIndex={0}
      aria-selected={selected}
      onClick={() => onSelect(job.id)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' && e.target === e.currentTarget) {
          onSelect(job.id);
        }
      }}
    >
      {/* Line 1: Match badge + Title + 24h freshness indicator */}
      <div class="card-line1">
        <span class={badgeClass(job.match_level)}>
          {matchLevelLabel(job.match_level)}
        </span>
        <h2 class="card-title">{job.title}</h2>
        {job.is_last_24h && (
          <span class="fresh-tag" title="Publicada nas últimas 24h">
            24h
          </span>
        )}
      </div>

      {/* Line 2: Company • Location */}
      <div class="card-line2">
        <span class="card-company">{job.company}</span>
        <span class="sep" aria-hidden="true">
          •
        </span>
        <span class="card-location">{job.location_label}</span>
        {isApplied && <span class="state-chip">Aplicada</span>}
        {isSaved && !isApplied && <span class="state-chip">Salva</span>}
      </div>

      {/* Line 3: Req summary • match reason */}
      <p class="card-line3">
        <span class="req-prefix">Req.:</span> {job.req_summary} •{' '}
        {job.match_reason}
      </p>

      {/* Line 4: Clean direct link + Source + Deadline + Quick actions */}
      <div
        class="card-line4"
        onClick={(e) => e.stopPropagation()}
      >
        <div class="card-meta">
          <a
            class="meta-link"
            href={cleanUrl}
            target="_blank"
            rel="noopener noreferrer"
            title={cleanUrl}
          >
            {formatShortHost(cleanUrl)}
          </a>
          <span class="sep" aria-hidden="true">
            |
          </span>
          <span class="meta-source">{job.source_name}</span>
          {job.deadline_label && (
            <>
              <span class="sep" aria-hidden="true">
                |
              </span>
              <span class="meta-deadline">Prazo: {job.deadline_label}</span>
            </>
          )}
        </div>

        <div class="card-actions">
          <a
            class="act-btn act-primary"
            href={cleanUrl}
            target="_blank"
            rel="noopener noreferrer"
          >
            Abrir
          </a>
          <button
            type="button"
            class="act-btn"
            aria-pressed={isSaved}
            onClick={() =>
              void setAction(job.id, isSaved ? 'inbox' : 'saved')
            }
          >
            {isSaved ? 'Salva' : 'Salvar'}
          </button>
          <button
            type="button"
            class="act-btn act-dismiss"
            onClick={() => void setAction(job.id, 'dismissed')}
          >
            Descartar
          </button>
          <button
            type="button"
            class="act-btn"
            onClick={() => void copyJobCard(job)}
          >
            Copiar
          </button>
        </div>
      </div>
    </article>
  );
}
