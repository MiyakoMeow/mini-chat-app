<script lang="ts">
  import { cn } from '$lib/utils';

  interface Props {
    name?: string;
    src?: string;
    size?: 'sm' | 'md' | 'lg';
    variant?: 'self' | 'other';
    class?: string;
  }

  let {
    name,
    src,
    size = 'md',
    variant = 'other',
    class: className = '',
  }: Props = $props();

  const sizeClasses = {
    sm: 'h-8 w-8 text-xs',
    md: 'h-10 w-10 text-sm',
    lg: 'h-12 w-12 text-base',
  };

  const variantClasses = {
    self: 'from-[hsl(var(--message-self-gradient-from))] to-[hsl(var(--message-self-gradient-to))]',
    other:
      'from-[hsl(var(--message-other-gradient-from))] to-[hsl(var(--message-other-gradient-to))]',
  };

  const initial = $derived(name ? name.charAt(0).toUpperCase() : '?');
</script>

<div
  class={cn(
    'flex items-center justify-center rounded-full font-semibold text-white',
    'bg-gradient-to-br',
    sizeClasses[size],
    variantClasses[variant],
    className
  )}
>
  {#if src}
    <img
      {src}
      alt={name || 'Avatar'}
      class="h-full w-full rounded-full object-cover"
    />
  {:else}
    {initial}
  {/if}
</div>
