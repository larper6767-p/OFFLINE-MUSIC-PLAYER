import { get, writable } from 'svelte/store';
import { errorMessage } from '../api/errors';
import { pickMusicFolder } from '../api/folders';
import { getSetting, setSetting } from '../api/settings';

export const musicFolder = writable<string | null>(null);
export const folderNotice = writable<string | null>(null);
export const isPickingFolder = writable(false);

let folderChangedByUser = false;

export async function initializeSettings(): Promise<void> {
  try {
    const stored = await getSetting('music_folder');
    if (folderChangedByUser) {
      return;
    }
    musicFolder.set(stored === '' ? null : stored);
  } catch (error) {
    if (!folderChangedByUser) {
      folderNotice.set(`Could not load the music folder. ${errorMessage(error)}`);
    }
  }
}

export async function chooseMusicFolder(): Promise<void> {
  if (get(isPickingFolder)) {
    return;
  }

  folderChangedByUser = true;
  isPickingFolder.set(true);
  folderNotice.set(null);

  try {
    const selected = await pickMusicFolder();
    if (selected === null) {
      return;
    }

    await setSetting('music_folder', selected);
    musicFolder.set(selected);
  } catch (error) {
    folderNotice.set(`Could not choose the music folder. ${errorMessage(error)}`);
  } finally {
    isPickingFolder.set(false);
  }
}
