import amoledJson from './amoled.json';
import darkJson from './dark.json';
import lightJson from './light.json';

export const THEME_IDS = ['dark', 'light', 'amoled'] as const;
export type ThemeId = (typeof THEME_IDS)[number];

export const REQUIRED_TOKENS = [
  '--bg',
  '--surface',
  '--surface-2',
  '--surface-hover',
  '--border',
  '--text',
  '--text-muted',
  '--accent',
  '--accent-hover',
  '--accent-text',
  '--danger',
  '--success',
  '--font-ui',
  '--font-mono',
  '--radius-sm',
  '--radius',
  '--radius-lg',
  '--shadow',
  '--space-1',
  '--space-2',
  '--space-3',
  '--space-4',
  '--space-5',
  '--space-6',
] as const;

export type ThemeToken = (typeof REQUIRED_TOKENS)[number];
export type ThemeTokens = Record<ThemeToken, string> & Record<string, string>;

export interface Theme {
  id: string;
  name: string;
  colorScheme: 'dark' | 'light';
  tokens: ThemeTokens;
}

export interface ThemeTarget {
  style: {
    setProperty(property: string, value: string): void;
    removeProperty(property: string): void;
    colorScheme: string;
  };
}

export interface ThemeOption {
  id: ThemeId;
  theme: Theme;
}

const TOKEN_NAME_PATTERN = /^--[a-z][a-z0-9-]*$/;
const STORAGE_KEY = 'offline-music-player.theme';

export class ThemeValidationError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ThemeValidationError';
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function readString(source: Record<string, unknown>, key: string): string {
  const value = source[key];
  if (typeof value !== 'string' || value.trim().length === 0) {
    throw new ThemeValidationError(`Theme field "${key}" must be a non-empty string.`);
  }
  return value;
}

export function parseTheme(input: unknown): Theme {
  if (!isRecord(input)) {
    throw new ThemeValidationError('Theme must be a JSON object.');
  }

  const id = readString(input, 'id');
  const name = readString(input, 'name');
  const colorScheme = readString(input, 'colorScheme');
  if (colorScheme !== 'dark' && colorScheme !== 'light') {
    throw new ThemeValidationError('Theme "colorScheme" must be "dark" or "light".');
  }

  if (!isRecord(input.tokens)) {
    throw new ThemeValidationError('Theme "tokens" must be an object.');
  }

  const tokens: Record<string, string> = {};
  for (const [token, value] of Object.entries(input.tokens)) {
    if (!TOKEN_NAME_PATTERN.test(token)) {
      throw new ThemeValidationError(
        `Token "${token}" must be a CSS custom property name such as "--bg".`,
      );
    }
    if (typeof value !== 'string' || value.trim().length === 0) {
      throw new ThemeValidationError(`Token "${token}" must be a non-empty string.`);
    }
    tokens[token] = value;
  }

  const missing = REQUIRED_TOKENS.filter((token) => !(token in tokens));
  if (missing.length > 0) {
    throw new ThemeValidationError(`Theme is missing required tokens: ${missing.join(', ')}.`);
  }

  return { id, name, colorScheme, tokens: tokens as ThemeTokens };
}

const darkTheme = parseTheme(darkJson);

function parseBuiltIn(input: unknown): Theme {
  try {
    return parseTheme(input);
  } catch (error) {
    // Built-in themes are bundled, so this only fires after a bad edit. Keep the app usable.
    console.warn('Invalid built-in theme; falling back to Dark.', error);
    return darkTheme;
  }
}

export const BUILT_IN_THEMES: Record<ThemeId, Theme> = {
  dark: darkTheme,
  light: parseBuiltIn(lightJson),
  amoled: parseBuiltIn(amoledJson),
};

export const THEME_OPTIONS: readonly ThemeOption[] = THEME_IDS.map((id) => ({
  id,
  theme: BUILT_IN_THEMES[id],
}));

export function isThemeId(value: unknown): value is ThemeId {
  return typeof value === 'string' && (THEME_IDS as readonly string[]).includes(value);
}

export function getTheme(id: string): Theme {
  return isThemeId(id) ? BUILT_IN_THEMES[id] : darkTheme;
}

let appliedTokens: string[] = [];

export function applyTheme(theme: Theme, target: ThemeTarget = document.documentElement): void {
  for (const token of appliedTokens) {
    target.style.removeProperty(token);
  }

  appliedTokens = Object.keys(theme.tokens);
  for (const [token, value] of Object.entries(theme.tokens)) {
    target.style.setProperty(token, value);
  }
  target.style.colorScheme = theme.colorScheme;
}

function getStorage(): Storage | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

export function readCachedThemeId(): ThemeId {
  const stored = getStorage()?.getItem(STORAGE_KEY) ?? null;
  return isThemeId(stored) ? stored : 'dark';
}

export function writeCachedThemeId(id: ThemeId): void {
  try {
    getStorage()?.setItem(STORAGE_KEY, id);
  } catch {
    // The cache is best-effort. SQLite remains the source of truth.
  }
}

export function applyCachedTheme(): void {
  applyTheme(getTheme(readCachedThemeId()));
}
