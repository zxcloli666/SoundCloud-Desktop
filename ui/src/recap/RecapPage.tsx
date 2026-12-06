import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, usePageVisible, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { navigate } from '../router';
import { Empty, Skeleton, WaveIcon } from '../ui';
import { RecapSlide } from './RecapSlides';
import './Recap.css';

const HOLD_MS = 250;

export const RecapPage = memo(function RecapPage() {
  const t = useT();
  const visible = usePageVisible();
  const data = useSlice('ui.recap', (v) => v);
  const pressedAt = useRef(0);

  useEffect(() => {
    void rpc('ui.recap_mount', { mounted: true }).catch(() => {});
    return () => {
      void rpc('ui.recap_mount', { mounted: false }).catch(() => {});
    };
  }, []);

  const step = useCallback((delta: number) => {
    void rpc('ui.recap_step', { delta }).catch(() => {});
  }, []);

  const goto = useCallback((index: number) => {
    void rpc('ui.recap_goto', { index }).catch(() => {});
  }, []);

  const restart = useCallback(() => {
    void rpc('ui.recap_restart').catch(() => {});
  }, []);

  const setHeld = useCallback((held: boolean) => {
    void rpc('ui.recap_set_held', { held }).catch(() => {});
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
      if (e.key === 'ArrowRight') step(1);
      else if (e.key === 'ArrowLeft') step(-1);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [step]);

  const slides = data?.slides ?? [];
  const index = data?.index ?? 0;
  const last = slides.length > 0 && index === slides.length - 1;
  const activeKind = slides[index];

  const tap = (delta: number) => () => {
    if (Date.now() - pressedAt.current < HOLD_MS) step(delta);
  };

  return (
    <ProfileScope id="recap-page">
      <div data-ui="page" data-page="recap" className="rc-page">
        <div className="rc-inner">
          {!data || data.loading ? (
            <div className="rc-center">
              <Skeleton width={220} height={84} radius={20} />
              <Skeleton width={180} height={18} radius={8} />
            </div>
          ) : data.error ? (
            <div className="rc-center">
              <Empty
                icon={<WaveIcon size={24} />}
                title={t('recapError')}
                actionLabel={t('recapRetry')}
                onAction={() => void rpc('ui.recap_retry').catch(() => {})}
              />
            </div>
          ) : !data.ready || !data.summary || !activeKind ? (
            <div className="rc-center">
              <Empty
                icon={<WaveIcon size={24} />}
                title={t('recapEmpty')}
                actionLabel={t('recapEmptyHint')}
                onAction={() => navigate('/home')}
              />
            </div>
          ) : (
            <div className="rc-story">
              <div className="rc-bars">
                {slides.map((kind, i) => (
                  <button
                    key={kind}
                    type="button"
                    aria-label={kind}
                    className="rc-bar"
                    onClick={() => goto(i)}
                  >
                    <span
                      key={i === index ? `run-${index}` : kind}
                      className={
                        i < index || (i === index && last)
                          ? 'rc-bar__fill is-done'
                          : i === index
                            ? data.held || !visible
                              ? 'rc-bar__fill is-running is-paused'
                              : 'rc-bar__fill is-running'
                            : 'rc-bar__fill'
                      }
                      onAnimationEnd={i === index && !last && visible ? () => step(1) : undefined}
                    />
                  </button>
                ))}
              </div>

              <div
                className="rc-stage"
                onPointerDown={() => {
                  pressedAt.current = Date.now();
                  setHeld(true);
                }}
                onPointerUp={() => setHeld(false)}
                onPointerLeave={() => setHeld(false)}
              >
                <button
                  type="button"
                  aria-label={t('back')}
                  className="rc-tap rc-tap--prev"
                  onClick={tap(-1)}
                />
                {!last && (
                  <button
                    type="button"
                    aria-label={t('recapNext')}
                    className="rc-tap rc-tap--next"
                    onClick={tap(1)}
                  />
                )}
                <div key={activeKind} className="rc-slide-wrap">
                  <RecapSlide
                    kind={activeKind}
                    summary={data.summary}
                    shareText={data.shareText}
                    shareCopied={data.shareCopied}
                    onRestart={restart}
                  />
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
