<script lang="ts">
  import { onMount } from 'svelte';
  import type { Device, Conversation } from '$lib/types';
  import { deviceApi, chatApi } from '$lib/api/chat';
  import ContactList from '$lib/components/layout/ContactList.svelte';
  import ConversationList from '$lib/components/layout/ConversationList.svelte';
  import ChatWindow from '$lib/components/chat/ChatWindow.svelte';
  import ThemeToggle from '$lib/components/theme/ThemeToggle.svelte';
  import Users from '@lucide/svelte/icons/users';
  import MessageSquare from '@lucide/svelte/icons/message-square';
  import MessageSquareText from '@lucide/svelte/icons/message-square-text';
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';

  let devices: Device[] = $state([]);
  let conversations: Conversation[] = $state([]);
  let selectedConversationUuid: string | null = $state(null);
  let selectedContactUuid: string | null = $state(null);
  let lastDevicesUpdate = $state(0);
  let lastConversationsUpdate = $state(0);

  type MobileTab = 'contacts' | 'conversations' | 'chat';
  let mobileTab: MobileTab = $state('conversations');

  onMount(() => {
    loadDevices();
    loadConversations();

    const interval = setInterval(() => {
      const now = Date.now();
      // 优化：避免频繁请求，至少间隔 5 秒
      if (now - lastDevicesUpdate >= 5000) {
        loadDevices();
      }
      if (now - lastConversationsUpdate >= 5000) {
        loadConversations();
      }
    }, 5000);

    return () => clearInterval(interval);
  });

  async function loadDevices() {
    try {
      const newDevices = await deviceApi.getDevices();
      // 只有当数据变化时才更新
      if (JSON.stringify(newDevices) !== JSON.stringify(devices)) {
        devices = newDevices;
        lastDevicesUpdate = Date.now();
      }
    } catch (error) {
      console.error('加载设备失败:', error);
    }
  }

  async function loadConversations() {
    try {
      const newConversations = await chatApi.getConversations();
      // 只有当数据变化时才更新
      if (JSON.stringify(newConversations) !== JSON.stringify(conversations)) {
        conversations = newConversations;
        lastConversationsUpdate = Date.now();
      }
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
            <ChevronLeft class="h-6 w-6" />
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
      {#if selectedConversationUuid}
        <ChatWindow
          conversationUuid={selectedConversationUuid}
          onNewMessage={loadConversations}
        />
      {:else}
        <div
          class="flex h-full flex-col items-center justify-center space-y-2 text-[var(--text-secondary)]"
        >
          <p>选择一个对话开始聊天</p>
          <p class="mt-1 text-sm">或者从联系人列表选择设备</p>
        </div>
      {/if}
    </div>

    <div
      class="fixed right-0 bottom-0 left-0 z-50 border-t border-[var(--border-color)] bg-[var(--bg-primary)] pb-[env(safe-area-inset-bottom)] lg:hidden"
    >
      <div class="flex justify-around">
        <button
          type="button"
          onclick={() => (mobileTab = 'contacts')}
          class="flex flex-1 flex-col items-center py-3"
          class:text-[hsl(var(--primary))]={mobileTab === 'contacts'}
          class:text-[var(--text-secondary)]={mobileTab !== 'contacts'}
          aria-label="联系人标签页"
        >
          <Users class="h-6 w-6" />
          <span class="mt-1 text-xs">联系人</span>
        </button>

        <button
          type="button"
          onclick={() => (mobileTab = 'conversations')}
          class="flex flex-1 flex-col items-center py-3"
          class:text-[hsl(var(--primary))]={mobileTab === 'conversations'}
          class:text-[var(--text-secondary)]={mobileTab !== 'conversations'}
          aria-label="聊天标签页"
        >
          <MessageSquare class="h-6 w-6" />
          <span class="mt-1 text-xs">聊天</span>
        </button>

        <button
          type="button"
          onclick={() => (mobileTab = 'chat')}
          class="flex flex-1 flex-col items-center py-3"
          class:text-[hsl(var(--primary))]={mobileTab === 'chat'}
          class:text-[var(--text-secondary)]={mobileTab !== 'chat'}
          aria-label="对话标签页"
        >
          <MessageSquareText class="h-6 w-6" />
          <span class="mt-1 text-xs">对话</span>
        </button>
      </div>
    </div>
  </div>
</div>
