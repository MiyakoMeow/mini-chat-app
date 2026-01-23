<script lang="ts">
  import { goto } from '$app/navigation';
  import type { Device } from '$lib/types';

  interface Props {
    devices: Device[];
    selectedUuid: string | null;
  }

  let { devices, selectedUuid }: Props = $props();

  async function handleContactClick(device: Device) {
    await goto(`/chat/${device.uuid}`);
  }
</script>

<div
  class="flex h-full flex-col border-r border-gray-200 bg-white dark:border-[var(--border-color)] dark:bg-[var(--bg-primary)]"
>
  <div
    class="border-b border-gray-200 px-4 py-3 dark:border-[var(--border-color)]"
  >
    <h2 class="font-semibold text-gray-800 dark:text-[var(--text-primary)]">
      联系人
    </h2>
  </div>

  <div class="flex-1 overflow-y-auto">
    {#each devices as device (device.uuid)}
      <button
        type="button"
        onclick={() => handleContactClick(device)}
        class="flex w-full items-center gap-3 px-4 py-3 transition-colors hover:bg-gray-50 dark:hover:bg-gray-800
          {selectedUuid === device.uuid
          ? 'bg-blue-50 dark:bg-blue-900/20'
          : ''}"
      >
        <div
          class="flex h-10 w-10 flex-shrink-0 items-center justify-center rounded-full
            bg-gradient-to-br from-indigo-500 to-purple-600 text-sm font-semibold text-white"
        >
          {device.nickname.charAt(0).toUpperCase()}
        </div>
        <div class="min-w-0 flex-1 text-left">
          <div
            class="truncate font-medium text-gray-800 dark:text-[var(--text-primary)]"
          >
            {device.nickname}
          </div>
          <div class="flex items-center gap-2 text-sm">
            <span
              class="truncate text-gray-600 dark:text-[var(--text-secondary)]"
            >
              {device.ip_address}:{device.port}
            </span>
            {#if device.is_online}
              <span class="h-2 w-2 rounded-full bg-green-500"></span>
            {:else}
              <span class="h-2 w-2 rounded-full bg-gray-400"></span>
            {/if}
          </div>
        </div>
      </button>
    {/each}

    {#if devices.length === 0}
      <div
        class="flex h-full flex-col items-center justify-center px-4 text-gray-600 dark:text-[var(--text-secondary)]"
      >
        <p>暂无在线设备</p>
        <p class="mt-1 text-sm">等待其他设备上线...</p>
      </div>
    {/if}
  </div>
</div>
