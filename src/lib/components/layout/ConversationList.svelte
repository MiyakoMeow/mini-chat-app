<script lang="ts">
  import type { Conversation } from '$lib/types';
  import { formatTime } from '$lib/utils';
  import Avatar from '$lib/components/ui/Avatar.svelte';

  interface Props {
    conversations: Conversation[];
    selectedUuid: string | null;
    onSelect: (conversation: Conversation) => void;
  }

  let { conversations, selectedUuid, onSelect }: Props = $props();
</script>

<div
  class="flex h-full flex-col border-r border-[var(--border-color)] bg-[var(--bg-primary)]"
>
  <div class="border-b border-[var(--border-color)] px-4 py-3">
    <h2 class="font-semibold text-[var(--text-primary)]">聊天</h2>
  </div>

  <div class="flex-1 overflow-y-auto">
    {#each conversations as conv (conv.peer_uuid)}
      <button
        type="button"
        onclick={() => onSelect(conv)}
        class="flex w-full items-center gap-3 px-4 py-3 transition-colors hover:bg-[var(--bg-tertiary)]
          {selectedUuid === conv.peer_uuid
          ? 'bg-[hsl(var(--accent))] dark:bg-[hsl(var(--accent))]'
          : ''}"
        aria-label="与 {conv.peer_nickname || '未知用户'} 的对话"
      >
        <Avatar name={conv.peer_nickname} variant="other" />
        <div class="min-w-0 flex-1 text-left">
          <div class="relative flex items-center justify-between">
            <span class="truncate font-medium text-[var(--text-primary)]">
              {conv.peer_nickname || '未知用户'}
            </span>
            {#if conv.unread_count > 0}
              <span
                class="ml-2 flex-shrink-0 rounded-full bg-[hsl(var(--unread-badge))] px-1.5 py-0.5 text-xs font-bold text-white"
                aria-label="{conv.unread_count} 条未读消息"
              >
                {conv.unread_count}
              </span>
            {/if}
          </div>
          <div class="flex items-center justify-between gap-2">
            <div class="truncate text-sm text-[var(--text-secondary)]">
              {#if conv.last_message}
                {conv.last_message.length > 20
                  ? conv.last_message.slice(0, 20) + '...'
                  : conv.last_message}
              {:else}
                <span class="italic">暂无消息</span>
              {/if}
            </div>
            <div class="flex-shrink-0 text-xs text-[var(--text-secondary)]">
              {formatTime(conv.last_message_time)}
            </div>
          </div>
        </div>
      </button>
    {/each}

    {#if conversations.length === 0}
      <div
        class="flex h-full flex-col items-center justify-center px-4 text-[var(--text-secondary)]"
      >
        <p>暂无聊天记录</p>
        <p class="mt-1 text-sm">选择联系人开始聊天</p>
      </div>
    {/if}
  </div>
</div>
