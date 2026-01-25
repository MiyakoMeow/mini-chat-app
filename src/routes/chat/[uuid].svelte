<script lang="ts">
  /* eslint-disable svelte/no-navigation-without-resolve */
  import { page } from '$app/stores';
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import type { MessageType } from '$lib/models';
  import { chatApi } from '$lib/api/chat';
  import { useChat } from '$lib/hooks/useChat';
  import { messages } from '$lib/stores/chat';
  import MessageBubble from '$lib/components/chat/MessageBubble.svelte';
  import ChatInput from '$lib/components/chat/ChatInput.svelte';
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';

  const uuid = $page.params.uuid;
  let conversationUuid: string | null = $state(null);
  let chatContainer: HTMLDivElement;

  async function getConversationUuid(peerUuid: string): Promise<string> {
    const localUuid = await chatApi.getLocalUuid();
    const uuids = [localUuid, peerUuid].sort();
    return uuids.join('-');
  }

  function onNewMessage() {
    // 重新加载消息以更新未读计数
    if (conversationUuid) {
      const uuid = conversationUuid;
      chatApi
        .getMessages(uuid)
        .then((msgs) => {
          messages.update((currentMessages) => {
            currentMessages.set(uuid, msgs);
            return currentMessages;
          });
        })
        .catch((error) => {
          console.error('重新加载消息失败:', error);
        });
    }
  }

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

<div class="flex h-screen flex-col bg-[var(--bg-secondary)]">
  <div
    class="flex items-center gap-4 border-b border-[var(--border-color)] bg-[var(--bg-primary)] px-4 py-3"
  >
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
    <button
      type="button"
      class="text-[var(--text-secondary)] transition-colors hover:text-[var(--text-primary)]"
      onclick={() => goto('/', { invalidateAll: true })}
      aria-label="返回设备列表"
    >
      <ChevronLeft class="h-6 w-6" />
    </button>
    <h2 class="flex-1 font-semibold text-[var(--text-primary)]">
      {chat.currentDevice?.nickname || '聊天'}
    </h2>
    <span
      class="h-2 w-2 rounded-full {chat.isOnline
        ? 'bg-[hsl(var(--online-status))]'
        : 'bg-[hsl(var(--offline-status))]'}"
    ></span>
    <span class="text-sm text-[var(--text-secondary)]">
      {chat.isOnline ? '在线' : '离线'}
    </span>
  </div>

  <div class="flex-1 overflow-y-auto px-4 py-4" bind:this={chatContainer}>
    {#if chat.isLoading}
      <div
        class="flex h-full items-center justify-center text-[var(--text-secondary)]"
      >
        加载消息中...
      </div>
    {:else if chat.messages.length === 0}
      <div
        class="flex h-full flex-col items-center justify-center space-y-2 text-[var(--text-secondary)]"
      >
        <p>暂无消息</p>
        <p>发送第一条消息开始聊天吧！</p>
      </div>
    {:else}
      {#each chat.messages as message (`${message.from_uuid}-${message.timestamp.getTime()}`)}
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
