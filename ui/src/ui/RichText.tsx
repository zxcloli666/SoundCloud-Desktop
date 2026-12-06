import { Fragment, memo } from 'react';
import { rpc } from '../core';
import type { RichTextPart } from '../core/gen/rpc';
import './RichText.css';

export type RichTextProps = {
  parts: ReadonlyArray<RichTextPart>;
  fallback?: string;
  onSeek?: (seconds: number) => void;
};

export const RichText = memo(function RichText({ parts, fallback, onSeek }: RichTextProps) {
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
              className="ui-rich__link tr-rich__link"
              onClick={(e) => {
                e.stopPropagation();
                void rpc('opener.open_url', { url: part.href }).catch(() => {});
              }}
            >
              {part.text}
            </button>
          );
        }
        if (part.kind === 'mention') {
          return (
            <span key={idx} className="ui-rich__mention tr-rich__mention">
              {part.text}
            </span>
          );
        }
        if (onSeek) {
          return (
            <button
              key={idx}
              type="button"
              className="ui-rich__time tr-rich__time"
              onClick={(e) => {
                e.stopPropagation();
                onSeek(part.seconds);
              }}
            >
              {part.text}
            </button>
          );
        }
        return <Fragment key={idx}>{part.text}</Fragment>;
      })}
    </>
  );
});
