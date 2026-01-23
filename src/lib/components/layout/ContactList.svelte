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
  class="flex h-full flex-col border-r border-[var(--border-color)] bg-[var(--bg-primary)]"
>
  <div class="border-b border-[var(--border-color)] px-4 py-3">
    <h2 class="font-semibold text-[var(--text-primary)]">联系人</h2>
  </div>

  <div class="flex-1 overflow-y-auto">
    {#each devices as device (device.uuid)}
      <button
        type="button"
        onclick={() => handleContactClick(device)}
        class="flex w-full items-center gap-3 px-4 py-3 transition-colors hover:bg-[var(--bg-tertiary)]
          {selectedUuid === device.uuid
          ? 'bg-[hsl(var(--accent))] dark:bg-[hsl(var(--accent))]'
          : ''}"
      >
        <div
          class="flex h-10 w-10 flex-shrink-0 items-center justify-center rounded-full
            bg-gradient-to-br from-[hsl(var(--message-other-gradient-from))] to-[hsl(var(--message-other-gradient-to))] text-sm font-semibold text-white"
        >
          {(device.nickname?.charAt(0) || '?').toUpperCase()}
        </div>
        <div class="min-w-0 flex-1 text-left">
          <div class="truncate font-medium text-[var(--text-primary)]">
            {device.nickname || '未知设备'}
          </div>
          <div class="flex items-center gap-2 text-sm">
            <span class="truncate text-[var(--text-secondary)]">
              {device.ip_address}:{device.port}
            </span>
            {#if device.is_online}
              <span class="h-2 w-2 rounded-full bg-[hsl(var(--online-status))]"
              ></span>
            {:else}
              <span class="h-2 w-2 rounded-full bg-[hsl(var(--offline-status))]"
              ></span>
            {/if}
          </div>
        </div>
      </button>
    {/each}

    {#if devices.length === 0}
      <div
        class="flex h-full flex-col items-center justify-center px-4 text-[var(--text-secondary)]"
      >
        <p>暂无在线设备</p>
        <p class="mt-1 text-sm">等待其他设备上线...</p>
      </div>
    {/if}
  </div>
</div>
