<script lang="ts">
  import { page } from '$app/stores';
  import { onMount } from 'svelte';
  import type { MessageType } from '$lib/models';
  import { chatApi } from '$lib/api/chat';
  import { useChat } from '$lib/hooks/useChat';
  import MessageBubble from '$lib/components/chat/MessageBubble.svelte';
  import ChatInput from '$lib/components/chat/ChatInput.svelte';

  const uuid = $page.params.uuid;
  let conversationUuid: string | null = $state(null);
  let chatContainer: HTMLDivElement;

  async function getConversationUuid(peerUuid: string): Promise<string> {
    const localUuid = await chatApi.getLocalUuid();
    const uuids = [localUuid, peerUuid].sort();
    return uuids.join('-');
  }

  function onNewMessage() {}

  const chat = useChat({
    conversationUuid: () => conversationUuid,
    onNewMessage,
  });

  onMount(async () => {
    if (uuid) {
      conversationUuid = await getConversationUuid(uuid);
      await chat.init();
      await chat.loadMessages();
      await chat.loadDeviceInfo();
      if (chatContainer) {
        chat.scrollToBottom(chatContainer);
      }
    }
  });

  async function handleSendText(content: string) {
    await chat.handleSendText(content);
    if (chatContainer) {
      chat.scrollToBottom(chatContainer);
    }
  }

  async function handleSendFile(
    fileId: string,
    fileSize: number,
    messageType: MessageType
  ) {
    await chat.handleSendFile(fileId, fileSize, messageType);
    if (chatContainer) {
      chat.scrollToBottom(chatContainer);
    }
  }
</script>

<div class="flex h-screen flex-col bg-gray-50 dark:bg-[var(--bg-secondary)]">
  <div
    class="flex items-center gap-4 border-b border-gray-200 bg-white px-4 py-3 dark:border-[var(--border-color)] dark:bg-[var(--bg-primary)]"
  >
    <button
      type="button"
      class="text-gray-600 transition-colors hover:text-gray-800 dark:text-[var(--text-secondary)]"
      onclick={() => (window.location.href = '/')}
      aria-label="返回设备列表"
    >
      <svg
        xmlns="http://www.w3.org/2000/svg"
        width="24"
        height="24"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d="m15 18-6-6 6-6" />
      </svg>
    </button>
    <h2
      class="flex-1 font-semibold text-gray-800 dark:text-[var(--text-primary)]"
    >
      {chat.currentDevice?.nickname || '聊天'}
    </h2>
    <span
      class="h-2 w-2 rounded-full {chat.isOnline
        ? 'bg-[hsl(var(--online-status))]'
        : 'bg-[hsl(var(--offline-status))]'}"
    ></span>
    <span class="text-sm text-gray-600 dark:text-[var(--text-secondary)]">
      {chat.isOnline ? '在线' : '离线'}
    </span>
  </div>

  <div class="flex-1 overflow-y-auto px-4 py-4" bind:this={chatContainer}>
    {#if chat.isLoading}
      <div
        class="flex h-full items-center justify-center text-gray-600 dark:text-[var(--text-secondary)]"
      >
        加载消息中...
      </div>
    {:else if chat.messages.length === 0}
      <div
        class="flex h-full flex-col items-center justify-center space-y-2 text-gray-600 dark:text-[var(--text-secondary)]"
      >
        <p>暂无消息</p>
        <p>发送第一条消息开始聊天吧！</p>
      </div>
    {:else}
      {#each chat.messages as message (message.id)}
        <MessageBubble {message} isSelf={chat.isLocalMessage(message)} />
      {/each}
    {/if}
  </div>

  <ChatInput
    disabled={!chat.isOnline}
    onSend={handleSendText}
    onSendFile={handleSendFile}
  />
</div>
