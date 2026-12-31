import { useEffect, useRef, useState } from 'preact/hooks';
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

interface PaletteCommand {
  id: string;
  label: string;
  hint: string;
  active?: boolean;
  run: () => void;
}

function buildCommands(draftQuery: string, close: () => void): PaletteCommand[] {
  const runAndClose = (fn: () => void) => () => {
    fn();
    close();
  };

  const cmds: PaletteCommand[] = [
    {
      id: 'win-24h',
      label: 'Janela: Últimas 24h',
      hint: 'Filtro',
      active: windowFilter.value === '24h',
      run: runAndClose(() => setWindowFilter('24h')),
    },
    {
      id: 'win-7d',
      label: 'Janela: Últimos 7 dias',
      hint: 'Filtro',
      active: windowFilter.value === '7d',
      run: runAndClose(() => setWindowFilter('7d')),
    },
    {
      id: 'scope-all',
      label: 'Região: Todas regiões',
      hint: 'Escopo',
      active: scopeFilter.value === 'all',
      run: runAndClose(() => setScopeFilter('all')),
    },
    {
      id: 'scope-remote',
      label: 'Região: Remoto BR',
      hint: 'Escopo',
      active: scopeFilter.value === 'remote_br',
      run: runAndClose(() => setScopeFilter('remote_br')),
    },
    {
      id: 'scope-marilia',
      label: 'Região: Marília & Região',
      hint: 'Escopo',
      active: scopeFilter.value === 'marilia_region',
      run: runAndClose(() => setScopeFilter('marilia_region')),
    },
    {
      id: 'level-alto',
      label: 'Match: Somente Alto Match',
      hint: 'Nível',
      active: levelFilter.value === 'ALTO',
      run: runAndClose(() =>
        setLevelFilter(levelFilter.value === 'ALTO' ? 'all' : 'ALTO'),
      ),
    },
    {
      id: 'level-all',
      label: 'Match: Todos níveis',
      hint: 'Nível',
      active: levelFilter.value === 'all',
      run: runAndClose(() => setLevelFilter('all')),
    },
    {
      id: 'digest',
      label: 'Copiar Digest mobile completo',
      hint: 'Ação',
      run: runAndClose(() => void copyFullDigest()),
    },
    {
      id: 'theme',
      label: `Alternar Tema (${theme.value === 'dark' ? 'Claro' : 'Escuro'})`,
      hint: 'Tema',
      run: runAndClose(() => toggleTheme()),
    },
  ];

  if (draftQuery.trim()) {
    cmds.unshift({
      id: 'clear-search',
      label: `Limpar busca "${draftQuery.trim()}"`,
      hint: 'Busca',
      run: runAndClose(() => setSearchQuery('')),
    });
  }
  return cmds;
}

export function CommandPalette() {
  const isOpen = paletteOpen.value;
  const inputRef = useRef<HTMLInputElement>(null);
  const [draftQuery, setDraftQuery] = useState(searchQuery.value);
  const [activeIndex, setActiveIndex] = useState(0);

  useEffect(() => {
    if (!isOpen) return;
    setDraftQuery(searchQuery.value);
    setActiveIndex(0);
    const id = window.setTimeout(() => inputRef.current?.focus(), 10);
    return () => window.clearTimeout(id);
  }, [isOpen]);

  useEffect(() => {
    if (!isOpen) return;
    const id = window.setTimeout(() => {
      if (draftQuery !== searchQuery.value) setSearchQuery(draftQuery);
    }, 180);
    return () => window.clearTimeout(id);
  }, [draftQuery, isOpen]);

  if (!isOpen) return null;

  const close = () => {
    paletteOpen.value = false;
  };

  const commands = buildCommands(draftQuery, close);
  const needle = draftQuery.trim().toLowerCase();
  const visible = needle
    ? commands.filter(
        (c) =>
          c.label.toLowerCase().includes(needle) ||
          c.hint.toLowerCase().includes(needle),
      )
    : commands;
  const safeIdx =
    visible.length === 0 ? -1 : Math.min(activeIndex, visible.length - 1);

  return (
    <div
      class="palette-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label="Paleta de comandos e busca"
      onClick={(e) => {
        if (e.target === e.currentTarget) close();
      }}
    >
      <div class="palette-box">
        <div class="palette-input-row">
          <input
            ref={inputRef}
            type="search"
            class="palette-input"
            placeholder="Buscar vaga, empresa, stack ou comando..."
            value={draftQuery}
            onInput={(e) => {
              setDraftQuery(e.currentTarget.value);
              setActiveIndex(0);
            }}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                e.preventDefault();
                close();
              } else if (e.key === 'ArrowDown' && visible.length > 0) {
                e.preventDefault();
                setActiveIndex((i) => (i + 1) % visible.length);
              } else if (e.key === 'ArrowUp' && visible.length > 0) {
                e.preventDefault();
                setActiveIndex((i) => (i - 1 + visible.length) % visible.length);
              } else if (e.key === 'Enter') {
                e.preventDefault();
                const chosen = safeIdx >= 0 ? visible[safeIdx] : undefined;
                if (chosen) chosen.run();
                else {
                  setSearchQuery(draftQuery);
                  close();
                }
              }
            }}
          />
          <button type="button" class="palette-esc" onClick={close}>
            ESC
          </button>
        </div>

        <ul class="palette-list" role="listbox">
          {visible.length === 0 ? (
            <li class="palette-empty">
              Enter para filtrar feed por &ldquo;{draftQuery.trim()}&rdquo;
            </li>
          ) : (
            visible.map((cmd, idx) => (
              <li key={cmd.id}>
                <button
                  type="button"
                  role="option"
                  aria-selected={idx === safeIdx}
                  class={`palette-item${idx === safeIdx ? ' is-active' : ''}`}
                  onMouseEnter={() => setActiveIndex(idx)}
                  onClick={cmd.run}
                >
                  <span>{cmd.label}</span>
                  <span class="mono">
                    {cmd.active ? 'Ativo • ' : ''}
                    {cmd.hint}
                  </span>
                </button>
              </li>
            ))
          )}
        </ul>
      </div>
    </div>
  );
}
