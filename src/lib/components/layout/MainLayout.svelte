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

  function selectContact(device: Device) {
    selectedContactUuid = device.uuid;
    selectedConversationUuid = device.uuid;
  }

  function selectConversation(conversation: Conversation) {
    selectedConversationUuid = conversation.peer_uuid;
  }
</script>

<div class="flex h-screen flex-col">
  <div
    class="flex items-center justify-between border-b border-gray-200 bg-white px-4 py-3 dark:border-[var(--border-color)] dark:bg-[var(--bg-primary)]"
  >
    <h1
      class="text-lg font-semibold text-gray-800 dark:text-[var(--text-primary)]"
    >
      局域网聊天
    </h1>
    <div class="flex items-center gap-4">
      <span class="text-sm text-green-600 dark:text-green-400">
        在线: {devices.length}
      </span>
      <span class="text-sm text-gray-600 dark:text-[var(--text-secondary)]">
        未读: {conversations.reduce((sum, c) => sum + c.unread_count, 0)}
      </span>
      <ThemeToggle />
    </div>
  </div>

  <div class="flex flex-1 overflow-hidden">
    <div class="hidden lg:flex lg:w-[280px]">
      <ContactList
        {devices}
        selectedUuid={selectedContactUuid}
        onSelect={selectContact}
      />
    </div>

    <div class="w-full lg:w-[320px] xl:w-[350px]">
      <ConversationList
        {conversations}
        selectedUuid={selectedConversationUuid}
        onSelect={selectConversation}
      />
    </div>

    <div class="hidden flex-1 lg:flex">
      <ChatWindow
        conversationUuid={selectedConversationUuid}
        onNewMessage={loadConversations}
      />
    </div>
  </div>
</div>
