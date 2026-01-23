<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/stores';
  import { chatApi } from '$lib/api/chat';
  import { selectedDevice } from '$lib/stores/device';
  import type { Message } from '$lib/types';

  let messages: Message[] = [];
  let isLoading = true;
  let messageInput = '';
  let chatContainer: HTMLDivElement;

  const uuid = $page.params.uuid;

  onMount(async () => {
    if (!uuid) {
      return;
    }
    await loadMessages();
  });

  async function loadMessages() {
    isLoading = true;
    try {
      const conversationUuid = await getConversationUuid(uuid);
      messages = await chatApi.getMessages(conversationUuid);
      scrollToBottom();
    } catch (error) {
      console.error('加载消息失败:', error);
    } finally {
      isLoading = false;
    }
  }

  async function getConversationUuid(peerUuid: string): Promise<string> {
    const localUuid = await chatApi.getLocalUuid();
    const uuids = [localUuid, peerUuid].sort();
    return uuids.join('-');
  }

  function scrollToBottom() {
    if (chatContainer) {
      chatContainer.scrollTop = chatContainer.scrollHeight;
    }
  }

  async function handleSendText() {
    const content = messageInput.trim();
    if (!content || !uuid) {
      return;
    }

    try {
      const message = await chatApi.sendTextMessage(uuid, content);
      messages = [...messages, message];
      messageInput = '';
      scrollToBottom();

      const conversationUuid = await getConversationUuid(uuid);
      await chatApi.markMessagesRead(conversationUuid);
    } catch (error) {
      console.error('发送消息失败:', error);
    }
  }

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

  function isLocalMessage(message: Message): boolean {
    return message.to_uuid === uuid;
  }
</script>

<div class="flex h-screen flex-col bg-gray-50">
  <div class="flex items-center border-b border-gray-200 bg-white px-6 py-4">
    <button
      class="text-gray-600 transition-colors hover:text-gray-800"
      onclick={() => (window.location.href = '/')}
      aria-label="返回设备列表"
    >
      ←
    </button>
    <div class="flex items-center gap-4">
      <h2 class="text-xl font-semibold">
        {$selectedDevice?.nickname || '聊天'}
      </h2>
      <span
        class="text-sm {$selectedDevice?.is_online
          ? 'text-green-500'
          : 'text-gray-400'}"
      >
        {$selectedDevice?.is_online ? '在线' : '离线'}
      </span>
    </div>
  </div>

  <div class="flex-1 overflow-y-auto px-6 py-4" bind:this={chatContainer}>
    {#if isLoading}
      <div class="flex items-center justify-center text-gray-600">
        加载消息中...
      </div>
    {:else if messages.length === 0}
      <div
        class="flex flex-col items-center justify-center space-y-2 text-gray-600"
      >
        <p>暂无消息</p>
        <p>发送第一条消息开始聊天吧！</p>
      </div>
    {:else}
      {#each messages as message (message.id)}
        <div
          class="mb-4 flex gap-4 {isLocalMessage(message)
            ? 'flex-row-reverse'
            : ''}"
        >
          <div
            class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full font-semibold text-white {isLocalMessage(
              message
            )
              ? 'bg-gradient-to-br from-indigo-500 to-purple-600'
              : 'bg-gradient-to-br from-blue-500 to-cyan-600'}"
          >
            {isLocalMessage(message)
              ? '我'
              : message.from_uuid.charAt(0).toUpperCase()}
          </div>
          <div
            class="flex flex-col {isLocalMessage(message)
              ? 'items-end'
              : 'items-start'} max-w-[70%]"
          >
            <div class="rounded-lg bg-white px-4 py-2 shadow-sm">
              {#if message.message_type === 'text'}
                {message.content}
              {:else}
                <span class="text-gray-600 italic"
                  >[文件: {message.message_type}]</span
                >
              {/if}
            </div>
            <div class="mt-1 text-xs text-gray-400">
              {formatTime(message.timestamp)}
            </div>
          </div>
        </div>
      {/each}
    {/if}
  </div>

  <div class="border-t border-gray-200 bg-white p-6">
    <form onsubmit={handleSendText}>
      <div class="mx-auto flex max-w-5xl gap-3">
        <input
          type="text"
          class="flex-1 rounded-lg border border-gray-200 px-4 py-2 transition-colors focus:ring-2 focus:ring-indigo-500 focus:outline-none disabled:cursor-not-allowed disabled:bg-gray-100"
          bind:value={messageInput}
          placeholder="输入消息..."
          autocomplete="off"
          disabled={!$selectedDevice?.is_online}
        />
        <button
          type="submit"
          class="rounded-lg bg-gradient-to-r from-indigo-500 to-purple-600 px-6 py-2 font-medium text-white transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
          disabled={!messageInput.trim() || !$selectedDevice?.is_online}
          aria-label="发送消息"
        >
          发送
        </button>
      </div>
    </form>
  </div>
</div>
