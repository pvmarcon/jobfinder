import { cleanDirectUrl, type ChannelStatus, type WindowFilter } from '../lib/api';

interface EmptyStateProps {
  windowFilter: WindowFilter;
  channels: readonly ChannelStatus[];
  emptyMessage: string | null;
  hasActiveFilters: boolean;
  onSwitchTo7d: () => void;
  onResetFilters: () => void;
}

export function EmptyState({
  windowFilter,
  channels,
  emptyMessage,
  hasActiveFilters,
  onSwitchTo7d,
  onResetFilters,
}: EmptyStateProps) {
  const visibleChannels = channels.slice(0, 2);
  const heading =
    windowFilter === '24h'
      ? (emptyMessage ?? 'Sem novidades relevantes nas últimas 24h')
      : 'Nenhuma vaga encontrada nos últimos 7 dias';

  return (
    <section class="empty-box" aria-live="polite">
      <h2>{heading}</h2>
      <p class="mono">
        {windowFilter === '24h'
          ? 'Monitoramento determinístico ativo • tente ampliar para 7 dias'
          : 'Tente limpar os filtros ou conferir os canais atualizados'}
      </p>

      {visibleChannels.length > 0 && (
        <ul class="channel-list" aria-label="Canais atualizados recentemente">
          {visibleChannels.map((ch) => {
            const url = cleanDirectUrl(ch.public_url);
            return (
              <li key={ch.public_url}>
                <a
                  class="channel-link"
                  href={url}
                  target="_blank"
                  rel="noopener noreferrer"
                >
                  <span>{ch.name}</span>
                  <span class="mono">Abrir ↗</span>
                </a>
              </li>
            );
          })}
        </ul>
      )}

      <div class="empty-actions">
        {windowFilter === '24h' ? (
          <button
            type="button"
            class="pill-btn pill-primary"
            onClick={onSwitchTo7d}
          >
            Ver Últimos 7 dias
          </button>
        ) : hasActiveFilters ? (
          <button
            type="button"
            class="pill-btn pill-primary"
            onClick={onResetFilters}
          >
            Limpar filtros
          </button>
        ) : null}
      </div>
    </section>
  );
}
