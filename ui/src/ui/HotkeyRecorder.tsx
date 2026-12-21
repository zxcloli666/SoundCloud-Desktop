import { memo, useEffect, useRef, useState } from 'react';
import { rpc } from '../core';
import type { ChordProblem, HotkeyAction } from '../core/gen/rpc';
import { HotkeyCaps } from './HotkeyCaps';
import './HotkeyRecorder.css';

export { acceleratorToLabels, HotkeyCaps, superKeyName } from './HotkeyCaps';

const MODIFIER_CODES = new Set([
  'ControlLeft',
  'ControlRight',
  'AltLeft',
  'AltRight',
  'ShiftLeft',
  'ShiftRight',
  'MetaLeft',
  'MetaRight',
  'OSLeft',
  'OSRight',
]);

type HeldMods = {
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  meta: boolean;
};

const EMPTY_HELD: HeldMods = {
  ctrl: false,
  alt: false,
  shift: false,
  meta: false,
};

function sameHeld(a: HeldMods, b: HeldMods): boolean {
  return a.ctrl === b.ctrl && a.alt === b.alt && a.shift === b.shift && a.meta === b.meta;
}

export type HotkeyChordInput = {
  code: string;
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  meta: boolean;
};

function heldToAccelerator(held: HeldMods): string {
  const parts: string[] = [];
  if (held.ctrl) parts.push('Control');
  if (held.alt) parts.push('Alt');
  if (held.shift) parts.push('Shift');
  if (held.meta) parts.push('Super');
  return parts.join('+');
}

export type HotkeyRecorderProps = {
  value: string;
  disabled?: boolean;
  ariaLabel?: string;
  excludeAction?: HotkeyAction;
  placeholder: string;
  recordingLabel: string;
  onChange: (accelerator: string) => void;
  onChord?: (chord: HotkeyChordInput) => Promise<boolean>;
  onStart?: () => void;
  onCancel?: () => void;
  onProblem?: (problem: ChordProblem | null, duplicateAction?: HotkeyAction | null) => void;
};

export const HotkeyRecorder = memo(function HotkeyRecorder({
  value,
  disabled = false,
  ariaLabel,
  excludeAction,
  placeholder,
  recordingLabel,
  onChange,
  onChord,
  onStart,
  onCancel,
  onProblem,
}: HotkeyRecorderProps) {
  const [recording, setRecording] = useState(false);
  const [held, setHeld] = useState<HeldMods>(EMPTY_HELD);
  const pendingRef = useRef(0);
  const onChangeRef = useRef(onChange);
  onChangeRef.current = onChange;
  const onChordRef = useRef(onChord);
  onChordRef.current = onChord;
  const onCancelRef = useRef(onCancel);
  onCancelRef.current = onCancel;
  const onProblemRef = useRef(onProblem);
  onProblemRef.current = onProblem;

  useEffect(() => {
    if (!recording) return;
    void rpc('hotkeys.set_suspended', { suspended: true }).catch(() => {});

    const clearHeld = () => setHeld((prev) => (sameHeld(prev, EMPTY_HELD) ? prev : EMPTY_HELD));
    const updateHeld = (next: HeldMods) => setHeld((prev) => (sameHeld(prev, next) ? prev : next));

    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.repeat) return;

      const mods: HeldMods = {
        ctrl: e.ctrlKey,
        alt: e.altKey,
        shift: e.shiftKey,
        meta: e.metaKey,
      };
      const noMods = !mods.ctrl && !mods.alt && !mods.shift && !mods.meta;

      if (e.code === 'Escape' && noMods) {
        onCancelRef.current?.();
        onProblemRef.current?.(null, null);
        clearHeld();
        setRecording(false);
        return;
      }

      if ((e.code === 'Backspace' || e.code === 'Delete') && noMods) {
        onProblemRef.current?.(null, null);
        clearHeld();
        onChangeRef.current('');
        setRecording(false);
        return;
      }

      if (MODIFIER_CODES.has(e.code)) {
        updateHeld(mods);
        return;
      }

      const seq = ++pendingRef.current;
      const chord: HotkeyChordInput = {
        code: e.code,
        ctrl: mods.ctrl,
        alt: mods.alt,
        shift: mods.shift,
        meta: mods.meta,
      };
      if (onChordRef.current) {
        void onChordRef
          .current(chord)
          .then((accepted) => {
            if (pendingRef.current !== seq) return;
            clearHeld();
            if (accepted) setRecording(false);
          })
          .catch(() => {
            if (pendingRef.current !== seq) return;
            clearHeld();
          });
        return;
      }

      void rpc('hotkeys.validate', {
        ...chord,
        exclude_action: excludeAction ?? undefined,
      })
        .then((res) => {
          if (pendingRef.current !== seq) return;
          if (res.valid && res.accelerator !== null) {
            onProblemRef.current?.(null, null);
            clearHeld();
            onChangeRef.current(res.accelerator);
            setRecording(false);
          } else {
            onProblemRef.current?.(res.problem ?? 'invalid', res.duplicate_action ?? null);
            clearHeld();
          }
        })
        .catch(() => {
          if (pendingRef.current !== seq) return;
          onProblemRef.current?.('invalid', null);
          clearHeld();
        });
    };

    const onKeyUp = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      updateHeld({
        ctrl: e.ctrlKey,
        alt: e.altKey,
        shift: e.shiftKey,
        meta: e.metaKey,
      });
    };

    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('keyup', onKeyUp, true);
    return () => {
      pendingRef.current += 1;
      window.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('keyup', onKeyUp, true);
      void rpc('hotkeys.set_suspended', { suspended: false }).catch(() => {});
    };
  }, [recording, excludeAction]);

  const heldPreview = recording ? heldToAccelerator(held) : '';

  return (
    <button
      type="button"
      className="hk-rec"
      data-recording={recording ? 'true' : 'false'}
      disabled={disabled}
      aria-label={ariaLabel}
      onClick={() => {
        if (recording) {
          onCancel?.();
          setRecording(false);
          return;
        }
        onStart?.();
        onProblem?.(null, null);
        setRecording(true);
      }}
      onBlur={() => {
        if (recording) {
          setHeld((prev) => (sameHeld(prev, EMPTY_HELD) ? prev : EMPTY_HELD));
          setRecording(false);
        }
      }}
      onKeyDown={(e) => {
        if (!recording && (e.code === 'Space' || e.code === 'Enter')) {
          e.stopPropagation();
        }
      }}
    >
      {recording ? (
        <>
          <span className="hk-rec__dot" aria-hidden="true" />
          {heldPreview ? <HotkeyCaps value={heldPreview} /> : <span>{recordingLabel}</span>}
        </>
      ) : value ? (
        <HotkeyCaps value={value} />
      ) : (
        <span className="hk-rec__placeholder">{placeholder}</span>
      )}
    </button>
  );
});
