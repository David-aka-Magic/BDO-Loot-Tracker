import { writable } from 'svelte/store';

export type ThemeName = 'dark-gaming' | 'clean-minimal' | 'bdo-fantasy';

export const themes: { id: ThemeName; label: string }[] = [
  { id: 'dark-gaming', label: 'Dark Gaming' },
  { id: 'clean-minimal', label: 'Clean Minimal' },
  { id: 'bdo-fantasy', label: 'BDO Fantasy' },
];

const stored =
  typeof localStorage !== 'undefined'
    ? ((localStorage.getItem('bdo-tracker-theme') as ThemeName) ?? 'dark-gaming')
    : 'dark-gaming';

export const currentTheme = writable<ThemeName>(stored);

currentTheme.subscribe((value) => {
  if (typeof document !== 'undefined') {
    document.documentElement.setAttribute('data-theme', value);
  }
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('bdo-tracker-theme', value);
  }
});