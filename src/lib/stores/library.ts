import { derived, get, writable } from 'svelte/store';
import { errorMessage } from '../api/errors';
import {
  cancelScan,
  onScanFinished,
  onScanProgress,
  startScan,
  type ScanProgress,
  type ScanSummary,
} from '../api/scanner';
import {
  getTrackCount,
  getTracks,
  type Track,
  type TrackSort,
  type TrackSortField,
} from '../api/tracks';
import { musicFolder } from './settings';

export const PAGE_SIZE = 100;
const SEARCH_DEBOUNCE_MS = 250;

export const tracks = writable<Track[]>([]);
export const totalTracks = writable(0);
export const isLoadingTracks = writable(false);
export const libraryNotice = writable<string | null>(null);
export const searchText = writable('');
export const activeQuery = writable('');
export const sort = writable<TrackSort>('title_asc');
export const page = writable(0);
export const totalPages = derived(totalTracks, ($totalTracks) =>
  Math.max(1, Math.ceil($totalTracks / PAGE_SIZE)),
);

export type ScanPhase = 'idle' | 'scanning' | 'cancelling';
export const scanPhase = writable<ScanPhase>('idle');
export const scanProgress = writable<ScanProgress | null>(null);
export const scanSummary = writable<ScanSummary | null>(null);

let initialized = false;
let searchTimer: ReturnType<typeof setTimeout> | undefined;
let loadToken = 0;

export async function initializeLibrary(): Promise<void> {
  if (initialized) {
    return;
  }
  initialized = true;

  try {
    await onScanProgress((progress) => {
      scanProgress.set(progress);
      if (get(scanPhase) === 'idle') {
        scanPhase.set('scanning');
      }
    });
    await onScanFinished((summary) => {
      scanPhase.set('idle');
      scanProgress.set(null);
      scanSummary.set(summary);
      libraryNotice.set(summary.error === null ? null : `Scan failed: ${summary.error}`);
      page.set(0);
      void loadTracks();
    });
  } catch (error) {
    libraryNotice.set(`Could not listen for scan progress. ${errorMessage(error)}`);
  }

  await loadTracks();
}

export function updateSearchText(value: string): void {
  searchText.set(value);
  if (searchTimer !== undefined) {
    clearTimeout(searchTimer);
  }

  searchTimer = setTimeout(() => {
    activeQuery.set(value.trim());
    page.set(0);
    void loadTracks();
  }, SEARCH_DEBOUNCE_MS);
}

export function toggleSort(field: TrackSortField): void {
  const current = get(sort);
  const [currentField, direction] = current.split('_') as [TrackSortField, 'asc' | 'desc'];
  sort.set(currentField === field && direction === 'asc' ? `${field}_desc` : `${field}_asc`);
  page.set(0);
  void loadTracks();
}

export function sortState(
  field: TrackSortField,
  current: TrackSort,
): 'ascending' | 'descending' | 'none' {
  if (!current.startsWith(`${field}_`)) {
    return 'none';
  }
  return current.endsWith('_asc') ? 'ascending' : 'descending';
}

export function goToPage(target: number): void {
  const lastPage = Math.max(0, Math.ceil(get(totalTracks) / PAGE_SIZE) - 1);
  const nextPage = Math.min(Math.max(target, 0), lastPage);
  if (nextPage === get(page)) {
    return;
  }

  page.set(nextPage);
  void loadTracks();
}

export function nextPage(): void {
  goToPage(get(page) + 1);
}

export function previousPage(): void {
  goToPage(get(page) - 1);
}

export async function startLibraryScan(): Promise<void> {
  if (get(scanPhase) !== 'idle') {
    return;
  }

  if (get(musicFolder) === null) {
    libraryNotice.set('Choose a music folder in Settings before scanning.');
    return;
  }

  scanSummary.set(null);
  scanProgress.set(null);
  libraryNotice.set(null);
  scanPhase.set('scanning');

  try {
    await startScan();
  } catch (error) {
    scanPhase.set('idle');
    scanProgress.set(null);
    libraryNotice.set(`Could not start the scan. ${errorMessage(error)}`);
  }
}

export async function cancelLibraryScan(): Promise<void> {
  if (get(scanPhase) !== 'scanning') {
    return;
  }

  scanPhase.set('cancelling');
  try {
    await cancelScan();
  } catch (error) {
    scanPhase.set('scanning');
    libraryNotice.set(`Could not cancel the scan. ${errorMessage(error)}`);
  }
}

export async function loadTracks(): Promise<void> {
  const token = ++loadToken;
  isLoadingTracks.set(true);

  try {
    const query = get(activeQuery);
    const [rows, count] = await Promise.all([
      getTracks({
        query,
        sort: get(sort),
        offset: get(page) * PAGE_SIZE,
        limit: PAGE_SIZE,
      }),
      getTrackCount(query),
    ]);

    if (token !== loadToken) {
      return;
    }

    tracks.set(rows);
    totalTracks.set(count);

    const lastPage = Math.max(0, Math.ceil(count / PAGE_SIZE) - 1);
    if (get(page) > lastPage) {
      page.set(lastPage);
      await loadTracks();
    }
  } catch (error) {
    if (token === loadToken) {
      libraryNotice.set(`Could not load the library. ${errorMessage(error)}`);
    }
  } finally {
    if (token === loadToken) {
      isLoadingTracks.set(false);
    }
  }
}
