<script lang="ts">
  import { onMount } from 'svelte';
  import type { Message } from '$lib/types';
  import { MessageType } from '$lib/models';
  import { fileApi } from '$lib/api/chat';
  import { formatTime } from '$lib/utils';
  import Avatar from '$lib/components/ui/Avatar.svelte';
  import FileText from '@lucide/svelte/icons/file-text';
  import X from '@lucide/svelte/icons/x';

  interface Props {
    message: Message;
    isSelf: boolean;
  }

  let { message, isSelf }: Props = $props();
  let fileDataUrl: string | null = $state(null);
  let isLoading = $state(true);
  let downloadError = $state(false);

  onMount(() => {
    const loadFile = async () => {
      if (message.file_path && message.message_type !== MessageType.Text) {
        try {
          const data = await fileApi.downloadFile(message.file_path);
          const mimeType =
            message.message_type === MessageType.Image
              ? 'image/jpeg'
              : 'application/octet-stream';
          const arrayBuffer = new ArrayBuffer(data.length);
          const uint8Array = new Uint8Array(arrayBuffer);
          uint8Array.set(data);
          const blob = new Blob([arrayBuffer], { type: mimeType });
          fileDataUrl = URL.createObjectURL(blob);
        } catch (error) {
          console.error('加载文件失败:', error);
          downloadError = true;
        } finally {
          isLoading = false;
        }
      } else {
        isLoading = false;
      }
    };

    loadFile();

    return () => {
      if (fileDataUrl) {
        URL.revokeObjectURL(fileDataUrl);
      }
    };
  });

  function formatFileSize(bytes: number | undefined): string {
    if (!bytes) return '';
    const kb = bytes / 1024;
    const mb = kb / 1024;
    if (mb >= 1) return `${mb.toFixed(2)} MB`;
    if (kb >= 1) return `${kb.toFixed(2)} KB`;
    return `${bytes} B`;
  }

  function handleDownload() {
    if (!fileDataUrl || !message.file_path) return;

    const link = document.createElement('a');
    link.href = fileDataUrl;
    link.download = message.file_path;
    link.click();
  }
</script>

<div class="mb-4 flex gap-3 {isSelf ? 'flex-row-reverse' : 'flex-row'}">
  <Avatar
    name={isSelf ? '我' : message.from_uuid}
    variant={isSelf ? 'self' : 'other'}
  />

  <div
    class="flex flex-col {isSelf
      ? 'items-end'
      : 'items-start'} max-w-[85%] sm:max-w-[70%]"
  >
    <div
      class="rounded-lg px-4 py-2 shadow-sm
        {isSelf
        ? 'bg-gradient-to-r from-[hsl(var(--message-self-gradient-from))] to-[hsl(var(--message-self-gradient-to))] text-white'
        : 'bg-[var(--bubble-other)] text-[var(--text-primary)]'}"
    >
      {#if message.message_type === MessageType.Text}
        <p class="break-words">{message.content}</p>
      {:else if message.message_type === MessageType.Image}
        {#if isLoading}
          <div class="flex h-32 w-32 items-center justify-center">
            <div
              class="h-8 w-8 animate-spin rounded-full border-4 border-[var(--border-color)] border-t-[hsl(var(--ring))]"
            ></div>
          </div>
        {:else if downloadError}
          <div class="flex items-center gap-2 text-[hsl(var(--destructive))]">
            <X class="h-5 w-5" />
            <span>加载失败</span>
          </div>
        {:else if fileDataUrl}
          <button
            type="button"
            onclick={handleDownload}
            onkeydown={(e) => {
              if (e.key === 'Enter' || e.key === ' ') {
                handleDownload();
              }
            }}
            class="border-none bg-transparent p-0"
            aria-label="下载图片"
          >
            <img
              src={fileDataUrl}
              alt="图片 (点击下载)"
              class="max-h-[400px] max-w-[250px] cursor-pointer rounded sm:max-w-[300px]"
            />
          </button>
        {/if}
      {:else}
        <div class="flex items-center gap-3">
          <div
            class="flex h-12 w-12 flex-shrink-0 items-center justify-center rounded bg-[var(--bg-tertiary)]"
          >
            <FileText class="h-6 w-6 text-[var(--text-secondary)]" />
          </div>
          <div>
            <p class="text-sm font-medium">文件</p>
            {#if message.file_size}
              <p class="text-xs opacity-70">
                {formatFileSize(message.file_size)}
              </p>
            {/if}
          </div>
        </div>
      {/if}
    </div>
    <div class="mt-1 text-xs text-[var(--text-secondary)]">
      {formatTime(message.timestamp)}
    </div>
  </div>
</div>
