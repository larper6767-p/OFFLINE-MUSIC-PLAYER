<script lang="ts">
  const navigation = [
    { label: 'Library', available: true },
    { label: 'Artists', available: false },
    { label: 'Albums', available: false },
    { label: 'Playlists', available: false },
  ] as const;
</script>

<aside class="sidebar">
  <div class="brand">
    <span class="brand-mark" aria-hidden="true">
      <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor">
        <path
          stroke-linecap="round"
          stroke-linejoin="round"
          stroke-width="2"
          d="M9 18V5l10-2v13M9 18a3 3 0 1 1-3-3 3 3 0 0 1 3 3Zm10-2a3 3 0 1 1-3-3 3 3 0 0 1 3 3Z"
        />
      </svg>
    </span>
    <span class="brand-name">Offline Music</span>
  </div>

  <nav class="nav" aria-label="Library sections">
    {#each navigation as item (item.label)}
      {#if item.available}
        <button class="nav-item is-active" type="button" aria-current="page">{item.label}</button>
      {:else}
        <span class="nav-item is-disabled" aria-disabled="true">
          {item.label}
          <span class="soon">soon</span>
        </span>
      {/if}
    {/each}
  </nav>

  <div class="footer">
    <span>v0.1.0</span>
    <span>Local only</span>
  </div>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    padding: var(--space-5) var(--space-3);
    background: var(--surface);
    border-right: 1px solid var(--border);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: 0 var(--space-2);
  }

  .brand-mark {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: var(--radius);
    background: var(--accent);
    color: var(--accent-text);
    box-shadow: var(--shadow);
  }

  .brand-name {
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .nav-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    text-align: left;
  }

  .nav-item.is-active {
    background: var(--surface-2);
    color: var(--text);
  }

  .nav-item.is-disabled {
    opacity: 0.55;
    cursor: default;
  }

  .soon {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }

  .footer {
    display: flex;
    justify-content: space-between;
    margin-top: auto;
    padding: 0 var(--space-2);
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
