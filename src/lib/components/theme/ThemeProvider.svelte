<script lang="ts">
  import { onMount } from 'svelte';
  import { setContext } from 'svelte';

  type Theme = 'light' | 'dark';

  const STORAGE_KEY = 'mini-chat-theme';

  let theme: Theme = $state<'light' | 'dark'>('light');

  onMount(() => {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored === 'light' || stored === 'dark') {
      theme = stored;
    } else if (window.matchMedia('(prefers-color-scheme: dark)').matches) {
      theme = 'dark';
    }
    applyTheme();
  });

  function applyTheme() {
    const root = document.documentElement;
    if (theme === 'dark') {
      root.classList.add('dark');
    } else {
      root.classList.remove('dark');
    }
    localStorage.setItem(STORAGE_KEY, theme);
  }

  function toggleTheme() {
    theme = theme === 'light' ? 'dark' : 'light';
    applyTheme();
  }

  setContext('theme', {
    get theme() {
      return theme;
    },
    toggleTheme,
  });

  let { children } = $props();
</script>

{@render children?.()}
