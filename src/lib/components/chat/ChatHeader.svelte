<script lang="ts">
  interface Props {
    isOnline: boolean;
  }

  let { isOnline }: Props = $props();
</script>

<div
  class="flex items-center gap-2 border-b border-gray-200 bg-white px-4 py-3 dark:border-[var(--border-color)] dark:bg-[var(--bg-primary)]"
>
  <span class="font-semibold text-gray-800 dark:text-[var(--text-primary)]">
    对话
  </span>
  <span
    class="h-2 w-2 rounded-full {isOnline
      ? 'bg-[hsl(var(--online-status))]'
      : 'bg-[hsl(var(--offline-status))]'}"
  ></span>
  <span class="text-sm text-gray-600 dark:text-[var(--text-secondary)]">
    {isOnline ? '在线' : '离线'}
  </span>
</div>
