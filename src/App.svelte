<script lang="ts">
  import { onMount } from 'svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import Library from './lib/views/Library.svelte';
  import Settings from './lib/views/Settings.svelte';
  import { activeView } from './lib/stores/view';
  import { initializeLibrary } from './lib/stores/library';
  import { initializeSettings } from './lib/stores/settings';
  import { initializeTheme } from './lib/stores/theme';

  onMount(() => {
    void initializeTheme();
    void initializeSettings();
    void initializeLibrary();
  });
</script>

<div class="app">
  <Sidebar />
  <main class="main" aria-label="Main content">
    {#if $activeView === 'settings'}
      <Settings />
    {:else}
      <Library />
    {/if}
  </main>
</div>

<style>
  .app {
    display: grid;
    grid-template-columns: var(--sidebar-width) minmax(0, 1fr);
    height: 100vh;
    overflow: hidden;
  }

  .main {
    overflow-y: auto;
    padding: var(--space-6);
  }
</style>
