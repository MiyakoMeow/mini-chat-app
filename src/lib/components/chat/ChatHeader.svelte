<script lang="ts">
  interface Props {
    isOnline: boolean;
  }

  let { isOnline }: Props = $props();
</script>

<div
  class="flex items-center gap-2 border-b border-[var(--border-color)] bg-[var(--bg-primary)] px-4 py-3"
>
  <span class="font-semibold text-[var(--text-primary)]"> 对话 </span>
  <span
    class="h-2 w-2 rounded-full {isOnline
      ? 'bg-[hsl(var(--online-status))]'
      : 'bg-[hsl(var(--offline-status))]'}"
    aria-label={isOnline ? '在线' : '离线'}
  ></span>
  <span class="text-sm text-[var(--text-secondary)]">
    {isOnline ? '在线' : '离线'}
  </span>
</div>
