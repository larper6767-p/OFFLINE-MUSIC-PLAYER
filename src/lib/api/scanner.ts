import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export interface ScanProgress {
  scanned: number;
  total: number;
  currentFile: string;
}

export interface ScanSummary {
  added: number;
  updated: number;
  removed: number;
  skipped: number;
  errors: number;
  cancelled: boolean;
  error: string | null;
}

export function startScan(): Promise<void> {
  return invoke('start_scan');
}

export function cancelScan(): Promise<boolean> {
  return invoke<boolean>('cancel_scan');
}

export function onScanProgress(handler: (progress: ScanProgress) => void): Promise<UnlistenFn> {
  return listen<ScanProgress>('scan-progress', (event) => handler(event.payload));
}

export function onScanFinished(handler: (summary: ScanSummary) => void): Promise<UnlistenFn> {
  return listen<ScanSummary>('scan-finished', (event) => handler(event.payload));
}
