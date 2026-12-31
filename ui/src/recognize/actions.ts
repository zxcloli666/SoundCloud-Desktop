import { rpc } from '../core';
import { navigate } from '../router';
import type { CaptureSource } from './types';

export function startRecognize(source: CaptureSource): Promise<null> {
  return rpc('recognize.start', { source });
}

export function pickRecognizeFile(title?: string): Promise<boolean> {
  return rpc('ui.recognize_pick_file', title ? { title } : null);
}

export function stopRecognize(): Promise<null> {
  return rpc('recognize.stop');
}

export function clearRecognizeResult(): Promise<null> {
  return rpc('recognize.clear_result');
}

export function removeRecognizeHistory(id: string): Promise<null> {
  return rpc('recognize.history_remove', { id });
}

export function clearRecognizeHistory(): Promise<null> {
  return rpc('recognize.history_clear');
}

export function openRecognizeSettings(source: CaptureSource): Promise<null> {
  return rpc('recognize.open_settings', { source });
}

export function openShazamUrl(url: string): Promise<null> {
  return rpc('opener.open_url', { url });
}

export function playRecognizedTrack(urn: string): Promise<boolean> {
  return rpc('library.play', { key: { list: 'track', urn } });
}

export function queueRecognizedTrack(urn: string): Promise<boolean> {
  return rpc('library.queue', { key: { list: 'track', urn } });
}

export function toggleRecognizedLike(urn: string, on: boolean): Promise<boolean> {
  return rpc('ui.like_track', { urn, on });
}

export function openRecognizedTrack(urn: string) {
  navigate(`/track/${encodeURIComponent(urn)}`);
}

export function searchRecognizedOnSoundCloud(artist: string, title: string) {
  const query = [artist.trim(), title.trim()].filter(Boolean).join(' ');
  if (!query) return;
  void rpc('library.type', { box: 'search', text: query, now: true }).catch(() => {});
  navigate('/search');
}
