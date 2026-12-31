import { useEffect } from 'preact/hooks';
import { CommandPalette } from './components/CommandPalette';
import { DetailPane } from './components/DetailPane';
import { EmptyState } from './components/EmptyState';
import { JobCard } from './components/JobCard';
import { MobileHeader } from './components/MobileHeader';
import { MobileSheet } from './components/MobileSheet';
import { SidebarNav } from './components/SidebarNav';
import { formatFilterSummary } from './lib/format';
import { handleGlobalKeyDown } from './lib/shortcuts';
import { initTheme } from './state/filters';
import {
  channels,
  emptyMessage,
  error,
  jobs,
  levelFilter,
  loadFeed,
  loading,
  mobileSheetOpen,
  resetFilters,
  scopeFilter,
  searchQuery,
  selectedId,
  selectedJob,
  setWindowFilter,
  toast,
  windowFilter,
} from './state/jobs';

export function App() {
  useEffect(() => {
    initTheme();
    void loadFeed();
    window.addEventListener('keydown', handleGlobalKeyDown);
    const mq = window.matchMedia('(min-width: 1024px)');
    const onMqChange = (e: MediaQueryListEvent) => {
      if (e.matches) mobileSheetOpen.value = false;
    };
    mq.addEventListener('change', onMqChange);
    return () => {
      window.removeEventListener('keydown', handleGlobalKeyDown);
      mq.removeEventListener('change', onMqChange);
    };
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

  const handleSelectJob = (id: string) => {
    selectedId.value = id;
    if (window.innerWidth < 1024) {
      mobileSheetOpen.value = true;
    }
  };

  const filterSummary = formatFilterSummary(
    windowFilter.value,
    scopeFilter.value,
    levelFilter.value,
  );

  return (
    <div class="shell">
      <MobileHeader jobCount={activeJobs.length} loading={isLoading} />

      <main class="workspace">
        <SidebarNav jobCount={activeJobs.length} loading={isLoading} />

        <section class="feed-col" aria-label="Lista de vagas">
          <div class="feed-header">
            <span class="feed-summary">{filterSummary}</span>
            <span class="mono feed-count">
              {isLoading
                ? 'Atualizando...'
                : `${activeJobs.length} ${activeJobs.length === 1 ? 'vaga' : 'vagas'}`}
            </span>
          </div>

          {errText && (
            <div class="error-box" role="alert">
              <span class="mono">{errText}</span>
              <button
                type="button"
                class="pill-btn"
                onClick={() => void loadFeed()}
              >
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
                  onSelect={handleSelectJob}
                />
              ))}
            </div>
          )}
        </section>

        <DetailPane job={activeJob} />
      </main>

      <MobileSheet
        job={activeJob}
        open={mobileSheetOpen.value}
        onClose={() => (mobileSheetOpen.value = false)}
      />
      <CommandPalette />
      {toast.value && (
        <div class="toast mono" role="status" aria-live="polite">
          {toast.value}
        </div>
      )}
    </div>
  );
}
