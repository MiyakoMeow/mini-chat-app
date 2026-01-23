import { writable, derived } from 'svelte/store';
import type { Device, Message, Conversation } from '$lib/types';

export const devices = writable<Device[]>([]);

export const selectedDevice = writable<Device | null>(null);

export const messages = writable<Map<string, Message[]>>(new Map());

export const conversations = writable<Conversation[]>([]);

export const unreadCount = derived([messages], ([$messages]) => {
  let count = 0;
  $messages.forEach((msgs) => {
    count += msgs.filter((m) => !m.is_read).length;
  });
  return count;
});

export function selectDevice(device: Device) {
  selectedDevice.set(device);
}

export function addMessage(conversationUuid: string, message: Message) {
  messages.update((msgs) => {
    const existing = msgs.get(conversationUuid) || [];
    return msgs.set(conversationUuid, [...existing, message]);
  });
}

export function getMessages(conversationUuid: string): Message[] {
  let result: Message[] = [];
  messages.subscribe((msgs) => {
    result = msgs.get(conversationUuid) || [];
  })();
  return result;
}
