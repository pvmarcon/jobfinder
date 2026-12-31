import { signal } from '@preact/signals';

export type ThemeMode = 'dark' | 'light';

const THEME_STORAGE_KEY = 'jobfinder-theme';

function readInitialTheme(): ThemeMode {
  try {
    const saved = localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === 'light' || saved === 'dark') {
      return saved;
    }
  } catch {
    // Ignore storage access errors in restricted contexts.
  }
  return 'dark';
}

export const theme = signal<ThemeMode>(readInitialTheme());

function applyTheme(next: ThemeMode): void {
  document.documentElement.setAttribute('data-theme', next);
  const meta = document.querySelector('meta[name="theme-color"]');
  if (meta) {
    meta.setAttribute('content', next === 'dark' ? '#0A0A0C' : '#FAFAFA');
  }
}

export function initTheme(): void {
  applyTheme(theme.value);
}

export function toggleTheme(): void {
  const next: ThemeMode = theme.value === 'dark' ? 'light' : 'dark';
  theme.value = next;
  applyTheme(next);
  try {
    localStorage.setItem(THEME_STORAGE_KEY, next);
  } catch {
    // Ignore storage access errors.
  }
}
