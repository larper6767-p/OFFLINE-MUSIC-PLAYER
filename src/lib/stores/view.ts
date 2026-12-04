import { writable } from 'svelte/store';

export type ViewId = 'library' | 'settings';

export const activeView = writable<ViewId>('library');

export function showView(view: ViewId): void {
  activeView.set(view);
}
