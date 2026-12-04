import { describe, expect, it, vi } from 'vitest';
import { open } from '@tauri-apps/plugin-dialog';
import { pickMusicFolder } from './folders';

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(),
}));

describe('pickMusicFolder', () => {
  it('returns the selected folder path', async () => {
    vi.mocked(open).mockResolvedValue('C:\\Music');

    await expect(pickMusicFolder()).resolves.toBe('C:\\Music');
    expect(open).toHaveBeenCalledWith({
      directory: true,
      multiple: false,
      title: 'Choose your music folder',
    });
  });

  it('returns null when the dialog is cancelled', async () => {
    vi.mocked(open).mockResolvedValue(null);

    await expect(pickMusicFolder()).resolves.toBeNull();
  });
});
