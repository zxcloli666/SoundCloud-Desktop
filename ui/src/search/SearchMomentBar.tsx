import { memo, useEffect, useRef } from 'react';
import { driveMomentProgress } from '../moments/momentClock';
import { formatTime } from '../ui';

export const SearchMomentBar = memo(function SearchMomentBar({
  urn,
  startMs,
  endMs,
}: {
  urn: string;
  startMs: number;
  endMs: number;
}) {
  const fillRef = useRef<HTMLSpanElement>(null);
  const clockRef = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    const lengthMs = Math.max(0, endMs - startMs);
    let lastSec = -1;
    return driveMomentProgress(urn, startMs, lengthMs, (share) => {
      if (fillRef.current) {
        fillRef.current.style.transform = `scaleX(${share})`;
      }
      const sec = Math.floor((startMs + share * lengthMs) / 1000);
      if (sec !== lastSec) {
        lastSec = sec;
        if (clockRef.current) {
          clockRef.current.textContent = formatTime(sec);
        }
      }
    });
  }, [urn, startMs, endMs]);

  return (
    <div className="sr-mo-window">
      <span ref={clockRef}>{formatTime(startMs / 1000)}</span>
      <span className="sr-mo-window__bar">
        <span ref={fillRef} className="sr-mo-window__fill" />
      </span>
      <span>{formatTime(endMs / 1000)}</span>
    </div>
  );
});
