<script lang="ts">
  import { onMount, tick } from 'svelte';
  import type { Message, Device } from '$lib/types';
  import { MessageType } from '$lib/models';
  import { chatApi, deviceApi } from '$lib/api/chat';
  import MessageBubble from './MessageBubble.svelte';
  import ChatHeader from './ChatHeader.svelte';
  import ChatInput from './ChatInput.svelte';

  interface Props {
    conversationUuid: string | null;
    onNewMessage: () => void;
  }

  let { conversationUuid, onNewMessage }: Props = $props();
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
  });

  $effect(() => {
    if (conversationUuid) {
      (async () => {
        await loadMessages();
        await loadDeviceInfo();
        scrollToBottom();
      })();
    }
  });

  async function loadMessages() {
    if (!conversationUuid) {
      return;
    }

    isLoading = true;
    try {
      messages = await chatApi.getMessages(conversationUuid);
      await chatApi.markMessagesRead(conversationUuid);
      onNewMessage();
    } catch (error) {
      console.error('加载消息失败:', error);
      messages = [];
    } finally {
      isLoading = false;
    }
  }

  async function loadDeviceInfo() {
    if (!conversationUuid) {
      return;
    }

    try {
      const devices = await deviceApi.getDevices();
      currentDevice = devices.find((d) => d.uuid === conversationUuid) || null;
      isOnline = currentDevice?.is_online || false;
    } catch (error) {
      console.error('加载设备信息失败:', error);
    }
  }

  async function handleSendText(content: string) {
    if (!conversationUuid) {
      return;
    }

    try {
      const message = await chatApi.sendTextMessage(conversationUuid, content);
      messages = [...messages, message];
      await tick();
      scrollToBottom();
      onNewMessage();
    } catch (error) {
      console.error('发送消息失败:', error);
    }
  }

  async function handleSendFile(
    fileId: string,
    fileSize: number,
    messageType: MessageType
  ) {
    if (!conversationUuid) {
      return;
    }

    try {
      const message = await chatApi.sendFileMessage(
        conversationUuid,
        fileId,
        fileSize,
        messageType as 'image' | 'video'
      );
      messages = [...messages, message];
      await tick();
      scrollToBottom();
      onNewMessage();
    } catch (error) {
      console.error('发送文件失败:', error);
    }
  }

  function scrollToBottom() {
    if (chatContainer) {
      chatContainer.scrollTop = chatContainer.scrollHeight;
    }
  }

  function isLocalMessage(message: Message): boolean {
    return message.from_uuid === localUuid;
  }
</script>

<div class="flex h-full flex-col bg-gray-50 dark:bg-[var(--bg-secondary)]">
  <ChatHeader {isOnline} />

  <div class="flex-1 overflow-y-auto px-4 py-4" bind:this={chatContainer}>
    {#if isLoading}
      <div
        class="flex h-full items-center justify-center text-gray-600 dark:text-[var(--text-secondary)]"
      >
        加载消息中...
      </div>
    {:else if !conversationUuid}
      <div
        class="flex h-full flex-col items-center justify-center space-y-2 text-gray-600 dark:text-[var(--text-secondary)]"
      >
        <p>选择一个对话开始聊天</p>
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
    disabled={!conversationUuid || !isOnline}
    onSend={handleSendText}
    onSendFile={handleSendFile}
  />
</div>
