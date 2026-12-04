import { open } from '@tauri-apps/plugin-dialog';

const MUSIC_FOLDER_TITLE = 'Choose your music folder';

export async function pickMusicFolder(): Promise<string | null> {
  const selection = await open({
    directory: true,
    multiple: false,
    title: MUSIC_FOLDER_TITLE,
  });

  return typeof selection === 'string' ? selection : null;
}
