<script lang="ts">
  import { onMount } from 'svelte';
  import type { MessageType } from '$lib/models';
  import { useChat } from '$lib/hooks/useChat';
  import MessageBubble from './MessageBubble.svelte';
  import ChatHeader from './ChatHeader.svelte';
  import ChatInput from './ChatInput.svelte';

  interface Props {
    conversationUuid: string | null;
    onNewMessage: () => void;
  }

  let { conversationUuid, onNewMessage }: Props = $props();
  let chatContainer: HTMLDivElement;

  const onNewMessageCallback = $derived(() => onNewMessage);

  const chat = useChat({
    conversationUuid: () => conversationUuid,
    onNewMessage: () => onNewMessageCallback(),
  });

  onMount(async () => {
    await chat.init();
  });

  $effect(() => {
    const controller = new AbortController();

    const load = async () => {
      if (conversationUuid && !controller.signal.aborted) {
        await chat.loadMessages();
        if (controller.signal.aborted) return;
        await chat.loadDeviceInfo();
        if (controller.signal.aborted) return;
        if (chatContainer) {
          chat.scrollToBottom(chatContainer);
        }
      }
    };

    load();

    return () => {
      controller.abort();
    };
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

<div class="flex h-full flex-col bg-[var(--bg-secondary)]">
  <ChatHeader isOnline={chat.isOnline} />

  <div class="flex-1 overflow-y-auto px-4 py-4" bind:this={chatContainer}>
    {#if chat.isLoading}
      <div
        class="flex h-full items-center justify-center text-[var(--text-secondary)]"
        role="status"
        aria-live="polite"
      >
        加载消息中...
      </div>
    {:else if !conversationUuid}
      <div
        class="flex h-full flex-col items-center justify-center space-y-2 text-[var(--text-secondary)]"
      >
        <p>选择一个对话开始聊天</p>
      </div>
    {:else if chat.messages.length === 0}
      <div
        class="flex h-full flex-col items-center justify-center space-y-2 text-[var(--text-secondary)]"
      >
        <p>暂无消息</p>
        <p>发送第一条消息开始聊天吧！</p>
      </div>
    {:else}
      {#each [...chat.messages].reverse() as message (`${message.from_uuid}-${message.timestamp.getTime()}`)}
        <MessageBubble {message} isSelf={chat.isLocalMessage(message)} />
      {/each}
    {/if}
  </div>

  <ChatInput
    disabled={!conversationUuid || !chat.isOnline}
    onSend={handleSendText}
    onSendFile={handleSendFile}
  />
</div>
