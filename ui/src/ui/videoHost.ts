import { useSyncExternalStore } from 'react';
import { isPageVisible, rpc, startVisibleInterval, subscribeVisibility, watchSlice } from '../core';
import type { VideoHost, VideoNow, VideoSync } from '../core/gen/rpc';

const H264 = 'video/mp4; codecs="avc1.640028"';
const REPORT_INTERVAL_MS = 1000;

type SlotEntry = { host: VideoHost; el: HTMLDivElement };

let videoEl: HTMLVideoElement | null = null;
let started = false;
let currentNow: VideoNow | undefined;
let currentSync: VideoSync | undefined;
let currentSrc: string | null = null;
let appliedEpoch = -1;
let mountedSlot: HTMLDivElement | null = null;
let stopReport: (() => void) | null = null;
let opaqueHost: VideoHost | null = null;
let cachedH264: boolean | null = null;

const slots = new Map<string, SlotEntry>();
const opaqueListeners = new Set<() => void>();

export function canPlayH264(): boolean {
  if (cachedH264 !== null) return cachedH264;
  if (typeof document === 'undefined') return false;
  cachedH264 = document.createElement('video').canPlayType(H264) !== '';
  return cachedH264;
}

export function videoOpaqueIn(): VideoHost | null {
  return opaqueHost;
}

export function subscribeVideoOpaque(listener: () => void): () => void {
  opaqueListeners.add(listener);
  return () => {
    opaqueListeners.delete(listener);
  };
}

export function useVideoOpaque(): VideoHost | null {
  return useSyncExternalStore(subscribeVideoOpaque, videoOpaqueIn, () => null);
}

function ensureVideo(): HTMLVideoElement {
  if (videoEl) return videoEl;
  const v = document.createElement('video');
  v.muted = true;
  v.playsInline = true;
  v.disablePictureInPicture = true;
  v.disableRemotePlayback = true;
  v.preload = 'auto';
  v.className = 'ui-vslot__el';
  bindVideoEvents(v);
  videoEl = v;
  return v;
}

function sendEnv(v: HTMLVideoElement) {
  const h264 = v.canPlayType(H264) !== '';
  cachedH264 = h264;
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  void rpc('video.set_env', { h264, reduced_motion: reducedMotion }).catch(() => {});
}

function ensureStarted() {
  if (started) return;
  started = true;
  const v = ensureVideo();
  sendEnv(v);
  const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
  mq.addEventListener('change', () => sendEnv(v));
  watchSlice('video.now', (next) => {
    currentNow = next;
    applyNow();
  });
  watchSlice('video.sync', (next) => {
    currentSync = next;
    applySync();
  });
  subscribeVisibility((visible) => {
    if (!visible) {
      stopReportTimer();
      if (videoEl && !videoEl.paused) videoEl.pause();
      return;
    }
    appliedEpoch = -1;
    applySync();
  });
}

function extrapolateTarget(sync: VideoSync, looped: boolean, duration: number): number {
  const elapsed = sync.playing ? Math.max(0, Date.now() - sync.at_ms) / 1000 : 0;
  let pos = sync.position_s + elapsed * sync.rate;
  if (looped && Number.isFinite(duration) && duration > 0) {
    pos = ((pos % duration) + duration) % duration;
  }
  return Math.max(0, pos);
}

function stopReportTimer() {
  if (stopReport) {
    stopReport();
    stopReport = null;
  }
}

function setOpaqueState(nextHost: VideoHost | null, coverOpacity: number) {
  const root = document.documentElement;
  if (nextHost) {
    root.dataset.videoOpaque = nextHost;
  } else {
    delete root.dataset.videoOpaque;
  }
  root.style.setProperty('--video-cover-opacity', String(coverOpacity));
  if (opaqueHost !== nextHost) {
    opaqueHost = nextHost;
    for (const listener of opaqueListeners) listener();
  }
}

function detachVideo(v: HTMLVideoElement) {
  stopReportTimer();
  v.pause();
  if (currentSrc !== null) {
    currentSrc = null;
    v.removeAttribute('src');
    v.load();
  }
  if (v.parentElement) v.remove();
  if (mountedSlot) {
    mountedSlot.style.transition = 'none';
    mountedSlot.style.opacity = '0';
    mountedSlot = null;
  }
  appliedEpoch = -1;
}

function applyOpaque(now: VideoNow | undefined) {
  if (now?.curtain.opaque && now.owner && slots.has(now.owner)) {
    const coverOpacity = Number.isFinite(now.curtain.cover_opacity)
      ? Math.max(0, Math.min(1, now.curtain.cover_opacity))
      : 1;
    setOpaqueState(now.host, coverOpacity);
  } else {
    setOpaqueState(null, 1);
  }
}

function applyNow() {
  const v = ensureVideo();
  const now = currentNow;
  applyOpaque(now);

  const entry = now?.owner ? slots.get(now.owner) : undefined;
  if (!now || !entry || !now.src) {
    detachVideo(v);
    return;
  }

  if (mountedSlot && mountedSlot !== entry.el) {
    mountedSlot.style.transition = 'none';
    mountedSlot.style.opacity = '0';
  }
  mountedSlot = entry.el;

  v.style.objectFit = now.fit === 'contain' ? 'contain' : 'cover';
  v.loop = now.loop;
  if (v.parentElement !== entry.el) {
    entry.el.appendChild(v);
  }

  const fade = now.curtain.fade_ms;
  entry.el.style.transition = fade > 0 ? `opacity ${fade}ms ease` : 'none';
  entry.el.style.opacity = now.curtain.shown ? '1' : '0';

  if (currentSrc !== now.src) {
    currentSrc = now.src;
    appliedEpoch = -1;
    v.src = now.src;
    v.load();
  }

  applySync();
}

function applySync() {
  const v = videoEl;
  const now = currentNow;
  const sync = currentSync;
  if (!v || !now || !sync || !mountedSlot || !now.src) return;
  if (!now.track || sync.track !== now.track) return;

  if (!isPageVisible() || sync.phase === 'idle' || sync.phase === 'waiting') {
    stopReportTimer();
    if (!v.paused) v.pause();
    return;
  }

  if (v.readyState >= 1) {
    if (sync.seek_epoch !== appliedEpoch) {
      const dur = v.duration;
      let target = extrapolateTarget(sync, now.loop, dur);
      if (Number.isFinite(dur) && dur > 0) {
        target = Math.min(target, Math.max(0, dur - 0.05));
      }
      if (Math.abs(v.currentTime - target) > 0.015) {
        v.currentTime = target;
      }
      appliedEpoch = sync.seek_epoch;
    }
    const rate = Number.isFinite(sync.rate) && sync.rate > 0 ? sync.rate : 1;
    if (Math.abs(v.playbackRate - rate) > 0.005) {
      v.playbackRate = rate;
    }
  }

  if (sync.playing && sync.phase === 'active') {
    if (v.paused) void v.play().catch(() => {});
    if (!stopReport) {
      stopReport = startVisibleInterval(() => sendReport(v, false), REPORT_INTERVAL_MS);
    }
  } else {
    stopReportTimer();
    if (!v.paused) v.pause();
  }
}

function sendReport(v: HTMLVideoElement, buffering: boolean) {
  if (!isPageVisible()) return;
  const track = currentNow?.track;
  if (!track || !mountedSlot || !currentSrc) return;
  const durationS = Number.isFinite(v.duration) && v.duration > 0 ? v.duration : null;
  const ready = !buffering && v.readyState >= 2;
  void rpc('video.report', {
    track,
    position_s: Number.isFinite(v.currentTime) ? v.currentTime : 0,
    duration_s: durationS,
    ready,
    buffering,
  }).catch(() => {});
}

function bindVideoEvents(v: HTMLVideoElement) {
  const onReady = () => {
    applySync();
    sendReport(v, false);
  };
  const onWait = () => sendReport(v, true);
  v.addEventListener('loadedmetadata', onReady);
  v.addEventListener('loadeddata', onReady);
  v.addEventListener('canplay', onReady);
  v.addEventListener('canplaythrough', onReady);
  v.addEventListener('playing', onReady);
  v.addEventListener('seeked', () => sendReport(v, false));
  v.addEventListener('waiting', onWait);
  v.addEventListener('stalled', onWait);
  v.addEventListener('error', () => {
    const track = currentNow?.track;
    if (!track || !currentSrc) return;
    void rpc('video.media_error', {
      track,
      reason: `media error ${v.error?.code ?? '?'}`,
    }).catch(() => {});
  });
}

export function registerVideoSlot(id: string, host: VideoHost, el: HTMLDivElement): () => void {
  ensureStarted();
  slots.set(id, { host, el });
  void rpc('video.claim', { id, host }).catch(() => {});
  applyNow();
  return () => {
    slots.delete(id);
    if (mountedSlot === el && videoEl) {
      detachVideo(videoEl);
    }
    void rpc('video.release', { id }).catch(() => {});
    applyNow();
  };
}
