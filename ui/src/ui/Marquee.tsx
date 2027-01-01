import { memo, type ReactNode, useEffect, useRef } from 'react';
import './Marquee.css';

export type MarqueeProps = {
  label: string;
  children: ReactNode;
  durationSec?: number;
  className?: string;
};

export const Marquee = memo(function Marquee({
  label,
  children,
  durationSec = 10,
  className,
}: MarqueeProps) {
  const wrapRef = useRef<HTMLSpanElement | null>(null);
  const trackRef = useRef<HTMLSpanElement | null>(null);

  useEffect(() => {
    void label;
    const wrap = wrapRef.current;
    const track = trackRef.current;
    if (!wrap || !track) return;

    const measure = () => {
      const overflow = track.scrollWidth - wrap.clientWidth;
      if (overflow > 4) {
        wrap.dataset.moving = 'true';
        track.style.setProperty('--marquee-shift', `-${overflow}px`);
        track.style.setProperty('--marquee-dur', `${durationSec}s`);
      } else {
        delete wrap.dataset.moving;
        track.style.removeProperty('--marquee-shift');
      }
    };

    if (typeof ResizeObserver === 'undefined') {
      measure();
      return;
    }
    // ResizeObserver callbacks run after layout, so reading scrollWidth here
    // never forces a synchronous style/layout pass on open or track change.
    const ro = new ResizeObserver(measure);
    ro.observe(wrap);
    ro.observe(track);
    return () => ro.disconnect();
  }, [label, durationSec]);

  return (
    <span
      ref={wrapRef}
      className={['ui-marquee', className].filter(Boolean).join(' ')}
      data-ui="marquee"
    >
      <span ref={trackRef} className="ui-marquee__track">
        {children}
      </span>
    </span>
  );
});
