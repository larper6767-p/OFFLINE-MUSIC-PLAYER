<script lang="ts">
  import Sidebar from './lib/components/Sidebar.svelte';
  import Library from './lib/views/Library.svelte';
</script>

<div class="app">
  <Sidebar />
  <main class="main" aria-label="Main content">
    <Library />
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
