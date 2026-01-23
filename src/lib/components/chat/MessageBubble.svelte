<script lang="ts">
  import type { Message } from '$lib/types';

  interface Props {
    message: Message;
    isSelf: boolean;
  }

  let { message, isSelf }: Props = $props();

  function formatTime(date: Date): string {
    const now = new Date();
    const diff = now.getTime() - date.getTime();
    const minutes = Math.floor(diff / (1000 * 60));

    if (minutes < 1) {
      return '刚刚';
    }
    if (minutes < 60) {
      return `${minutes}分钟前`;
    }
    if (minutes < 1440) {
      return `${Math.floor(minutes / 60)}小时前`;
    }
    return date.toLocaleDateString();
  }
</script>

<div class="mb-4 flex gap-3 {isSelf ? 'flex-row-reverse' : 'flex-row'}">
  <div
    class="flex h-10 w-10 flex-shrink-0 items-center justify-center rounded-full text-sm font-semibold text-white
      {isSelf
      ? 'bg-gradient-to-br from-indigo-500 to-purple-600'
      : 'bg-gradient-to-br from-blue-500 to-cyan-600'}"
  >
    {isSelf ? '我' : message.from_uuid.charAt(0).toUpperCase()}
  </div>

  <div class="flex flex-col {isSelf ? 'items-end' : 'items-start'} max-w-[70%]">
    <div
      class="rounded-lg px-4 py-2 shadow-sm
        {isSelf
        ? 'bg-gradient-to-r from-indigo-500 to-purple-600 text-white'
        : 'bg-white text-gray-800 dark:bg-[var(--bubble-other)] dark:text-[var(--text-primary)]'}"
    >
      {#if message.message_type === 'text'}
        <p class="break-words">{message.content}</p>
      {:else}
        <span class="italic">
          [文件: {message.message_type}]
        </span>
      {/if}
    </div>
    <div class="mt-1 text-xs text-gray-400">
      {formatTime(message.timestamp)}
    </div>
  </div>
</div>
