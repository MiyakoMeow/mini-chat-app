<script lang="ts">
  import { fileApi } from '$lib/api/chat';
  import { MessageType } from '$lib/models';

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
  let selectedFile: {
    data: Uint8Array;
    name: string;
    extension: string;
    type: 'image' | 'video' | 'file';
  } | null = $state(null);
  let showPreview = $state(false);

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
        messageType = MessageType.Image;
      }

      await onSendFile(fileId, selectedFile.data.length, messageType);

      selectedFile = null;
      showPreview = false;
    } catch (error) {
      console.error('发送文件失败:', error);
      selectedFile = null;
      showPreview = false;
    }
  }

  function handleCancelFile() {
    selectedFile = null;
    showPreview = false;
  }
</script>

<div
  class="border-t border-gray-200 bg-white px-4 py-3 dark:border-[var(--border-color)] dark:bg-[var(--bg-primary)]"
>
  {#if showPreview && selectedFile}
    <div
      class="mb-3 flex items-center gap-3 rounded-lg bg-[var(--bg-tertiary)] p-3"
    >
      {#if selectedFile.type === 'image'}
        <img
          src={URL.createObjectURL(
            new Blob([new Uint8Array(selectedFile.data)], {
              type: 'image/jpeg',
            })
          )}
          alt="预览"
          class="h-16 w-16 rounded object-cover"
        />
      {:else}
        <div
          class="flex h-16 w-16 items-center justify-center rounded bg-[var(--bg-secondary)]"
        >
          <svg
            class="h-8 w-8 text-[var(--text-secondary)]"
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
          d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z"
        />
      </svg>
    </button>

    <input
      type="text"
      bind:this={inputElement}
      bind:value={input}
      onkeydown={handleKeydown}
      placeholder="输入消息..."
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
