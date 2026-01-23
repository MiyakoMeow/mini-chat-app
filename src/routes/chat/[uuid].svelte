<script lang="ts">
  import { page } from '$app/stores';
  import { onMount, tick } from 'svelte';
  import type { Message, Device } from '$lib/types';
  import { MessageType } from '$lib/models';
  import { chatApi, deviceApi } from '$lib/api/chat';
  import MessageBubble from '$lib/components/chat/MessageBubble.svelte';
  import ChatInput from '$lib/components/chat/ChatInput.svelte';

  const uuid = $page.params.uuid;

  let messages: Message[] = $state([]);
  let isLoading = $state(true);
  let isOnline = $state(false);
  let currentDevice: Device | null = $state(null);
  let localUuid: string | null = $state(null);
  let chatContainer: HTMLDivElement;

  onMount(async () => {
    try {
      localUuid = await chatApi.getLocalUuid();
    } catch (error) {
      console.error('获取本地 UUID 失败:', error);
    }

    loadMessages();
    loadDeviceInfo();
  });

  async function loadMessages() {
    if (!uuid) {
      return;
    }

    isLoading = true;
    try {
      const conversationUuid = await getConversationUuid(uuid);
      messages = await chatApi.getMessages(conversationUuid);
      await chatApi.markMessagesRead(conversationUuid);
      await tick();
      scrollToBottom();
    } catch (error) {
      console.error('加载消息失败:', error);
      messages = [];
    } finally {
      isLoading = false;
    }
  }

  async function loadDeviceInfo() {
    if (!uuid) {
      return;
    }

    try {
      const devices = await deviceApi.getDevices();
      currentDevice = devices.find((d) => d.uuid === uuid) || null;
      isOnline = currentDevice?.is_online || false;
    } catch (error) {
      console.error('加载设备信息失败:', error);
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

  async function handleSendText(content: string) {
    if (!uuid) {
      return;
    }

    try {
      const message = await chatApi.sendTextMessage(uuid, content);
      messages = [...messages, message];
      await tick();
      scrollToBottom();

      const conversationUuid = await getConversationUuid(uuid);
      await chatApi.markMessagesRead(conversationUuid);
    } catch (error) {
      console.error('发送消息失败:', error);
    }
  }

  async function handleSendFile(
    fileId: string,
    fileSize: number,
    messageType: MessageType
  ) {
    if (!uuid) {
      return;
    }

    try {
      const message = await chatApi.sendFileMessage(
        uuid,
        fileId,
        fileSize,
        messageType as 'image' | 'video'
      );
      messages = [...messages, message];
      await tick();
      scrollToBottom();

      const conversationUuid = await getConversationUuid(uuid);
      await chatApi.markMessagesRead(conversationUuid);
    } catch (error) {
      console.error('发送文件失败:', error);
    }
  }

  function isLocalMessage(message: Message): boolean {
    return message.from_uuid === localUuid;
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
      {currentDevice?.nickname || '聊天'}
    </h2>
    <span
      class="h-2 w-2 rounded-full {isOnline ? 'bg-green-500' : 'bg-gray-400'}"
    ></span>
    <span class="text-sm text-gray-600 dark:text-[var(--text-secondary)]">
      {isOnline ? '在线' : '离线'}
    </span>
  </div>

  <div class="flex-1 overflow-y-auto px-4 py-4" bind:this={chatContainer}>
    {#if isLoading}
      <div
        class="flex h-full items-center justify-center text-gray-600 dark:text-[var(--text-secondary)]"
      >
        加载消息中...
      </div>
    {:else if messages.length === 0}
      <div
        class="flex h-full flex-col items-center justify-center space-y-2 text-gray-600 dark:text-[var(--text-secondary)]"
      >
        <p>暂无消息</p>
        <p>发送第一条消息开始聊天吧！</p>
      </div>
    {:else}
      {#each messages as message (message.id)}
        <MessageBubble {message} isSelf={isLocalMessage(message)} />
      {/each}
    {/if}
  </div>

  <ChatInput
    disabled={!isOnline}
    onSend={handleSendText}
    onSendFile={handleSendFile}
  />
</div>
