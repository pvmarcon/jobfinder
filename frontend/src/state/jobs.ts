import { computed, signal } from '@preact/signals';
import {
  fetchDigest,
  fetchJobs,
  formatMobileCard,
  formatMobileDigest,
  postJobAction,
  type ChannelStatus,
  type JobCard,
  type LevelFilter,
  type ScopeFilter,
  type UserActionState,
  type WindowFilter,
} from '../lib/api';

export const jobs = signal<JobCard[]>([]);
export const channels = signal<ChannelStatus[]>([]);
export const emptyMessage = signal<string | null>(null);
export const loading = signal<boolean>(true);
export const error = signal<string | null>(null);
export const selectedId = signal<string | null>(null);

export const windowFilter = signal<WindowFilter>('24h');
export const scopeFilter = signal<ScopeFilter>('all');
export const levelFilter = signal<LevelFilter>('all');
export const searchQuery = signal<string>('');
export const paletteOpen = signal<boolean>(false);
export const mobileSheetOpen = signal<boolean>(false);
export const toast = signal<string | null>(null);

export const selectedJob = computed<JobCard | null>(() => {
  const list = jobs.value;
  if (list.length === 0) return null;
  const current = list.find((item) => item.id === selectedId.value);
  return current ?? list[0] ?? null;
});

let activeAbort: AbortController | null = null;
let requestSeq = 0;
let toastTimer: number | undefined;

export function showToast(message: string): void {
  toast.value = message;
  if (toastTimer !== undefined) {
    window.clearTimeout(toastTimer);
  }
  toastTimer = window.setTimeout(() => {
    toast.value = null;
    toastTimer = undefined;
  }, 2400);
}

export async function loadFeed(): Promise<void> {
  requestSeq += 1;
  const currentSeq = requestSeq;

  if (activeAbort) {
    activeAbort.abort();
  }
  const controller = new AbortController();
  activeAbort = controller;

  loading.value = true;
  error.value = null;

  try {
    const response = await fetchJobs(
      {
        window: windowFilter.value,
        scope: scopeFilter.value,
        level: levelFilter.value,
        q: searchQuery.value,
      },
      controller.signal,
    );

    if (currentSeq !== requestSeq) return;

    jobs.value = response.jobs;
    channels.value = response.updated_channels.slice(0, 2);
    emptyMessage.value = response.empty_24h_message;

    const currentStillExists = response.jobs.some(
      (item) => item.id === selectedId.value,
    );
    if (!currentStillExists) {
      selectedId.value = response.jobs[0]?.id ?? null;
    }
  } catch (err) {
    if (controller.signal.aborted || currentSeq !== requestSeq) return;
    error.value =
      err instanceof Error ? err.message : 'Erro ao conectar com a API.';
  } finally {
    if (currentSeq === requestSeq) {
      loading.value = false;
    }
  }
}

export function setWindowFilter(next: WindowFilter): void {
  if (windowFilter.value === next) return;
  windowFilter.value = next;
  void loadFeed();
}

export function setScopeFilter(next: ScopeFilter): void {
  if (scopeFilter.value === next) return;
  scopeFilter.value = next;
  void loadFeed();
}

export function setLevelFilter(next: LevelFilter): void {
  if (levelFilter.value === next) return;
  levelFilter.value = next;
  void loadFeed();
}

export function setSearchQuery(next: string): void {
  if (searchQuery.value === next) return;
  searchQuery.value = next;
  void loadFeed();
}

export function resetFilters(): void {
  windowFilter.value = '7d';
  scopeFilter.value = 'all';
  levelFilter.value = 'all';
  searchQuery.value = '';
  void loadFeed();
}

export function selectOffset(delta: number): void {
  const list = jobs.value;
  if (list.length === 0) return;
  const idx = list.findIndex((item) => item.id === selectedId.value);
  const start = idx === -1 ? 0 : idx;
  const nextIdx = Math.max(0, Math.min(list.length - 1, start + delta));
  const nextJob = list[nextIdx];
  if (nextJob) {
    selectedId.value = nextJob.id;
  }
}

export async function setAction(
  id: string,
  nextState: UserActionState,
): Promise<void> {
  const prevJobs = jobs.value;
  const prevSelected = selectedId.value;
  const prevEmpty = emptyMessage.value;
  const targetIdx = prevJobs.findIndex((item) => item.id === id);
  if (targetIdx === -1) return;

  if (nextState === 'dismissed') {
    const remaining = prevJobs.filter((item) => item.id !== id);
    jobs.value = remaining;
    if (selectedId.value === id) {
      const fallback = remaining[targetIdx] ?? remaining[targetIdx - 1] ?? null;
      selectedId.value = fallback?.id ?? null;
      mobileSheetOpen.value = false;
    }
    if (remaining.length === 0 && windowFilter.value === '24h') {
      emptyMessage.value = 'Sem novidades relevantes nas últimas 24h';
    }
  } else {
    jobs.value = prevJobs.map((item) =>
      item.id === id ? { ...item, action_state: nextState } : item,
    );
  }

  const labelByState: Record<UserActionState, string> = {
    inbox: 'Movida para caixa',
    saved: 'Vaga salva',
    applied: 'Marcada como aplicada',
    dismissed: 'Vaga descartada',
  };

  try {
    await postJobAction(id, nextState);
    showToast(labelByState[nextState]);
  } catch (err) {
    jobs.value = prevJobs;
    selectedId.value = prevSelected;
    emptyMessage.value = prevEmpty;
    showToast(
      err instanceof Error ? err.message : 'Não foi possível salvar ação',
    );
  }
}

async function writeClipboard(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    // Fall back to execCommand below.
  }
  try {
    const area = document.createElement('textarea');
    area.value = text;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.opacity = '0';
    document.body.appendChild(area);
    area.select();
    const ok = document.execCommand('copy');
    document.body.removeChild(area);
    return ok;
  } catch {
    return false;
  }
}

export async function copyJobCard(job: JobCard): Promise<void> {
  const ok = await writeClipboard(formatMobileCard(job));
  showToast(ok ? 'Bloco 3 linhas copiado' : 'Falha ao copiar');
}

export async function copyFullDigest(): Promise<void> {
  let digestText: string;
  try {
    digestText = await fetchDigest({
      window: windowFilter.value,
      scope: scopeFilter.value,
      level: levelFilter.value,
      q: searchQuery.value,
    });
  } catch {
    digestText = formatMobileDigest(jobs.value, channels.value);
  }
  const ok = await writeClipboard(digestText);
  showToast(ok ? 'Digest completo copiado' : 'Falha ao copiar digest');
}
