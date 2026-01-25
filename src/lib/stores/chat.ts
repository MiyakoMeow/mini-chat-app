import { writable, derived, get } from 'svelte/store';
import type { Message, Conversation } from '$lib/types';

export const messages = writable<Map<string, Message[]>>(new Map());

export const conversations = writable<Conversation[]>([]);

export const unreadCount = derived([messages], ([$messages]) => {
  let count = 0;
  $messages.forEach((msgs) => {
    count += msgs.filter((m) => !m.is_read).length;
  });
  return count;
});

export function addMessage(conversationUuid: string, message: Message) {
  messages.update((msgs) => {
    const existing = msgs.get(conversationUuid) || [];
    msgs.set(conversationUuid, [...existing, message]);
    return msgs;
  });
}

export function getMessages(conversationUuid: string): Message[] {
  return get(messages).get(conversationUuid) || [];
}

export function setMessages(conversationUuid: string, newMessages: Message[]) {
  messages.update((msgs) => {
    msgs.set(conversationUuid, newMessages);
    return msgs;
  });
}
