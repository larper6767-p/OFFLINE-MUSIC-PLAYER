import { writable } from 'svelte/store';
import {
  applyTheme,
  getTheme,
  readCachedThemeId,
  writeCachedThemeId,
  type Theme,
  type ThemeId,
} from '../themes/loader';

export const activeTheme = writable<Theme>(getTheme(readCachedThemeId()));
export const themeNotice = writable<string | null>(null);

export function applyThemeId(id: ThemeId): Theme {
  const theme = getTheme(id);
  applyTheme(theme);
  activeTheme.set(theme);
  writeCachedThemeId(id);
  return theme;
}

export function selectTheme(id: ThemeId): void {
  applyThemeId(id);
  themeNotice.set(null);
}
