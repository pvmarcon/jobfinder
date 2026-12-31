import { useEffect } from 'preact/hooks';
import { CommandPalette } from './components/CommandPalette';
import { DetailPane } from './components/DetailPane';
import { EmptyState } from './components/EmptyState';
import { JobCard } from './components/JobCard';
import { handleGlobalKeyDown } from './lib/shortcuts';
import { initTheme, theme, toggleTheme } from './state/filters';
import {
  channels,
  copyFullDigest,
  emptyMessage,
  error,
  jobs,
  levelFilter,
  loadFeed,
  loading,
  paletteOpen,
  resetFilters,
  scopeFilter,
  searchQuery,
  selectedId,
  selectedJob,
  setLevelFilter,
  setScopeFilter,
  setSearchQuery,
  setWindowFilter,
  toast,
  windowFilter,
} from './state/jobs';

export function App() {
  useEffect(() => {
    initTheme();
    void loadFeed();
    window.addEventListener('keydown', handleGlobalKeyDown);
    return () => window.removeEventListener('keydown', handleGlobalKeyDown);
  }, []);

  useEffect(() => {
    const id = selectedId.value;
    if (!id) return;
    document
      .querySelector(`[data-job-id="${CSS.escape(id)}"]`)
      ?.scrollIntoView({ block: 'nearest' });
  }, [selectedId.value]);

  const activeJobs = jobs.value;
  const activeJob = selectedJob.value;
  const isLoading = loading.value;
  const errText = error.value;
  const hasFilters =
    scopeFilter.value !== 'all' ||
    levelFilter.value !== 'all' ||
    searchQuery.value.trim() !== '';

  return (
    <div class="shell">
      <header class="topbar">
        <div class="brand">
          <h1>JobFinder</h1>
          <span class="mono brand-subtitle">estágio • ti</span>
          {!isLoading && <span class="count-pill mono">{activeJobs.length}</span>}
        </div>
        <div class="topbar-actions">
          <button
            type="button"
            class="pill-btn"
            onClick={() => (paletteOpen.value = true)}
            aria-label="Abrir busca e comandos"
          >
            <span class="hide-sm">Buscar</span>
            <kbd class="kbd-inline">⌘K</kbd>
          </button>
          <button type="button" class="pill-btn" onClick={() => void copyFullDigest()}>
            Digest
          </button>
          <button
            type="button"
            class="pill-btn"
            onClick={toggleTheme}
            aria-label="Alternar tema"
          >
            {theme.value === 'dark' ? 'Light' : 'Dark'}
          </button>
        </div>
      </header>

      <nav class="filters" aria-label="Filtros de vagas">
        <button
          type="button"
          class="pill-btn"
          aria-pressed={windowFilter.value === '24h'}
          onClick={() => setWindowFilter('24h')}
        >
          Últimas 24h
        </button>
        <button
          type="button"
          class="pill-btn"
          aria-pressed={windowFilter.value === '7d'}
          onClick={() => setWindowFilter('7d')}
        >
          Últimos 7 dias
        </button>
        <span class="filter-sep" aria-hidden="true" />
        <button
          type="button"
          class="pill-btn"
          aria-pressed={scopeFilter.value === 'all'}
          onClick={() => setScopeFilter('all')}
        >
          Todas
        </button>
        <button
          type="button"
          class="pill-btn"
          aria-pressed={scopeFilter.value === 'remote_br'}
          onClick={() => setScopeFilter('remote_br')}
        >
          Remoto BR
        </button>
        <button
          type="button"
          class="pill-btn"
          aria-pressed={scopeFilter.value === 'marilia_region'}
          onClick={() => setScopeFilter('marilia_region')}
        >
          Marília &amp; Região
        </button>
        <span class="filter-sep" aria-hidden="true" />
        <button
          type="button"
          class="pill-btn"
          aria-pressed={levelFilter.value === 'all'}
          onClick={() => setLevelFilter('all')}
        >
          Todos níveis
        </button>
        <button
          type="button"
          class="pill-btn"
          aria-pressed={levelFilter.value === 'ALTO'}
          onClick={() => setLevelFilter('ALTO')}
        >
          ALTO
        </button>
        <button
          type="button"
          class="pill-btn"
          aria-pressed={levelFilter.value === 'MEDIO'}
          onClick={() => setLevelFilter('MEDIO')}
        >
          MÉDIO
        </button>
        <button
          type="button"
          class="pill-btn"
          aria-pressed={levelFilter.value === 'BAIXO'}
          onClick={() => setLevelFilter('BAIXO')}
        >
          BAIXO
        </button>
        {searchQuery.value.trim() && (
          <button
            type="button"
            class="pill-btn"
            onClick={() => setSearchQuery('')}
          >
            Busca: &ldquo;{searchQuery.value.trim()}&rdquo; ×
          </button>
        )}
      </nav>

      <main class="workspace">
        <section class="feed-col" aria-label="Lista de vagas">
          {errText && (
            <div class="error-box" role="alert">
              <span class="mono">{errText}</span>
              <button type="button" class="pill-btn" onClick={() => void loadFeed()}>
                Tentar novamente
              </button>
            </div>
          )}
          {isLoading && activeJobs.length === 0 ? (
            <div class="skeleton-list" aria-busy="true" aria-label="Carregando">
              {[0, 1, 2, 3].map((idx) => (
                <div class="skeleton-card" key={idx} />
              ))}
            </div>
          ) : activeJobs.length === 0 ? (
            <EmptyState
              windowFilter={windowFilter.value}
              channels={channels.value}
              emptyMessage={emptyMessage.value}
              hasActiveFilters={hasFilters}
              onSwitchTo7d={() => setWindowFilter('7d')}
              onResetFilters={resetFilters}
            />
          ) : (
            <div class="feed-list">
              {activeJobs.map((job) => (
                <JobCard
                  key={job.id}
                  job={job}
                  selected={activeJob?.id === job.id}
                  onSelect={(id) => (selectedId.value = id)}
                />
              ))}
            </div>
          )}
        </section>
        <DetailPane job={activeJob} />
      </main>

      <CommandPalette />
      {toast.value && (
        <div class="toast mono" role="status" aria-live="polite">
          {toast.value}
        </div>
      )}
    </div>
  );
}
