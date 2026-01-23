import { invoke } from '@tauri-apps/api/core';
import type { Device, Message, Conversation } from '$lib/types';

export const deviceApi = {
  async getDevices(): Promise<Device[]> {
    return invoke<Device[]>('get_online_devices');
  },

  async saveDevice(device: Device): Promise<void> {
    return invoke('save_device', { device });
  },
};

export const chatApi = {
  async sendTextMessage(toUuid: string, content: string): Promise<Message> {
    return invoke('send_text_message', { toUuid, content });
  },

  async sendFileMessage(
    toUuid: string,
    filePath: string,
    fileSize: number,
    messageType: 'image' | 'video' | 'file'
  ): Promise<Message> {
    return invoke('send_file_message', {
      toUuid,
      filePath,
      fileSize,
      messageType,
    });
  },

  async getConversations(): Promise<Conversation[]> {
    return invoke('get_conversations');
  },

  async getMessages(conversationUuid: string): Promise<Message[]> {
    return invoke('get_messages', { conversationUuid });
  },

  async markMessagesRead(conversationUuid: string): Promise<void> {
    return invoke('mark_messages_read', { conversationUuid });
  },

  async getLocalUuid(): Promise<string> {
    return invoke('get_local_uuid');
  },
};

export const fileApi = {
  async uploadFile(data: Uint8Array, extension: string): Promise<string> {
    return invoke('upload_file', { data: Array.from(data), extension });
  },

  async downloadFile(fileId: string): Promise<Uint8Array> {
    const data = await invoke<number[]>('get_file_data', { fileId });
    return new Uint8Array(data);
  },
};
