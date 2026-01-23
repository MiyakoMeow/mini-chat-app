<script lang="ts">
  import type { Conversation } from '$lib/types';

  interface Props {
    conversations: Conversation[];
    selectedUuid: string | null;
    onSelect: (conversation: Conversation) => void;
  }

  let { conversations, selectedUuid, onSelect }: Props = $props();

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

<div
  class="flex h-full flex-col border-r border-gray-200 bg-white dark:border-[var(--border-color)] dark:bg-[var(--bg-primary)]"
>
  <div
    class="border-b border-gray-200 px-4 py-3 dark:border-[var(--border-color)]"
  >
    <h2 class="font-semibold text-gray-800 dark:text-[var(--text-primary)]">
      聊天
    </h2>
  </div>

  <div class="flex-1 overflow-y-auto">
    {#each conversations as conv (conv.peer_uuid)}
      <button
        type="button"
        onclick={() => onSelect(conv)}
        class="flex w-full items-center gap-3 px-4 py-3 transition-colors hover:bg-gray-50 dark:hover:bg-gray-800
          {selectedUuid === conv.peer_uuid
          ? 'bg-blue-50 dark:bg-blue-900/20'
          : ''}"
      >
        <div
          class="flex h-10 w-10 flex-shrink-0 items-center justify-center rounded-full
            bg-gradient-to-br from-indigo-500 to-purple-600 text-sm font-semibold text-white"
        >
          {conv.peer_nickname.charAt(0).toUpperCase()}
        </div>
        <div class="min-w-0 flex-1 text-left">
          <div class="relative flex items-center justify-between">
            <span
              class="truncate font-medium text-gray-800 dark:text-[var(--text-primary)]"
            >
              {conv.peer_nickname}
            </span>
            {#if conv.unread_count > 0}
              <span
                class="ml-2 flex-shrink-0 rounded-full bg-red-500 px-1.5 py-0.5 text-xs font-bold text-white"
              >
                {conv.unread_count}
              </span>
            {/if}
          </div>
          <div class="flex items-center justify-between gap-2">
            <div
              class="truncate text-sm text-gray-600 dark:text-[var(--text-secondary)]"
            >
              {#if conv.last_message}
                {conv.last_message.length > 20
                  ? conv.last_message.slice(0, 20) + '...'
                  : conv.last_message}
              {:else}
                <span class="italic">暂无消息</span>
              {/if}
            </div>
            <div class="flex-shrink-0 text-xs text-gray-400">
              {formatTime(conv.last_message_time)}
            </div>
          </div>
        </div>
      </button>
    {/each}

    {#if conversations.length === 0}
      <div
        class="flex h-full flex-col items-center justify-center px-4 text-gray-600 dark:text-[var(--text-secondary)]"
      >
        <p>暂无聊天记录</p>
        <p class="mt-1 text-sm">选择联系人开始聊天</p>
      </div>
    {/if}
  </div>
</div>
