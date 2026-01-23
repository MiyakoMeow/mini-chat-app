<script lang="ts">
  import { getContext } from 'svelte';
  import Sun from '@lucide/svelte/icons/sun';
  import Moon from '@lucide/svelte/icons/moon';

  interface ThemeContext {
    theme: 'light' | 'dark';
    toggleTheme: () => void;
  }

  const { theme, toggleTheme } = getContext<ThemeContext>('theme');
</script>

<button
  type="button"
  onclick={toggleTheme}
  class="rounded-md p-2 transition-colors hover:bg-[var(--bg-tertiary)] dark:hover:bg-[var(--bg-tertiary)]"
  aria-label="切换主题"
>
  {#if theme === 'dark'}
    <Sun class="h-5 w-5 text-[hsl(var(--warning))]" />
  {:else}
    <Moon class="h-5 w-5 text-[var(--text-secondary)]" />
  {/if}
</button>
