<script lang="ts">
  import { fileApi } from '$lib/api/chat';
  import { MessageType } from '$lib/models';
  import Image from '@lucide/svelte/icons/image';
  import FileText from '@lucide/svelte/icons/file-text';
  import X from '@lucide/svelte/icons/x';
  import { onDestroy } from 'svelte';

  interface Props {
    disabled?: boolean;
    onSend: (content: string) => void;
    onSendFile?: (
      fileId: string,
      fileSize: number,
      messageType: MessageType
    ) => void;
  }

  let { disabled = false, onSend, onSendFile }: Props = $props();
  let input = $state('');
  let inputElement: HTMLInputElement;
  let fileInputElement: HTMLInputElement;
  let blobUrl = $state<string | null>(null);
  let blobUrls: string[] = $state([]);
  let selectedFile = $state<{
    data: Uint8Array;
    name: string;
    extension: string;
    type: 'image' | 'video' | 'file';
  } | null>(null);
  let showPreview = $state(false);

  // 组件卸载时释放 Blob URL
  onDestroy(() => {
    blobUrls.forEach((url) => {
      URL.revokeObjectURL(url);
    });
    blobUrls = [];
    if (blobUrl) {
      URL.revokeObjectURL(blobUrl);
      blobUrl = null;
    }
  });

  function handleSubmit() {
    const content = input.trim();
    if (!content || disabled) {
      return;
    }
    onSend(content);
    input = '';
    if (inputElement) {
      inputElement.focus();
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      if (showPreview) {
        handleSendFile();
      } else {
        handleSubmit();
      }
    }
  }

  async function handleFileSelect() {
    if (fileInputElement) {
      fileInputElement.click();
    }
  }

  const IMAGE_EXTENSIONS = ['png', 'jpg', 'jpeg', 'gif', 'webp'];
  const VIDEO_EXTENSIONS = ['mp4', 'mov', 'avi', 'mkv', 'webm', 'flv'];

  async function handleFileChange(event: Event) {
    const target = event.target as HTMLInputElement;
    const file = target.files?.[0];
    if (!file) return;

    try {
      // 清理旧的 Blob URLs
      blobUrls.forEach((url) => {
        URL.revokeObjectURL(url);
      });
      blobUrls = [];

      // 释放旧的 blobUrl
      if (blobUrl) {
        URL.revokeObjectURL(blobUrl);
        blobUrl = null;
      }

      const data = await file.arrayBuffer();
      const extension = file.name.split('.').pop() || '';
      const extensionLower = extension.toLowerCase();
      const isImage = IMAGE_EXTENSIONS.includes(extensionLower);
      const isVideo = VIDEO_EXTENSIONS.includes(extensionLower);

      selectedFile = {
        data: new Uint8Array(data),
        name: file.name,
        extension,
        type: isImage ? 'image' : isVideo ? 'video' : 'file',
      };
      showPreview = true;
    } catch (error) {
      console.error('读取文件失败:', error);
    }

    target.value = '';
  }

  async function handleSendFile() {
    if (!selectedFile || !onSendFile) return;

    try {
      const fileId = await fileApi.uploadFile(
        selectedFile.data,
        selectedFile.extension
      );
      let messageType: MessageType;
      if (selectedFile.type === 'image') {
        messageType = MessageType.Image;
      } else if (selectedFile.type === 'video') {
        messageType = MessageType.Video;
      } else {
        messageType = MessageType.File;
      }

      await onSendFile(fileId, selectedFile.data.length, messageType);

      selectedFile = null;
      showPreview = false;

      // 释放 Blob URL
      blobUrls.forEach((url) => {
        URL.revokeObjectURL(url);
      });
      blobUrls = [];
      if (blobUrl) {
        URL.revokeObjectURL(blobUrl);
        blobUrl = null;
      }
    } catch (error) {
      console.error('发送文件失败:', error);
      selectedFile = null;
      showPreview = false;

      // 释放 Blob URL
      blobUrls.forEach((url) => {
        URL.revokeObjectURL(url);
      });
      blobUrls = [];
      if (blobUrl) {
        URL.revokeObjectURL(blobUrl);
        blobUrl = null;
      }
    }
  }

  function handleCancelFile() {
    selectedFile = null;
    showPreview = false;

    // 释放 Blob URL
    blobUrls.forEach((url) => {
      URL.revokeObjectURL(url);
    });
    blobUrls = [];
    if (blobUrl) {
      URL.revokeObjectURL(blobUrl);
      blobUrl = null;
    }
  }
</script>

<div
  class="border-t border-[var(--border-color)] bg-[var(--bg-primary)] px-4 py-3"
>
  {#if showPreview && selectedFile}
    <div
      class="mb-3 flex items-center gap-3 rounded-lg bg-[var(--bg-tertiary)] p-3"
    >
      {#if selectedFile.type === 'image'}
        {@const previewUrl = blobUrl =
          blobUrl ||
          URL.createObjectURL(
            new Blob([selectedFile.data.slice()], {
              type: 'image/jpeg',
            })
          )}
        {#if previewUrl !== blobUrl}
          {(blobUrl = URL.createObjectURL(
            new Blob([selectedFile.data.slice()], {
              type: 'image/jpeg',
            })
          ))}
        {/if}
        {#if previewUrl !== blobUrl}
          {blobUrls.push(previewUrl)}
        {/if}
        <img
          src={previewUrl}
          alt="预览"
          class="h-16 w-16 rounded object-cover"
        />
      {:else}
        <div
          class="flex h-16 w-16 items-center justify-center rounded bg-[var(--bg-secondary)]"
        >
          <FileText class="h-8 w-8 text-[var(--text-secondary)]" />
        </div>
      {/if}
      <div class="flex-1">
        <p class="text-sm font-medium text-[var(--text-primary)]">
          {selectedFile.name}
        </p>
        <p class="text-xs text-[var(--text-secondary)]">
          {(selectedFile.data.length / 1024).toFixed(2)} KB
        </p>
      </div>
      <button
        type="button"
        onclick={handleCancelFile}
        aria-label="取消选择"
        class="rounded-full p-1 text-[var(--text-secondary)] hover:bg-[var(--bg-secondary)] hover:text-[var(--text-primary)]"
      >
        <X class="h-5 w-5" />
      </button>
    </div>
  {/if}

  <div class="flex items-center gap-3">
    <input
      type="file"
      bind:this={fileInputElement}
      onchange={handleFileChange}
      accept="image/*,.pdf,.doc,.docx,.txt,.zip,.rar"
      class="hidden"
    />
    <button
      type="button"
      onclick={handleFileSelect}
      class="rounded-lg p-2 text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]"
      title="选择文件"
      {disabled}
    >
      <Image class="h-6 w-6" />
    </button>

    <input
      type="text"
      bind:this={inputElement}
      bind:value={input}
      onkeydown={handleKeydown}
      placeholder="输入消息..."
      aria-label="消息输入框"
      {disabled}
      class="flex-1 resize-none rounded-lg border border-[var(--border-color)] bg-[var(--bg-primary)] px-4 py-2 text-[var(--text-primary)] placeholder-[var(--text-secondary)] focus:ring-2 focus:ring-[hsl(var(--ring))] focus:outline-none disabled:cursor-not-allowed disabled:opacity-50"
      autocomplete="off"
    />
    <button
      type="button"
      onclick={showPreview ? handleSendFile : handleSubmit}
      disabled={!(showPreview || input.trim()) || disabled}
      class="rounded-lg bg-gradient-to-r from-[hsl(var(--message-self-gradient-from))] to-[hsl(var(--message-self-gradient-to))] px-6 py-2 font-medium text-white transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
    >
      {showPreview ? '发送文件' : '发送'}
    </button>
  </div>
</div>
