<script lang="ts">
  import type { ScanSummary } from '../api/scanner';
  import type { TrackSortField } from '../api/tracks';
  import { formatDuration } from '../format';
  import { musicFolder } from '../stores/settings';
  import {
    activeQuery,
    cancelLibraryScan,
    isLoadingTracks,
    libraryNotice,
    nextPage,
    page,
    previousPage,
    scanPhase,
    scanProgress,
    scanSummary,
    searchText,
    sort,
    sortState,
    startLibraryScan,
    toggleSort,
    totalPages,
    totalTracks,
    tracks,
    updateSearchText,
  } from '../stores/library';
  import { showView } from '../stores/view';

  const headerColumns: { field: TrackSortField; label: string }[] = [
    { field: 'title', label: 'Title' },
    { field: 'artist', label: 'Artist' },
    { field: 'album', label: 'Album' },
    { field: 'genre', label: 'Genre' },
    { field: 'year', label: 'Year' },
    { field: 'duration', label: 'Duration' },
  ];

  let progressPercent = $derived(
    $scanProgress !== null && $scanProgress.total > 0
      ? Math.min(100, Math.round(($scanProgress.scanned / $scanProgress.total) * 100))
      : 0,
  );

  function folderName(path: string): string {
    const trimmed = path.replace(/[\\/]+$/, '');
    return trimmed.split(/[\\/]/).pop() || path;
  }

  function handleSearchInput(event: Event): void {
    updateSearchText((event.currentTarget as HTMLInputElement).value);
  }

  function sortMarker(field: TrackSortField): string {
    const state = sortState(field, $sort);
    if (state === 'ascending') {
      return '▲';
    }
    return state === 'descending' ? '▼' : '';
  }

  function summaryText(summary: ScanSummary): string {
    if (summary.error !== null) {
      return `Scan failed: ${summary.error}`;
    }

    const parts = [
      `${summary.added} added`,
      `${summary.updated} updated`,
      `${summary.removed} removed`,
      `${summary.skipped} skipped`,
    ];
    if (summary.errors > 0) {
      parts.push(`${summary.errors} errors`);
    }

    return `${summary.cancelled ? 'Scan cancelled' : 'Scan complete'}: ${parts.join(', ')}.`;
  }

  function openSettings(): void {
    showView('settings');
  }
</script>

<section class="library">
  <header class="header">
    <p class="eyebrow">Your collection</p>
    <h1>Library</h1>
    <p class="subtitle">
      A local-first home for your music. Everything here works without a connection.
    </p>
  </header>

  {#if $musicFolder === null}
    <div class="empty-state">
      <span class="empty-mark" aria-hidden="true">♫</span>
      <h2>Choose a folder first</h2>
      <p>Pick the folder that holds your music, then scan it from this page.</p>
      <button class="primary-button" type="button" onclick={openSettings}> Choose folder </button>
    </div>
  {:else}
    <div class="toolbar">
      <div class="search-wrap">
        <label class="sr-only" for="library-search">Search the library</label>
        <input
          id="library-search"
          class="search-input"
          type="search"
          placeholder="Search title, artist, or album"
          value={$searchText}
          oninput={handleSearchInput}
        />
      </div>

      <div class="scan-actions">
        <span class="folder-name" title={$musicFolder}>{folderName($musicFolder)}</span>
        <button
          class="primary-button"
          type="button"
          onclick={() => void startLibraryScan()}
          disabled={$scanPhase !== 'idle'}
        >
          {$scanPhase === 'scanning'
            ? 'Scanning…'
            : $scanPhase === 'cancelling'
              ? 'Cancelling…'
              : 'Scan folder'}
        </button>
        {#if $scanPhase !== 'idle'}
          <button
            class="secondary-button"
            type="button"
            onclick={() => void cancelLibraryScan()}
            disabled={$scanPhase === 'cancelling'}
          >
            Cancel
          </button>
        {/if}
      </div>
    </div>

    {#if $libraryNotice}
      <p class="notice" role="status">{$libraryNotice}</p>
    {/if}

    {#if $scanProgress}
      <div class="progress-panel" role="status" aria-live="polite">
        <div class="progress-heading">
          <span>
            Scanning {$scanProgress.scanned.toLocaleString()} of {$scanProgress.total.toLocaleString()}
          </span>
          <span class="muted">{$scanProgress.currentFile}</span>
        </div>
        <div
          class="progress-track"
          role="progressbar"
          aria-valuemin="0"
          aria-valuemax="100"
          aria-valuenow={progressPercent}
          aria-label="Scan progress"
        >
          <div class="progress-fill" style:width={`${progressPercent}%`}></div>
        </div>
      </div>
    {/if}

    {#if $scanSummary}
      <p
        class:error={$scanSummary.error !== null || $scanSummary.errors > 0}
        class="scan-summary"
        role="status"
      >
        {summaryText($scanSummary)}
      </p>
    {/if}

    {#if $isLoadingTracks && $tracks.length === 0}
      <div class="empty-state">
        <p>Loading library…</p>
      </div>
    {:else if $tracks.length === 0}
      <div class="empty-state">
        <span class="empty-mark" aria-hidden="true">♫</span>
        {#if $activeQuery}
          <h2>No tracks match “{$activeQuery}”</h2>
          <p>Try a different title, artist, or album.</p>
        {:else}
          <h2>No tracks yet</h2>
          <p>Run a scan to add the audio files in this folder to your library.</p>
        {/if}
      </div>
    {:else}
      <div class="table-wrap">
        <table>
          <thead>
            <tr>
              {#each headerColumns as column (column.field)}
                <th scope="col" aria-sort={sortState(column.field, $sort)}>
                  <button
                    class="sort-button"
                    class:is-sorted={sortState(column.field, $sort) !== 'none'}
                    type="button"
                    onclick={() => toggleSort(column.field)}
                  >
                    {column.label}
                    <span class="sort-marker" aria-hidden="true">
                      {sortMarker(column.field)}
                    </span>
                  </button>
                </th>
              {/each}
            </tr>
          </thead>
          <tbody>
            {#each $tracks as track (track.id)}
              <tr>
                <td class="title-cell" title={track.title}>{track.title}</td>
                <td title={track.artist}>{track.artist}</td>
                <td title={track.album}>{track.album}</td>
                <td class="muted">{track.genre ?? '—'}</td>
                <td class="numeric">{track.year ?? '—'}</td>
                <td class="numeric">{formatDuration(track.durationMs)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>

      <div class="pagination">
        <span class="muted">
          {$totalTracks.toLocaleString()} track{$totalTracks === 1 ? '' : 's'}
        </span>
        <div class="pager">
          <button class="pager-button" type="button" onclick={previousPage} disabled={$page === 0}>
            Previous
          </button>
          <span class="page-label">Page {$page + 1} of {$totalPages}</span>
          <button
            class="pager-button"
            type="button"
            onclick={nextPage}
            disabled={$page + 1 >= $totalPages}
          >
            Next
          </button>
        </div>
      </div>
    {/if}
  {/if}
</section>

<style>
  .library {
    max-width: var(--content-max-width);
    margin: 0 auto;
  }

  .header {
    margin-bottom: var(--space-6);
  }

  .eyebrow {
    margin: 0 0 var(--space-2);
    color: var(--accent);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  h1 {
    margin: 0 0 var(--space-2);
    font-size: 32px;
    line-height: 1.15;
  }

  .subtitle {
    max-width: 560px;
    margin: 0;
    color: var(--text-muted);
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }

  .search-wrap {
    flex: 1 1 260px;
    max-width: 420px;
  }

  .search-input {
    width: 100%;
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }

  .search-input::placeholder {
    color: var(--text-muted);
  }

  .scan-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-left: auto;
  }

  .folder-name {
    max-width: 220px;
    overflow: hidden;
    color: var(--text-muted);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .primary-button,
  .secondary-button,
  .pager-button {
    border-radius: var(--radius-sm);
    font: inherit;
    cursor: pointer;
  }

  .primary-button {
    padding: var(--space-2) var(--space-4);
    border: 1px solid var(--accent);
    background: var(--accent);
    color: var(--accent-text);
  }

  .primary-button:hover:not(:disabled) {
    border-color: var(--accent-hover);
    background: var(--accent-hover);
  }

  .secondary-button {
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
  }

  .secondary-button:hover:not(:disabled) {
    background: var(--surface-hover);
  }

  button:disabled {
    cursor: default;
    opacity: 0.55;
  }

  .notice,
  .scan-summary {
    margin: 0 0 var(--space-4);
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text-muted);
  }

  .notice,
  .scan-summary.error {
    color: var(--danger);
  }

  .progress-panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-bottom: var(--space-4);
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
  }

  .progress-heading {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-2);
    color: var(--text-muted);
    font-size: 13px;
  }

  .progress-track {
    height: var(--space-2);
    overflow: hidden;
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }

  .progress-fill {
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transition: width 120ms ease;
  }

  .table-wrap {
    overflow-x: auto;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }

  th,
  td {
    padding: var(--space-2) var(--space-3);
    border-bottom: 1px solid var(--border);
    text-align: left;
    white-space: nowrap;
  }

  th {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--surface-2);
  }

  th:last-child,
  td:last-child {
    text-align: right;
  }

  .sort-button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .sort-button:hover,
  .sort-button.is-sorted {
    color: var(--text);
  }

  .sort-marker {
    color: var(--accent);
    font-size: 10px;
  }

  tbody tr:hover {
    background: var(--surface-2);
  }

  .title-cell {
    max-width: 360px;
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
  }

  td.muted {
    color: var(--text-muted);
  }

  .numeric {
    font-variant-numeric: tabular-nums;
  }

  .pagination {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding-top: var(--space-3);
  }

  .pager {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .pager-button {
    padding: var(--space-1) var(--space-2);
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text);
  }

  .pager-button:hover:not(:disabled) {
    background: var(--surface-2);
  }

  .page-label {
    color: var(--text-muted);
    font-size: 13px;
  }

  .muted {
    color: var(--text-muted);
  }

  .empty-state {
    display: grid;
    place-items: center;
    gap: var(--space-2);
    padding: var(--space-6);
    border: 1px dashed var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    text-align: center;
  }

  .empty-state h2,
  .empty-state p {
    margin: 0;
  }

  .empty-state p {
    max-width: 460px;
    color: var(--text-muted);
  }

  .empty-mark {
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    border-radius: var(--radius);
    background: var(--surface-2);
    color: var(--accent);
    font-size: 28px;
  }

  @media (max-width: 720px) {
    .scan-actions {
      width: 100%;
      margin-left: 0;
    }

    .folder-name {
      max-width: 100%;
    }

    .table-wrap table {
      min-width: 720px;
    }
  }
</style>
