import { invoke } from '@tauri-apps/api/core';

export interface Track {
  id: number;
  relativePath: string;
  title: string;
  artist: string;
  album: string;
  genre: string | null;
  year: number | null;
  durationMs: number;
  trackNo: number | null;
  discNo: number | null;
}

export const TRACK_SORT_FIELDS = ['title', 'artist', 'album', 'genre', 'year', 'duration'] as const;

export type TrackSortField = (typeof TRACK_SORT_FIELDS)[number];
export type TrackSort = `${TrackSortField}_asc` | `${TrackSortField}_desc`;

export interface GetTracksOptions {
  query: string;
  sort: TrackSort;
  offset: number;
  limit: number;
}

export function getTracks({ query, sort, offset, limit }: GetTracksOptions): Promise<Track[]> {
  return invoke<Track[]>('get_tracks', { query, sort, offset, limit });
}

export function getTrackCount(query: string): Promise<number> {
  return invoke<number>('get_track_count', { query });
}
