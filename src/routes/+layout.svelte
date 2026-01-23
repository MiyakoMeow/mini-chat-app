<script lang="ts">
  import '../app.css';
  import ThemeProvider from '$lib/components/theme/ThemeProvider.svelte';

  let { children } = $props();
</script>

<ThemeProvider>
  {@render children()}
</ThemeProvider>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    overflow: hidden;
    background-color: var(--bg-secondary);
    color: var(--text-primary);
  }
</style>
