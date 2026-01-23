<script lang="ts">
  import { onMount } from 'svelte';
  import type { Message } from '$lib/types';
  import { MessageType } from '$lib/models';
  import { fileApi } from '$lib/api/chat';

  interface Props {
    message: Message;
    isSelf: boolean;
  }

  let { message, isSelf }: Props = $props();
  let fileDataUrl: string | null = $state(null);
  let isLoading = $state(true);
  let downloadError = $state(false);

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
  <div
    class="flex h-10 w-10 flex-shrink-0 items-center justify-center rounded-full text-sm font-semibold text-white
      {isSelf ? 'bg-gradient-to-br' : 'bg-gradient-to-br'}
      {isSelf
      ? 'from-[hsl(var(--message-self-gradient-from))] to-[hsl(var(--message-self-gradient-to))]'
      : 'from-[hsl(var(--message-other-gradient-from))] to-[hsl(var(--message-other-gradient-to))]'}"
  >
    {isSelf ? '我' : message.from_uuid?.charAt(0).toUpperCase() || '?'}
  </div>

  <div class="flex flex-col {isSelf ? 'items-end' : 'items-start'} max-w-[70%]">
    <div
      class="rounded-lg px-4 py-2 shadow-sm
        {isSelf
        ? 'bg-gradient-to-r from-[hsl(var(--message-self-gradient-from))] to-[hsl(var(--message-self-gradient-to))] text-white'
        : 'bg-white text-gray-800 dark:bg-[var(--bubble-other)] dark:text-[var(--text-primary)]'}"
    >
      {#if message.message_type === MessageType.Text}
        <p class="break-words">{message.content}</p>
      {:else if message.message_type === MessageType.Image}
        {#if isLoading}
          <div class="flex h-32 w-32 items-center justify-center">
            <div
              class="h-8 w-8 animate-spin rounded-full border-4 border-gray-300 border-t-indigo-500"
            ></div>
          </div>
        {:else if downloadError}
          <div class="flex items-center gap-2 text-red-500">
            <svg
              class="h-5 w-5"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                d="M6 18L18 6M6 6l12 12"
              />
            </svg>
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
          >
            <img
              src={fileDataUrl}
              alt="图片 (点击下载)"
              class="max-h-[400px] max-w-[300px] cursor-pointer rounded"
            />
          </button>
        {/if}
      {:else}
        <div class="flex items-center gap-3">
          <div
            class="flex h-12 w-12 flex-shrink-0 items-center justify-center rounded bg-gray-100 dark:bg-gray-700"
          >
            <svg
              class="h-6 w-6 text-gray-600 dark:text-gray-400"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"
              />
            </svg>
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
