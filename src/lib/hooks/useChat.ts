import { tick } from 'svelte';
import type { Message, Device } from '$lib/types';
import { MessageType } from '$lib/models';
import { chatApi, deviceApi } from '$lib/api/chat';

interface UseChatOptions {
  conversationUuid: () => string | null;
  onNewMessage: () => void;
}

interface UseChatReturn {
  messages: Message[];
  isLoading: boolean;
  isOnline: boolean;
  currentDevice: Device | null;
  localUuid: string | null;
  loadMessages: () => Promise<void>;
  loadDeviceInfo: () => Promise<void>;
  handleSendText: (content: string) => Promise<void>;
  handleSendFile: (
    fileId: string,
    fileSize: number,
    messageType: MessageType
  ) => Promise<void>;
  isLocalMessage: (message: Message) => boolean;
  scrollToBottom: (container: HTMLDivElement) => void;
  init: () => Promise<void>;
}

export function useChat(options: UseChatOptions): UseChatReturn {
  const { conversationUuid, onNewMessage } = options;

  let messages: Message[] = $state([]);
  let isLoading = $state(true);
  let isOnline = $state(false);
  let currentDevice: Device | null = $state(null);
  let localUuid: string | null = $state(null);

  async function loadMessages() {
    const uuid = conversationUuid();
    if (!uuid) {
      return;
    }

    isLoading = true;
    try {
      messages = await chatApi.getMessages(uuid);
      await chatApi.markMessagesRead(uuid);
      onNewMessage();
    } catch (error) {
      console.error('加载消息失败:', error);
      messages = [];
    } finally {
      isLoading = false;
    }
  }

  async function loadDeviceInfo() {
    const uuid = conversationUuid();
    if (!uuid) {
      return;
    }

    try {
      const devices = await deviceApi.getDevices();
      currentDevice = devices.find((d) => d.uuid === uuid) || null;
      isOnline = currentDevice?.is_online || false;
    } catch (error) {
      console.error('加载设备信息失败:', error);
    }
  }

  async function handleSendText(content: string) {
    const uuid = conversationUuid();
    if (!uuid) {
      return;
    }

    try {
      const message = await chatApi.sendTextMessage(uuid, content);
      messages = [...messages, message];
      await tick();
      onNewMessage();
    } catch (error) {
      console.error('发送消息失败:', error);
    }
  }

  async function handleSendFile(
    fileId: string,
    fileSize: number,
    messageType: MessageType
  ) {
    const uuid = conversationUuid();
    if (!uuid) {
      return;
    }

    try {
      const message = await chatApi.sendFileMessage(
        uuid,
        fileId,
        fileSize,
        messageType as 'image' | 'video'
      );
      messages = [...messages, message];
      await tick();
      onNewMessage();
    } catch (error) {
      console.error('发送文件失败:', error);
    }
  }

  function isLocalMessage(message: Message): boolean {
    return message.from_uuid === localUuid;
  }

  function scrollToBottom(container: HTMLDivElement) {
    container.scrollTop = container.scrollHeight;
  }

  async function init() {
    try {
      localUuid = await chatApi.getLocalUuid();
    } catch (error) {
      console.error('获取本地 UUID 失败:', error);
    }
  }

  return {
    messages,
    isLoading,
    isOnline,
    currentDevice,
    localUuid,
    loadMessages,
    loadDeviceInfo,
    handleSendText,
    handleSendFile,
    isLocalMessage,
    scrollToBottom,
    init,
  };
}
