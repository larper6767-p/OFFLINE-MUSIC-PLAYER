<script lang="ts">
  import {
    chooseMusicFolder,
    folderNotice,
    isPickingFolder,
    musicFolder,
  } from '../stores/settings';
  import { activeTheme, selectTheme, themeNotice } from '../stores/theme';
  import { THEME_OPTIONS } from '../themes/loader';
</script>

<section class="settings">
  <header class="header">
    <p class="eyebrow">Preferences</p>
    <h1>Settings</h1>
    <p class="subtitle">Make the player feel like yours. Everything is stored locally.</p>
  </header>

  <section class="panel" aria-labelledby="appearance-heading">
    <div class="panel-heading">
      <div>
        <h2 id="appearance-heading">Appearance</h2>
        <p>Pick a theme. Every screen uses the same design tokens.</p>
      </div>
    </div>

    {#if $themeNotice}
      <p class="notice" role="status">{$themeNotice}</p>
    {/if}

    <div class="theme-grid" role="radiogroup" aria-labelledby="appearance-heading">
      {#each THEME_OPTIONS as option (option.id)}
        <label class="theme-card" class:active={$activeTheme.id === option.id}>
          <input
            class="sr-only"
            type="radio"
            name="theme"
            value={option.id}
            checked={$activeTheme.id === option.id}
            onchange={() => void selectTheme(option.id)}
          />

          <span class="theme-preview" style:background={option.theme.tokens['--surface']}>
            <span class="preview-sidebar" style:background={option.theme.tokens['--surface-2']}
            ></span>
            <span class="preview-content">
              <span class="preview-title" style:background={option.theme.tokens['--text']}></span>
              <span class="preview-muted" style:background={option.theme.tokens['--text-muted']}
              ></span>
              <span class="preview-accent" style:background={option.theme.tokens['--accent']}
              ></span>
            </span>
          </span>

          <span class="theme-name">{option.theme.name}</span>
          <span class="theme-scheme">{option.theme.colorScheme}</span>
        </label>
      {/each}
    </div>

    <p class="hint">
      Themes are validated when loaded. If one is broken, the player falls back to Dark.
    </p>
  </section>

  <section class="panel" aria-labelledby="library-heading">
    <div class="panel-heading">
      <div>
        <h2 id="library-heading">Music library</h2>
        <p>Choose the folder the player scans. This is stored locally.</p>
      </div>
    </div>

    {#if $folderNotice}
      <p class="notice" role="status">{$folderNotice}</p>
    {/if}

    <div class="folder-row">
      <div class="folder-value">
        <span class="folder-label">Folder</span>
        {#if $musicFolder}
          <code class="folder-path" title={$musicFolder}>{$musicFolder}</code>
        {:else}
          <span class="folder-empty">No folder selected yet.</span>
        {/if}
      </div>

      <button
        class="folder-button"
        type="button"
        onclick={() => void chooseMusicFolder()}
        disabled={$isPickingFolder}
      >
        {$isPickingFolder ? 'Choosing…' : $musicFolder ? 'Change folder' : 'Choose folder'}
      </button>
    </div>

    <p class="hint">The scanner arrives in the next milestone; for now the folder is only saved.</p>
  </section>
</section>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    max-width: var(--content-max-width);
    margin: 0 auto;
  }

  .header {
    margin-bottom: var(--space-1);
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

  .panel {
    padding: var(--space-5);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }

  .panel-heading {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
  }

  h2 {
    margin: 0 0 var(--space-1);
    font-size: 18px;
  }

  .panel-heading p {
    margin: 0;
    color: var(--text-muted);
  }

  .notice {
    margin: var(--space-4) 0 0;
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    color: var(--danger);
  }

  .theme-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: var(--space-3);
    margin-top: var(--space-4);
  }

  .theme-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg);
    cursor: pointer;
  }

  .theme-card.active {
    border-color: var(--accent);
    background: var(--surface-2);
  }

  .theme-card:has(input:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .theme-preview {
    display: grid;
    grid-template-columns: 30% 1fr;
    height: 72px;
    margin-bottom: var(--space-1);
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }

  .preview-sidebar {
    display: block;
  }

  .preview-content {
    position: relative;
    display: block;
  }

  .preview-title,
  .preview-muted,
  .preview-accent {
    position: absolute;
    left: var(--space-3);
    display: block;
    border-radius: 999px;
  }

  .preview-title {
    top: var(--space-4);
    width: 55%;
    height: 6px;
  }

  .preview-muted {
    top: 28px;
    width: 38%;
    height: 4px;
    opacity: 0.7;
  }

  .preview-accent {
    bottom: var(--space-3);
    width: 22%;
    height: 8px;
  }

  .theme-name {
    font-weight: 600;
  }

  .theme-scheme {
    color: var(--text-muted);
    font-size: 12px;
    text-transform: capitalize;
  }

  .folder-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-top: var(--space-4);
  }

  .folder-value {
    flex: 1 1 320px;
    min-width: 0;
  }

  .folder-label {
    display: block;
    margin-bottom: var(--space-1);
    color: var(--text-muted);
    font-size: 12px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .folder-path {
    display: block;
    max-width: 100%;
    padding: var(--space-2) var(--space-3);
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    color: var(--text);
    font-family: var(--font-mono);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .folder-empty {
    color: var(--text-muted);
  }

  .folder-button {
    flex-shrink: 0;
    padding: var(--space-2) var(--space-4);
    border: 0;
    border-radius: var(--radius-sm);
    background: var(--accent);
    color: var(--accent-text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .folder-button:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .folder-button:disabled {
    opacity: 0.6;
    cursor: wait;
  }

  .hint {
    margin: var(--space-4) 0 0;
    color: var(--text-muted);
    font-size: 13px;
  }
</style>
