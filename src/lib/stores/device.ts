import { writable } from 'svelte/store';
import type { Device } from '$lib/types';

export const onlineDevices = writable<Device[]>([]);

export const selectedDevice = writable<Device | null>(null);

export const discoveryStatus = writable<'idle' | 'scanning' | 'connected'>(
  'idle'
);

export function selectDevice(device: Device) {
  selectedDevice.set(device);
}
