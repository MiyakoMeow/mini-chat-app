import type { MessageType } from '$lib/models';

export type Message = {
  id?: number;
  conversation_uuid: string;
  from_uuid: string;
  to_uuid: string;
  message_type: MessageType;
  content?: string;
  file_path?: string;
  file_size?: number;
  encrypted_content: string;
  timestamp: Date;
  is_read: boolean;
};

export type Device = {
  uuid: string;
  nickname: string;
  ip_address: string;
  port: number;
  http_port: number;
  public_key: string;
  signing_public_key: string;
  last_seen: Date;
  is_online: boolean;
};

export type Conversation = {
  id: number;
  uuid: string;
  peer_uuid: string;
  peer_nickname: string;
  last_message?: string;
  last_message_time: Date;
  unread_count: number;
};

export type DiscoveryPacket = {
  type: 'discovery';
  uuid: string;
  nickname: string;
  ip: string;
  port: number;
  http_port: number;
  public_key: string;
  signing_public_key: string;
  timestamp: number;
};

export type WebSocketMessage = {
  type: 'message' | 'ack' | 'ping' | 'pong';
  from: string;
  to: string;
  message_type: 'text' | 'image' | 'video' | 'file';
  encrypted_data: string;
  timestamp: number;
  file_size?: number;
  sender_http_port?: number;
  sender_ip?: string;
  signature: string;
  ack_id?: string;
};

export type NewMessageEvent = {
  message: Message;
  conversation_uuid: string;
};

export type DeviceStatusEvent = {
  device: Device;
  is_online: boolean;
};

export type TauriError = {
  type: string;
  message: string;
  code?: string;
};
