import { describe, expect, it } from 'vitest';
import {
  BUILT_IN_THEMES,
  REQUIRED_TOKENS,
  THEME_IDS,
  ThemeValidationError,
  applyTheme,
  getTheme,
  parseTheme,
  type Theme,
  type ThemeTarget,
} from './loader';

const completeTokens = Object.fromEntries(REQUIRED_TOKENS.map((token) => [token, 'value']));

function validTheme(overrides: Partial<Record<string, unknown>> = {}): Record<string, unknown> {
  return {
    id: 'test',
    name: 'Test',
    colorScheme: 'dark',
    tokens: { ...completeTokens },
    ...overrides,
  };
}

interface FakeTarget extends ThemeTarget {
  properties: Map<string, string>;
}

function fakeTarget(): FakeTarget {
  const properties = new Map<string, string>();
  return {
    properties,
    style: {
      colorScheme: '',
      setProperty(property, value) {
        properties.set(property, value);
      },
      removeProperty(property) {
        properties.delete(property);
      },
    },
  };
}

describe('parseTheme', () => {
  it('accepts a complete theme', () => {
    const theme = parseTheme(validTheme());
    expect(theme.id).toBe('test');
    expect(theme.name).toBe('Test');
    expect(theme.colorScheme).toBe('dark');
    expect(theme.tokens['--bg']).toBe('value');
  });

  it('rejects a theme with missing required tokens', () => {
    const tokens = { ...completeTokens };
    delete tokens['--accent'];
    expect(() => parseTheme(validTheme({ tokens }))).toThrow(ThemeValidationError);
  });

  it('rejects an unknown color scheme', () => {
    expect(() => parseTheme(validTheme({ colorScheme: 'sepia' }))).toThrow(ThemeValidationError);
  });

  it('rejects malformed token names', () => {
    const tokens = { ...completeTokens, bg: '#fff' };
    expect(() => parseTheme(validTheme({ tokens }))).toThrow(ThemeValidationError);
  });

  it('keeps extra custom tokens', () => {
    const tokens = { ...completeTokens, '--custom-token': '42px' };
    const theme = parseTheme(validTheme({ tokens }));
    expect(theme.tokens['--custom-token']).toBe('42px');
  });
});

describe('applyTheme', () => {
  it('applies tokens to the target and sets colorScheme', () => {
    const theme = parseTheme(validTheme());
    const target = fakeTarget();

    applyTheme(theme, target);

    expect(target.properties.get('--bg')).toBe('value');
    expect(target.properties.get('--space-6')).toBe('value');
    expect(target.style.colorScheme).toBe('dark');
  });

  it('removes tokens from the previously applied theme', () => {
    const target = fakeTarget();
    const first = parseTheme(validTheme({ tokens: { ...completeTokens, '--first-only': 'yes' } }));
    const second = parseTheme(
      validTheme({ tokens: { ...completeTokens, '--second-only': 'yes' } }),
    );

    applyTheme(first, target);
    expect(target.properties.has('--first-only')).toBe(true);

    applyTheme(second, target);
    expect(target.properties.has('--first-only')).toBe(false);
    expect(target.properties.has('--second-only')).toBe(true);
  });
});

describe('built-in themes', () => {
  it('defines every required token for every built-in theme', () => {
    for (const id of THEME_IDS) {
      const theme = BUILT_IN_THEMES[id];
      expect(theme.id).toBe(id);
      for (const token of REQUIRED_TOKENS) {
        expect(theme.tokens[token], `${id} is missing ${token}`).toBeTruthy();
      }
    }
  });

  it('falls back to dark for unknown theme ids', () => {
    const theme: Theme = getTheme('does-not-exist');
    expect(theme.id).toBe('dark');
  });
});
