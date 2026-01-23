<script lang="ts">
  import { onMount } from 'svelte';
  import { deviceApi, chatApi } from '$lib/api/chat';
  import { onlineDevices, selectedDevice } from '$lib/stores/device';
  import type { Device, Conversation } from '$lib/types';

  let devices: Device[] = [];
  let conversations: Conversation[] = [];
  let selectedDeviceUuid: string | null = null;
  let isLoading = true;

  onMount(async () => {
    await loadDevices();
    await loadConversations();

    setInterval(async () => {
      await loadDevices();
      await loadConversations();
    }, 5000);
  });

  async function loadDevices() {
    isLoading = true;
    try {
      const loadedDevices = await deviceApi.getDevices();
      devices = loadedDevices;
      onlineDevices.set(loadedDevices);
    } catch (error) {
      console.error('加载设备失败:', error);
    } finally {
      isLoading = false;
    }
  }

  async function loadConversations() {
    try {
      const loadedConvs = await chatApi.getConversations();
      conversations = loadedConvs;
    } catch (error) {
      console.error('加载对话失败:', error);
    }
  }

  function selectDevice(device: Device) {
    selectedDeviceUuid = device.uuid;
    window.location.href = `/chat/${device.uuid}`;
  }

  function getDeviceStatus(device: Device) {
    if (device.is_online) {
      return {
        text: '在线',
        class: 'text-green-500',
        dot: 'bg-green-500',
      };
    }
    return {
      text: '离线',
      class: 'text-gray-400',
      dot: 'bg-gray-400',
    };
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
</script>

<div class="flex h-screen flex-col">
  <div
    class="flex items-center justify-between border-b border-gray-200 px-6 py-4"
  >
    <h1 class="text-xl font-semibold">局域网聊天</h1>
    <div class="flex gap-8">
      <span class="text-sm text-green-600">在线设备: {devices.length}</span>
      <span class="text-sm text-gray-600"
        >未读消息: {conversations.reduce(
          (sum, c) => sum + c.unread_count,
          0
        )}</span
      >
    </div>
  </div>

  <div class="flex flex-1 gap-2 overflow-hidden p-2">
    <div
      class="flex flex-1 flex-col overflow-hidden rounded-lg border border-gray-200 bg-white"
    >
      <h2
        class="border-b border-gray-200 px-6 py-4 text-lg font-semibold text-gray-800"
      >
        在线设备
      </h2>
      {#if isLoading}
        <p class="flex flex-1 items-center justify-center text-gray-600">
          扫描设备中...
        </p>
      {:else if devices.length > 0}
        <div class="flex-1 overflow-y-auto">
          {#each devices as device}
            <button
              class="flex items-center gap-4 p-4 transition-colors hover:bg-gray-50 {selectedDeviceUuid ===
              device.uuid
                ? 'bg-blue-50'
                : ''}"
              onclick={() => selectDevice(device)}
              onkeydown={(e) => e.key === 'Enter' && selectDevice(device)}
              type="button"
            >
              <div
                class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full bg-gradient-to-br from-indigo-500 to-purple-600 text-lg font-semibold text-white"
              >
                {device.nickname.charAt(0).toUpperCase()}
              </div>
              <div class="flex min-w-0 flex-1 flex-col justify-center">
                <div class="font-medium text-gray-800">{device.nickname}</div>
                <div class="flex items-center gap-2 text-sm">
                  <span class="text-gray-600"
                    >{device.ip_address}:{device.port}</span
                  >
                  {#if device.is_online}
                    <span class="text-green-500">在线</span>
                    <span class="h-2 w-2 rounded-full bg-green-500"></span>
                  {:else}
                    <span class="text-gray-400">离线</span>
                    <span class="h-2 w-2 rounded-full bg-gray-400"></span>
                  {/if}
                </div>
              </div>
            </button>
          {/each}
        </div>
      {:else}
        <div
          class="flex flex-1 flex-col items-center justify-center space-y-2 text-gray-600"
        >
          <p>暂无在线设备</p>
          <p>等待其他设备上线...</p>
        </div>
      {/if}
    </div>

    <div
      class="flex flex-1 flex-col overflow-hidden rounded-lg border border-gray-200 bg-white"
    >
      <h2
        class="border-b border-gray-200 px-6 py-4 text-lg font-semibold text-gray-800"
      >
        聊天记录
      </h2>
      {#if conversations.length > 0}
        <div class="flex-1 overflow-y-auto">
          {#each conversations as conv}
            <button
              class="flex items-center gap-4 p-4 transition-colors hover:bg-gray-50"
              onclick={() => (window.location.href = `/chat/${conv.peer_uuid}`)}
              type="button"
            >
              <div
                class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full bg-gradient-to-br from-indigo-500 to-purple-600 text-lg font-semibold text-white"
              >
                {conv.peer_nickname.charAt(0).toUpperCase()}
              </div>
              <div class="flex min-w-0 flex-1 flex-col justify-center">
                <div class="relative font-medium text-gray-800">
                  {conv.peer_nickname}
                  {#if conv.unread_count > 0}
                    <span
                      class="absolute -top-1 -right-2 rounded-full bg-red-500 px-1.5 py-0.5 text-xs font-bold text-white"
                    >
                      {conv.unread_count}
                    </span>
                  {/if}
                </div>
                <div class="text-sm">
                  {#if conv.last_message}
                    {conv.last_message.length > 30
                      ? conv.last_message.slice(0, 30) + '...'
                      : conv.last_message}
                  {:else}
                    <span class="text-gray-400 italic">暂无消息</span>
                  {/if}
                </div>
                <div class="text-xs text-gray-400">
                  {formatTime(conv.last_message_time)}
                </div>
              </div>
            </button>
          {/each}
        </div>
      {:else}
        <div class="flex flex-1 items-center justify-center text-gray-600">
          <p>暂无聊天记录</p>
        </div>
      {/if}
    </div>
  </div>
</div>
