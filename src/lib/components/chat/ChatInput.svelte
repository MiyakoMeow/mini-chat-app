<script lang="ts">
  interface Props {
    disabled?: boolean;
    onSend: (content: string) => void;
  }

  let { disabled = false, onSend }: Props = $props();
  let input = $state('');
  let inputElement: HTMLInputElement;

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
      handleSubmit();
    }
  }
</script>

<div
  class="border-t border-gray-200 bg-white px-4 py-3 dark:border-[var(--border-color)] dark:bg-[var(--bg-primary)]"
>
  <div class="flex items-center gap-3">
    <input
      type="text"
      bind:this={inputElement}
      bind:value={input}
      onkeydown={handleKeydown}
      placeholder="输入消息..."
      {disabled}
      class="flex-1 resize-none rounded-lg border border-gray-300 bg-white px-4
        py-2 text-gray-800
        placeholder-gray-400 focus:ring-2
        focus:ring-indigo-500 focus:outline-none
        disabled:cursor-not-allowed disabled:opacity-50 dark:border-gray-600
        dark:bg-[var(--bg-tertiary)] dark:text-[var(--text-primary)]
        dark:placeholder-gray-500"
      autocomplete="off"
    />
    <button
      type="button"
      onclick={handleSubmit}
      disabled={!input.trim() || disabled}
      class="rounded-lg bg-gradient-to-r from-indigo-500 to-purple-600 px-6 py-2
        font-medium text-white
        transition-opacity hover:opacity-90
        disabled:cursor-not-allowed disabled:opacity-50"
    >
      发送
    </button>
  </div>
</div>
