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
import { CopyIcon, MoonIcon, SearchIcon, SunIcon } from './Icons';

interface SidebarNavProps {
  jobCount: number;
  loading: boolean;
}

export function SidebarNav({ jobCount, loading }: SidebarNavProps) {
  const activeQuery = searchQuery.value.trim();

  return (
    <aside class="sidebar-rail" aria-label="Navegação e filtros">
      <div class="sidebar-brand">
        <div class="sidebar-brand-row">
          <span class="sidebar-logo">JobFinder</span>
          {!loading && <span class="count-pill mono">{jobCount}</span>}
        </div>
        <span class="mono sidebar-subtitle">estágio · ti</span>
      </div>

      <button
        type="button"
        class="sidebar-search-pill"
        onClick={() => (paletteOpen.value = true)}
        aria-label="Abrir busca e comandos"
      >
        <span class="sidebar-search-left">
          <SearchIcon size={14} />
          <span>Buscar</span>
        </span>
        <kbd class="kbd-inline">⌘K</kbd>
      </button>

      {activeQuery && (
        <button
          type="button"
          class="sidebar-query-chip"
          onClick={() => setSearchQuery('')}
          title="Limpar busca"
        >
          <span class="truncate">“{activeQuery}”</span>
          <span class="mono">×</span>
        </button>
      )}

      <nav class="sidebar-groups" aria-label="Filtros laterais">
        <div class="sidebar-group">
          <span class="sidebar-label">Janela</span>
          <button
            type="button"
            class="rail-item"
            aria-pressed={windowFilter.value === '24h'}
            onClick={() => setWindowFilter('24h')}
          >
            <span>24h</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
          <button
            type="button"
            class="rail-item"
            aria-pressed={windowFilter.value === '7d'}
            onClick={() => setWindowFilter('7d')}
          >
            <span>7 dias</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
        </div>

        <div class="sidebar-group">
          <span class="sidebar-label">Região</span>
          <button
            type="button"
            class="rail-item"
            aria-pressed={scopeFilter.value === 'all'}
            onClick={() => setScopeFilter('all')}
          >
            <span>Todas</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
          <button
            type="button"
            class="rail-item"
            aria-pressed={scopeFilter.value === 'remote_br'}
            onClick={() => setScopeFilter('remote_br')}
          >
            <span>Remoto BR</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
          <button
            type="button"
            class="rail-item"
            aria-pressed={scopeFilter.value === 'marilia_region'}
            onClick={() => setScopeFilter('marilia_region')}
          >
            <span>Marília &amp; Região</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
        </div>

        <div class="sidebar-group">
          <span class="sidebar-label">Match</span>
          <button
            type="button"
            class="rail-item"
            aria-pressed={levelFilter.value === 'all'}
            onClick={() => setLevelFilter('all')}
          >
            <span>Todos</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
          <button
            type="button"
            class="rail-item"
            aria-pressed={levelFilter.value === 'ALTO'}
            onClick={() => setLevelFilter('ALTO')}
          >
            <span>ALTO</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
          <button
            type="button"
            class="rail-item"
            aria-pressed={levelFilter.value === 'MEDIO'}
            onClick={() => setLevelFilter('MEDIO')}
          >
            <span>MÉDIO</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
          <button
            type="button"
            class="rail-item"
            aria-pressed={levelFilter.value === 'BAIXO'}
            onClick={() => setLevelFilter('BAIXO')}
          >
            <span>BAIXO</span>
            <span class="rail-dot" aria-hidden="true" />
          </button>
        </div>
      </nav>

      <div class="sidebar-footer">
        <button
          type="button"
          class="rail-theme-btn"
          onClick={toggleTheme}
          aria-label="Alternar tema"
        >
          {theme.value === 'dark' ? (
            <>
              <SunIcon size={15} />
              <span>Tema claro</span>
            </>
          ) : (
            <>
              <MoonIcon size={15} />
              <span>Tema escuro</span>
            </>
          )}
        </button>

        <button
          type="button"
          class="sidebar-digest-cta"
          onClick={() => void copyFullDigest()}
        >
          <CopyIcon size={15} />
          <span>Copiar Digest</span>
        </button>
      </div>
    </aside>
  );
}
