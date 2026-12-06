import { Fragment, memo } from 'react';
import { rpc } from '../core';
import type { RichTextPart } from '../core/gen/rpc';

export const RichText = memo(function RichText({
  parts,
  fallback,
  onSeek,
}: {
  parts: ReadonlyArray<RichTextPart>;
  fallback?: string;
  onSeek: (seconds: number) => void;
}) {
  if (parts.length === 0) {
    return <>{fallback ?? ''}</>;
  }

  return (
    <>
      {parts.map((part, idx) => {
        if (part.kind === 'text') return <Fragment key={idx}>{part.text}</Fragment>;
        if (part.kind === 'link') {
          return (
            <button
              key={idx}
              type="button"
              className="tr-rich__link"
              onClick={() => void rpc('opener.open_url', { url: part.href }).catch(() => {})}
            >
              {part.text}
            </button>
          );
        }
        if (part.kind === 'mention') {
          return (
            <span key={idx} className="tr-rich__mention">
              {part.text}
            </span>
          );
        }
        return (
          <button
            key={idx}
            type="button"
            className="tr-rich__time"
            onClick={() => onSeek(part.seconds)}
          >
            {part.text}
          </button>
        );
      })}
    </>
  );
});
