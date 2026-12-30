import { memo, type ReactNode, useId, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { InfoCircleIcon } from '../ui';

export const SettingsInfo = memo(function SettingsInfo({ text }: { text: ReactNode }) {
  const anchor = useRef<HTMLSpanElement>(null);
  const tip = useRef<HTMLSpanElement>(null);
  const id = useId();
  const [hover, setHover] = useState(false);
  const [focus, setFocus] = useState(false);
  const open = hover || focus;

  useLayoutEffect(() => {
    const button = anchor.current;
    const bubble = tip.current;
    if (!open || !button || !bubble) return;
    const place = () => {
      const rect = button.getBoundingClientRect();
      const top = rect.top - bubble.offsetHeight - 8;
      bubble.style.left = `${Math.max(8, Math.min(rect.left - 10, window.innerWidth - bubble.offsetWidth - 8))}px`;
      bubble.style.top = `${top >= 8 ? top : rect.bottom + 8}px`;
    };
    place();
    const observer = new ResizeObserver(place);
    observer.observe(bubble);
    window.addEventListener('resize', place);
    window.addEventListener('scroll', place, true);
    return () => {
      observer.disconnect();
      window.removeEventListener('resize', place);
      window.removeEventListener('scroll', place, true);
    };
  }, [open]);

  return (
    <span
      ref={anchor}
      data-ui="settings-info"
      tabIndex={0}
      className="set-info"
      aria-describedby={id}
      onMouseEnter={() => setHover(true)}
      onMouseLeave={() => setHover(false)}
      onFocus={(e) => setFocus(e.currentTarget.matches(':focus-visible'))}
      onPointerDown={() => setFocus(false)}
      onBlur={() => setFocus(false)}
      onKeyDown={(e) => {
        if (e.key === 'Escape') {
          setHover(false);
          setFocus(false);
        }
      }}
    >
      <InfoCircleIcon size={14} />
      {!open && (
        <span id={id} hidden>
          {text}
        </span>
      )}
      {open &&
        createPortal(
          <span ref={tip} id={id} role="tooltip" className="set-tip">
            {text}
          </span>,
          document.getElementById('portal-root') ?? document.body,
        )}
    </span>
  );
});
