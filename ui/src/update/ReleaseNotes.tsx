import { memo, type ReactNode, useMemo } from 'react';
import { rpc } from '../core';
import { AlertCircleIcon, imageProxyUrl, SafeImg } from '../ui';

function renderInline(text: string, prefix: string): ReactNode[] {
  const parts: ReactNode[] = [];
  const pattern = /!\[([^\]]*)\]\(([^)]+)\)|\[([^\]]+)\]\(([^)]+)\)/g;
  let lastIndex = 0;
  let idx = 0;

  for (let match = pattern.exec(text); match !== null; match = pattern.exec(text)) {
    if (match.index > lastIndex) {
      parts.push(text.slice(lastIndex, match.index));
    }
    const [, imageAlt, imageUrl, linkLabel, linkUrl] = match;
    if (imageUrl) {
      parts.push(
        <SafeImg
          key={`${prefix}-img-${idx}`}
          src={imageProxyUrl(imageUrl) ?? imageUrl}
          alt={imageAlt || ''}
          loading="lazy"
          decoding="async"
          className="up-notes__img"
        />,
      );
    } else if (linkUrl) {
      parts.push(
        <button
          key={`${prefix}-link-${idx}`}
          type="button"
          onClick={() => void rpc('opener.open_url', { url: linkUrl }).catch(() => {})}
          className="up-notes__link"
        >
          {linkLabel}
        </button>,
      );
    }
    lastIndex = pattern.lastIndex;
    idx += 1;
  }

  if (lastIndex < text.length) {
    parts.push(text.slice(lastIndex));
  }
  return parts;
}

function calloutClass(kind: string): string {
  switch (kind) {
    case 'WARNING':
    case 'CAUTION':
      return 'up-callout up-callout--warn';
    case 'IMPORTANT':
      return 'up-callout up-callout--accent';
    case 'TIP':
      return 'up-callout up-callout--ok';
    default:
      return 'up-callout up-callout--info';
  }
}

function renderBody(body: string): ReactNode[] {
  const lines = body.split(/\r?\n/);
  const nodes: ReactNode[] = [];

  for (let index = 0; index < lines.length; index += 1) {
    const trimmed = (lines[index] ?? '').trim();
    if (!trimmed) {
      nodes.push(<div key={index} className="up-notes__gap" />);
      continue;
    }
    if (trimmed.startsWith('### ')) {
      nodes.push(
        <h4 key={index} className="up-notes__h4">
          {renderInline(trimmed.slice(4), `h4-${index}`)}
        </h4>,
      );
      continue;
    }
    if (trimmed.startsWith('## ') || trimmed.startsWith('# ')) {
      nodes.push(
        <h3 key={index} className="up-notes__h3">
          {renderInline(trimmed.replace(/^#+\s*/, ''), `h3-${index}`)}
        </h3>,
      );
      continue;
    }
    if (trimmed.startsWith('- ') || trimmed.startsWith('* ')) {
      nodes.push(
        <p key={index} className="up-notes__li">
          {'\u2022'} {renderInline(trimmed.slice(2), `li-${index}`)}
        </p>,
      );
      continue;
    }

    const callout = trimmed.match(/^>\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*(.*)$/);
    if (callout) {
      const kind = callout[1] ?? 'NOTE';
      const firstLine = callout[2] ?? '';
      const bodyLines: string[] = [];
      if (firstLine) bodyLines.push(firstLine);
      while (index + 1 < lines.length && (lines[index + 1] ?? '').trim().startsWith('>')) {
        index += 1;
        bodyLines.push((lines[index] ?? '').trim().replace(/^>\s?/, ''));
      }
      nodes.push(
        <div key={index} className={calloutClass(kind)}>
          <span style={{ flexShrink: 0, marginTop: 2 }}>
            <AlertCircleIcon size={14} />
          </span>
          <div style={{ minWidth: 0 }}>
            <p className="up-callout__kind">{kind}</p>
            <div className="up-callout__body">
              {bodyLines.map((line, i) => (
                <p key={`${index}-${i}`} style={{ margin: '2px 0' }}>
                  {renderInline(line, `co-${index}-${i}`)}
                </p>
              ))}
            </div>
          </div>
        </div>,
      );
      continue;
    }

    nodes.push(
      <p key={index} className="up-notes__p">
        {renderInline(trimmed, `p-${index}`)}
      </p>,
    );
  }
  return nodes;
}

export const ReleaseNotes = memo(function ReleaseNotes({ body }: { body: string }) {
  const nodes = useMemo(() => renderBody(body), [body]);
  return <div className="up-notes">{nodes}</div>;
});
