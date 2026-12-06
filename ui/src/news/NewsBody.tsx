import { memo } from 'react';
import { rpc } from '../core';
import type { NewsBlock, NewsInline } from '../core/gen/rpc';

function renderInlines(inlines: readonly NewsInline[], prefix: string) {
  return inlines.map((part, i) => {
    const key = `${prefix}-${i}`;
    switch (part.kind) {
      case 'text':
        return <span key={key}>{part.text}</span>;
      case 'bold':
        return <strong key={key}>{part.text}</strong>;
      case 'italic':
        return <em key={key}>{part.text}</em>;
      case 'code':
        return (
          <code key={key} className="news-body__code">
            {part.text}
          </code>
        );
      case 'link':
        return (
          <button
            key={key}
            type="button"
            className="news-body__link"
            onClick={() => void rpc('opener.offer', { url: part.url }).catch(() => {})}
          >
            {part.label}
          </button>
        );
      default:
        return null;
    }
  });
}

export const NewsBody = memo(function NewsBody({ blocks }: { blocks: readonly NewsBlock[] }) {
  if (blocks.length === 0) return null;
  return (
    <div className="news-body">
      {blocks.map((block, idx) => {
        const key = `b-${idx}`;
        switch (block.kind) {
          case 'paragraph':
            return (
              <p key={key} className="news-body__p">
                {renderInlines(block.inlines, key)}
              </p>
            );
          case 'heading':
            return block.level === 2 ? (
              <h3 key={key} className="news-body__h2">
                {renderInlines(block.inlines, key)}
              </h3>
            ) : (
              <h4 key={key} className="news-body__h3">
                {renderInlines(block.inlines, key)}
              </h4>
            );
          case 'list':
            return (
              <ul key={key} className="news-body__list">
                {block.items.map((item, j) => (
                  <li key={`${key}-i-${j}`}>{renderInlines(item, `${key}-i-${j}`)}</li>
                ))}
              </ul>
            );
          case 'quote':
            return (
              <blockquote key={key} className="news-body__quote">
                {renderInlines(block.inlines, key)}
              </blockquote>
            );
          case 'divider':
            return <hr key={key} className="news-body__hr" />;
          default:
            return null;
        }
      })}
    </div>
  );
});

export function newsSnippet(summary: string | null, blocks: readonly NewsBlock[]): string {
  if (summary && summary.trim().length > 0) return summary;
  for (const block of blocks) {
    if (block.kind === 'paragraph' || block.kind === 'quote' || block.kind === 'heading') {
      const text = block.inlines
        .map((part) => (part.kind === 'link' ? part.label : part.text))
        .join('')
        .trim();
      if (text) return text;
    }
  }
  return '';
}
