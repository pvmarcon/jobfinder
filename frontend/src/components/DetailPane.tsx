import {
  cleanDirectUrl,
  matchLevelLabel,
  type ItArea,
  type JobCard,
  type MatchLevel,
  type WorkMode,
} from '../lib/api';
import { copyJobCard, setAction } from '../state/jobs';

interface DetailPaneProps {
  job: JobCard | null;
}

function scoreToneClass(level: MatchLevel): string {
  switch (level) {
    case 'ALTO':
      return 'tone-high';
    case 'MEDIO':
      return 'tone-med';
    case 'BAIXO':
      return 'tone-low';
  }
}

function formatWorkMode(mode: WorkMode): string {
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

function formatArea(area: ItArea): string {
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

function formatRelativePublished(iso: string): string {
  const ts = Date.parse(iso);
  if (Number.isNaN(ts)) return iso;
  const diffHours = Math.max(0, Math.floor((Date.now() - ts) / 3_600_000));
  if (diffHours < 1) return 'agora';
  if (diffHours < 24) return `há ${diffHours}h`;
  const diffDays = Math.floor(diffHours / 24);
  return `há ${diffDays}d`;
}

export function DetailPane({ job }: DetailPaneProps) {
  if (!job) {
    return (
      <aside class="detail-pane detail-empty" aria-label="Detalhes da vaga">
        <div class="detail-empty-inner">
          <p class="mono">Nenhuma vaga selecionada</p>
          <p class="detail-muted">
            Selecione uma vaga na lista ou use os atalhos abaixo para navegar.
          </p>
          <div class="kbd-hints">
            <span>
              <kbd>J</kbd>/<kbd>K</kbd> navegar
            </span>
            <span>
              <kbd>⌘K</kbd> comandos
            </span>
          </div>
        </div>
      </aside>
    );
  }

  const cleanUrl = cleanDirectUrl(job.url_direct);
  const clampedScore = Math.max(0, Math.min(100, job.fit_score));
  const isSaved = job.action_state === 'saved';
  const isApplied = job.action_state === 'applied';

  return (
    <aside class="detail-pane" aria-label="Detalhes da vaga">
      <div class="detail-header">
        <div class="detail-badges">
          <span class={`match-badge ${scoreToneClass(job.match_level)}`}>
            {matchLevelLabel(job.match_level)}
          </span>
          <span class="mono">{formatArea(job.area)}</span>
          <span class="mono">{formatWorkMode(job.work_mode)}</span>
          {job.is_last_24h && <span class="fresh-tag">24h</span>}
        </div>

        <h2 class="detail-title">{job.title}</h2>
        <p class="detail-sub">
          <strong>{job.company}</strong> • {job.location_label} •{' '}
          <span class="mono">{formatRelativePublished(job.published_at)}</span>
        </p>
      </div>

      <section class="detail-section">
        <div class="score-row">
          <span class="section-label">Compatibilidade determinística</span>
          <span class="mono score-value">{clampedScore}/100</span>
        </div>
        <div
          class="score-track"
          role="progressbar"
          aria-valuenow={clampedScore}
          aria-valuemin={0}
          aria-valuemax={100}
        >
          <div
            class={`score-fill ${scoreToneClass(job.match_level)}`}
            style={{ width: `${clampedScore}%` }}
          />
        </div>
        <p class="detail-reason">{job.match_reason}</p>
      </section>

      <section class="detail-section">
        <span class="section-label">Resumo de requisitos</span>
        <p class="detail-body">{job.req_summary}</p>
      </section>

      {job.matched_skills.length > 0 && (
        <section class="detail-section">
          <span class="section-label">Skills identificadas</span>
          <div class="skill-chips">
            {job.matched_skills.map((skill) => (
              <span class="skill-chip" key={skill}>
                {skill}
              </span>
            ))}
          </div>
        </section>
      )}

      <section class="detail-section">
        <span class="section-label">Origem &amp; Link direto</span>
        <div class="detail-meta-grid">
          <div>
            <span class="meta-k">Fonte</span>
            <span class="meta-v">{job.source_name}</span>
          </div>
          {job.deadline_label && (
            <div>
              <span class="meta-k">Prazo</span>
              <span class="meta-v">{job.deadline_label}</span>
            </div>
          )}
        </div>
        <a
          class="direct-url-box"
          href={cleanUrl}
          target="_blank"
          rel="noopener noreferrer"
        >
          <span class="mono">{cleanUrl}</span>
          <span class="mono">↗</span>
        </a>
      </section>

      <div class="detail-actions">
        <a
          class="detail-btn detail-btn-primary"
          href={cleanUrl}
          target="_blank"
          rel="noopener noreferrer"
        >
          Abrir vaga
        </a>
        <button
          type="button"
          class="detail-btn"
          aria-pressed={isSaved}
          onClick={() => void setAction(job.id, isSaved ? 'inbox' : 'saved')}
        >
          {isSaved ? 'Salva' : 'Salvar'}
        </button>
        <button
          type="button"
          class="detail-btn"
          aria-pressed={isApplied}
          onClick={() =>
            void setAction(job.id, isApplied ? 'inbox' : 'applied')
          }
        >
          {isApplied ? 'Aplicada ✓' : 'Aplicada'}
        </button>
        <button
          type="button"
          class="detail-btn"
          onClick={() => void setAction(job.id, 'dismissed')}
        >
          Descartar
        </button>
        <button
          type="button"
          class="detail-btn"
          onClick={() => void copyJobCard(job)}
        >
          Copiar bloco
        </button>
      </div>

      <footer class="kbd-hints" aria-label="Atalhos de teclado">
        <span>
          <kbd>J</kbd>/<kbd>K</kbd> navegar
        </span>
        <span>
          <kbd>O</kbd> abrir
        </span>
        <span>
          <kbd>S</kbd> salvar
        </span>
        <span>
          <kbd>X</kbd> descartar
        </span>
        <span>
          <kbd>⌘K</kbd> paleta
        </span>
      </footer>
    </aside>
  );
}
