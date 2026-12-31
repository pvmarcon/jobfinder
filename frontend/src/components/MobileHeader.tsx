import { theme, toggleTheme } from '../state/filters';
import {
  copyFullDigest,
  levelFilter,
  paletteOpen,
  scopeFilter,
  searchQuery,
  setLevelFilter,
  setScopeFilter,
  setSearchQuery,
  setWindowFilter,
  windowFilter,
} from '../state/jobs';

interface MobileHeaderProps {
  jobCount: number;
  loading: boolean;
}

export function MobileHeader({ jobCount, loading }: MobileHeaderProps) {
  return (
    <>
      <header class="topbar">
        <div class="brand">
          <h1>JobFinder</h1>
          <span class="mono brand-subtitle">estágio · ti</span>
          {!loading && <span class="count-pill mono">{jobCount}</span>}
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
          <button
            type="button"
            class="pill-btn"
            onClick={() => void copyFullDigest()}
          >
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
    </>
  );
}
