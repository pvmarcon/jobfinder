import { cleanDirectUrl } from './api';
import {
  mobileSheetOpen,
  paletteOpen,
  selectOffset,
  selectedJob,
  setAction,
} from '../state/jobs';

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return (
    tag === 'INPUT' ||
    tag === 'TEXTAREA' ||
    tag === 'SELECT' ||
    target.isContentEditable
  );
}

export function handleGlobalKeyDown(e: KeyboardEvent): void {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault();
    paletteOpen.value = !paletteOpen.value;
    return;
  }

  if (e.key === 'Escape') {
    if (paletteOpen.value) {
      e.preventDefault();
      paletteOpen.value = false;
      return;
    }
    if (mobileSheetOpen.value) {
      e.preventDefault();
      mobileSheetOpen.value = false;
      return;
    }
  }

  if (paletteOpen.value || isTypingTarget(e.target)) return;

  const key = e.key.toLowerCase();
  if (e.key === '/') {
    e.preventDefault();
    paletteOpen.value = true;
    return;
  }

  if (key === 'j' || e.key === 'ArrowDown') {
    e.preventDefault();
    selectOffset(1);
  } else if (key === 'k' || e.key === 'ArrowUp') {
    e.preventDefault();
    selectOffset(-1);
  } else if (key === 'o') {
    const current = selectedJob.value;
    if (current) {
      e.preventDefault();
      window.open(
        cleanDirectUrl(current.url_direct),
        '_blank',
        'noopener,noreferrer',
      );
    }
  } else if (key === 's') {
    const current = selectedJob.value;
    if (current) {
      e.preventDefault();
      const next = current.action_state === 'saved' ? 'inbox' : 'saved';
      void setAction(current.id, next);
    }
  } else if (key === 'x') {
    const current = selectedJob.value;
    if (current) {
      e.preventDefault();
      void setAction(current.id, 'dismissed');
    }
  }
}
