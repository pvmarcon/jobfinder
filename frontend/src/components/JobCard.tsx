import {
  cleanDirectUrl,
  matchLevelLabel,
  type JobCard as JobCardModel,
  type MatchLevel,
} from '../lib/api';
import { companyInitials, formatShortHost } from '../lib/format';
import { copyJobCard, setAction } from '../state/jobs';
import { BookmarkIcon, CopyIcon, DismissIcon } from './Icons';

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

export function JobCard({ job, selected, onSelect }: JobCardProps) {
  const cleanUrl = cleanDirectUrl(job.url_direct);
  const isSaved = job.action_state === 'saved';
  const isApplied = job.action_state === 'applied';
  const initials = companyInitials(job.company);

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
      <div class="card-avatar-col" aria-hidden="true">
        <div class="company-avatar">
          <span>{initials}</span>
          {job.is_last_24h && (
            <span class="fresh-dot" title="Publicada nas últimas 24h" />
          )}
        </div>
      </div>

      <div class="card-body-col">
        {/* Line 1: Company · Location + right-aligned Match pill */}
        <div class="card-line1">
          <div class="card-author">
            <span class="card-company">{job.company}</span>
            <span class="sep" aria-hidden="true">
              ·
            </span>
            <span class="card-location">{job.location_label}</span>
          </div>
          <div class="card-badges">
            {isApplied && <span class="state-chip">Aplicada</span>}
            {isSaved && !isApplied && <span class="state-chip">Salva</span>}
            <span class={badgeClass(job.match_level)}>
              {matchLevelLabel(job.match_level)}
            </span>
          </div>
        </div>

        {/* Line 2: Job Title (15px, 600, -0.02em, 1-2 line clamp) */}
        <h2 class="card-title">{job.title}</h2>

        {/* Line 3: Req summary • match reason + compact mono meta */}
        <div class="card-line3-wrap">
          <p class="card-line3">
            <span class="req-prefix">Req.:</span> {job.req_summary} •{' '}
            {job.match_reason}
          </p>
          <div class="card-meta" onClick={(e) => e.stopPropagation()}>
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
        </div>

        {/* Line 4: X-style inline action bar */}
        <div class="card-line4" onClick={(e) => e.stopPropagation()}>
          <div class="card-actions-left">
            <button
              type="button"
              class="act-btn"
              aria-pressed={isSaved}
              onClick={() =>
                void setAction(job.id, isSaved ? 'inbox' : 'saved')
              }
            >
              <BookmarkIcon size={14} filled={isSaved} />
              <span>{isSaved ? 'Salva' : 'Salvar'}</span>
            </button>
            <button
              type="button"
              class="act-btn"
              onClick={() => void copyJobCard(job)}
            >
              <CopyIcon size={14} />
              <span>Copiar</span>
            </button>
            <button
              type="button"
              class="act-btn act-dismiss"
              onClick={() => void setAction(job.id, 'dismissed')}
            >
              <DismissIcon size={14} />
              <span>Descartar</span>
            </button>
          </div>

          <a
            class="act-primary"
            href={cleanUrl}
            target="_blank"
            rel="noopener noreferrer"
          >
            Abrir
          </a>
        </div>
      </div>
    </article>
  );
}
