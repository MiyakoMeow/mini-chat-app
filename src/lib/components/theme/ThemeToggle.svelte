<script lang="ts">
  import { getContext } from 'svelte';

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
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width="20"
      height="20"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      class="text-yellow-400"
    >
      <circle cx="12" cy="12" r="4" />
      <path
        d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"
      />
    </svg>
  {:else}
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width="20"
      height="20"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      class="text-gray-600"
    >
      <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
    </svg>
  {/if}
</button>
