<script lang="ts">
  import { onMount } from 'svelte';
  import type { Device, Conversation } from '$lib/types';
  import { deviceApi, chatApi } from '$lib/api/chat';
  import ContactList from '$lib/components/layout/ContactList.svelte';
  import ConversationList from '$lib/components/layout/ConversationList.svelte';
  import ChatWindow from '$lib/components/chat/ChatWindow.svelte';
  import ThemeToggle from '$lib/components/theme/ThemeToggle.svelte';

  let devices: Device[] = $state([]);
  let conversations: Conversation[] = $state([]);
  let selectedConversationUuid: string | null = $state(null);
  let selectedContactUuid: string | null = $state(null);

  type MobileTab = 'contacts' | 'conversations' | 'chat';
  let mobileTab: MobileTab = $state('conversations');

  onMount(() => {
    loadDevices();
    loadConversations();

    const interval = setInterval(() => {
      loadDevices();
      loadConversations();
    }, 5000);

    return () => clearInterval(interval);
  });

  async function loadDevices() {
    try {
      devices = await deviceApi.getDevices();
    } catch (error) {
      console.error('加载设备失败:', error);
    }
  }

  async function loadConversations() {
    try {
      conversations = await chatApi.getConversations();
    } catch (error) {
      console.error('加载对话失败:', error);
    }
  }

  function selectConversation(conversation: Conversation) {
    selectedConversationUuid = conversation.peer_uuid;
    mobileTab = 'chat';
  }
</script>

<div class="flex h-screen flex-col">
  <div
    class="flex items-center justify-between border-b border-[var(--border-color)] bg-[var(--bg-primary)] px-4 py-3"
  >
    <h1 class="text-lg font-semibold text-[var(--text-primary)]">局域网聊天</h1>
    <div class="flex items-center gap-4">
      <span class="text-sm text-[hsl(var(--online-status))]">
        在线: {devices.length}
      </span>
      <span class="text-sm text-[var(--text-secondary)]">
        未读: {conversations.reduce((sum, c) => sum + c.unread_count, 0)}
      </span>
      <ThemeToggle />
    </div>
  </div>

  <div class="flex flex-1 overflow-hidden">
    {#if mobileTab === 'contacts'}
      <div class="flex w-full lg:hidden">
        <ContactList {devices} selectedUuid={selectedContactUuid} />
      </div>
    {/if}

    <div class="hidden lg:flex lg:w-[280px]">
      <ContactList {devices} selectedUuid={selectedContactUuid} />
    </div>

    {#if mobileTab === 'conversations' || mobileTab === 'chat'}
      <div
        class="w-full lg:w-[320px] xl:w-[350px] {mobileTab === 'conversations'
          ? ''
          : 'hidden lg:flex'}"
      >
        <ConversationList
          {conversations}
          selectedUuid={selectedConversationUuid}
          onSelect={selectConversation}
        />
      </div>
    {/if}

    {#if mobileTab === 'chat'}
      <div class="flex w-full flex-col lg:hidden">
        <div
          class="flex items-center gap-2 border-b border-[var(--border-color)] bg-[var(--bg-primary)] px-4 py-3"
        >
          <button
            type="button"
            onclick={() => (mobileTab = 'conversations')}
            class="text-[var(--text-secondary)] transition-colors hover:text-[var(--text-primary)]"
            aria-label="返回对话列表"
          >
            <svg
              class="h-6 w-6"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                d="M15 19l-7-7 7-7"
              />
            </svg>
          </button>
          <h2 class="flex-1 font-semibold text-[var(--text-primary)]">对话</h2>
        </div>
        <div class="flex flex-1">
          <ChatWindow
            conversationUuid={selectedConversationUuid}
            onNewMessage={loadConversations}
          />
        </div>
      </div>
    {/if}

    <div class="hidden flex-1 lg:flex">
      <ChatWindow
        conversationUuid={selectedConversationUuid}
        onNewMessage={loadConversations}
      />
    </div>

    <div
      class="fixed right-0 bottom-0 left-0 border-t border-[var(--border-color)] bg-[var(--bg-primary)] pb-[env(safe-area-inset-bottom)] lg:hidden"
    >
      <div class="flex justify-around">
        <button
          type="button"
          onclick={() => (mobileTab = 'contacts')}
          class="flex flex-1 flex-col items-center py-3"
          class:text-[hsl(var(--primary))]={mobileTab === 'contacts'}
          class:text-[var(--text-secondary)]={mobileTab !== 'contacts'}
        >
          <svg
            class="h-6 w-6"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z"
            />
          </svg>
          <span class="mt-1 text-xs">联系人</span>
        </button>

        <button
          type="button"
          onclick={() => (mobileTab = 'conversations')}
          class="flex flex-1 flex-col items-center py-3"
          class:text-[hsl(var(--primary))]={mobileTab === 'conversations'}
          class:text-[var(--text-secondary)]={mobileTab !== 'conversations'}
        >
          <svg
            class="h-6 w-6"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z"
            />
          </svg>
          <span class="mt-1 text-xs">聊天</span>
        </button>

        <button
          type="button"
          onclick={() => (mobileTab = 'chat')}
          class="flex flex-1 flex-col items-center py-3"
          class:text-[hsl(var(--primary))]={mobileTab === 'chat'}
          class:text-[var(--text-secondary)]={mobileTab !== 'chat'}
        >
          <svg
            class="h-6 w-6"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M3 10h18M3 14h18m-9-4v8m-7 0h14a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z"
            />
          </svg>
          <span class="mt-1 text-xs">对话</span>
        </button>
      </div>
    </div>
  </div>
</div>
