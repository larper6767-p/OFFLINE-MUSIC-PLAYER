<section class="library">
  <header class="header">
    <p class="eyebrow">Your collection</p>
    <h1>Library</h1>
    <p class="subtitle">
      A local-first home for your music. Everything here works without a connection.
    </p>
  </header>

  <div class="empty-state">
    <div class="empty-icon" aria-hidden="true">♪</div>
    <h2>No music yet</h2>
    <p>Folder selection, scanning, and playback arrive in the next milestones.</p>
  </div>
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

  .empty-icon {
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    margin-bottom: var(--space-2);
    border-radius: 50%;
    background: var(--surface-2);
    color: var(--accent);
    font-size: 26px;
  }

  h2 {
    margin: 0;
    font-size: 18px;
  }

  .empty-state p {
    margin: 0;
    color: var(--text-muted);
  }
</style>
