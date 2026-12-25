import { useSyncExternalStore } from 'react';
import { useSlice } from '../core';
import {
  DEFAULT_RECOGNIZE_HISTORY,
  DEFAULT_RECOGNIZE_STATE,
  type RecognizeHistory,
  type RecognizeState,
} from './types';

let modalOpen = false;
const openListeners = new Set<() => void>();

function notifyOpen() {
  for (const listener of openListeners) listener();
}

export function openRecognizeModal() {
  if (modalOpen) return;
  modalOpen = true;
  notifyOpen();
}

export function closeRecognizeModal() {
  if (!modalOpen) return;
  modalOpen = false;
  notifyOpen();
}

function subscribeOpen(listener: () => void): () => void {
  openListeners.add(listener);
  return () => {
    openListeners.delete(listener);
  };
}

function getOpen(): boolean {
  return modalOpen;
}

export function useRecognizeOpen(): boolean {
  return useSyncExternalStore(subscribeOpen, getOpen, getOpen);
}

export function useRecognizeState<S>(
  select: (state: RecognizeState) => S,
  isEqual?: (a: S, b: S) => boolean,
): S {
  return useSlice('recognize.state', (s) => select(s ?? DEFAULT_RECOGNIZE_STATE), isEqual);
}

export function useRecognizeHistory<S>(
  select: (history: RecognizeHistory) => S,
  isEqual?: (a: S, b: S) => boolean,
): S {
  return useSlice('recognize.history', (h) => select(h ?? DEFAULT_RECOGNIZE_HISTORY), isEqual);
}
