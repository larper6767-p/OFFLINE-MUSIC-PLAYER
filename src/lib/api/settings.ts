import { invoke } from '@tauri-apps/api/core';

export type SettingKey = 'theme' | 'music_folder';

export function getSetting(key: SettingKey): Promise<string | null> {
  return invoke<string | null>('get_setting', { key });
}

export function setSetting(key: SettingKey, value: string): Promise<void> {
  return invoke('set_setting', { key, value });
}
