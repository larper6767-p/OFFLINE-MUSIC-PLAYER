import { writable } from 'svelte/store';
import { errorMessage } from '../api/errors';
import { getSetting, setSetting } from '../api/settings';
import {
  applyTheme,
  getTheme,
  isThemeId,
  readCachedThemeId,
  writeCachedThemeId,
  type Theme,
  type ThemeId,
} from '../themes/loader';

export const activeTheme = writable<Theme>(getTheme(readCachedThemeId()));
export const themeNotice = writable<string | null>(null);

let themeChangedByUser = false;

export function applyThemeId(id: ThemeId): Theme {
  const theme = getTheme(id);
  applyTheme(theme);
  activeTheme.set(theme);
  writeCachedThemeId(id);
  return theme;
}

export async function initializeTheme(): Promise<void> {
  let stored: string | null;
  try {
    stored = await getSetting('theme');
  } catch (error) {
    if (!themeChangedByUser) {
      themeNotice.set(`Could not load the saved theme. ${errorMessage(error)}`);
    }
    return;
  }

  if (themeChangedByUser) {
    return;
  }

  if (isThemeId(stored)) {
    applyThemeId(stored);
    return;
  }

  const fallback = readCachedThemeId();
  applyThemeId(fallback);
  if (stored !== null) {
    themeNotice.set('The saved theme was invalid, so the cached theme was used.');
  }

  try {
    await setSetting('theme', fallback);
  } catch (error) {
    if (!themeChangedByUser) {
      themeNotice.set(`Theme applied, but it could not be saved. ${errorMessage(error)}`);
    }
  }
}

export async function selectTheme(id: ThemeId): Promise<void> {
  themeChangedByUser = true;
  applyThemeId(id);
  themeNotice.set(null);

  try {
    await setSetting('theme', id);
  } catch (error) {
    themeNotice.set(`Theme applied, but it could not be saved. ${errorMessage(error)}`);
  }
}
