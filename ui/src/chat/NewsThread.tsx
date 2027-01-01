import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { NewsAction, NewsMessage } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { newsActionVariant } from '../news/NewsBannerCard';
import { NewsBody } from '../news/NewsBody';
import { ArrowLeftIcon, Button, LoaderIcon, MegaphoneIcon } from '../ui';
import { ConversationAvatar } from './ConversationAvatar';
import { formatExactTime, formatNewsDate } from './format';

const EMPTY_ITEMS: ReadonlyArray<NewsMessage> = [];

const NewsMediaImg = memo(function NewsMediaImg({ src, alt }: { src: string; alt: string }) {
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  if (!src || brokenSrc === src) return null;
  return (
    <img
      src={src}
      alt={alt}
      className="ch-news-card__img"
      decoding="async"
      onError={() => setBrokenSrc(src)}
    />
  );
});

const NewsFeedItem = memo(function NewsFeedItem({ item }: { item: NewsMessage }) {
  const lang = useLang();
  const busyActionId = useSlice('ui.chat_shell', (s) =>
    s?.news_busy_item === item.id ? s.news_busy_action : null,
  );
  const heroMedia = item.media.filter((m) => m.url);

  const runAction = useCallback(
    (action: NewsAction) => {
      void rpc('ui.chat_news_act', { item_id: item.id, action_id: action.id }).catch(() => {});
    },
    [item.id],
  );

  return (
    <article className="ch-news-card">
      <div className="ch-news-card__head">
        {item.badge && <span className="ch-news-card__badge">{item.badge}</span>}
        <h3 className="ch-news-card__title">{item.title}</h3>
        <span
          className="ch-news-card__date"
          title={item.published_at > 0 ? formatExactTime(lang, item.published_at) : undefined}
        >
          {formatNewsDate(item.published_at, lang)}
        </span>
      </div>
      {heroMedia.length > 0 &&
        heroMedia.map((media) => (
          <NewsMediaImg key={media.sha256} src={media.url ?? ''} alt={media.alt ?? ''} />
        ))}
      {item.body.length > 0 ? (
        <NewsBody blocks={item.body} />
      ) : (
        item.summary && <p className="news-body__p">{item.summary}</p>
      )}
      {item.actions.length > 0 && (
        <div className="ch-news-card__acts">
          {item.actions.map((action) => (
            <Button
              key={action.id}
              variant={newsActionVariant(action.style)}
              size="sm"
              disabled={busyActionId !== null}
              icon={busyActionId === action.id ? <LoaderIcon size={12} /> : undefined}
              onClick={() => runAction(action)}
            >
              {action.label}
            </Button>
          ))}
        </div>
      )}
    </article>
  );
});

export const NewsThread = memo(function NewsThread({ onBack }: { onBack?: () => void }) {
  const t = useT();
  const title = useSlice('news.channel', (c) => c?.title.trim() || '');
  const unread = useSlice('news.channel', (c) => c?.unread ?? 0);
  const items = useSlice('news.feed', (f) => f?.items ?? EMPTY_ITEMS);

  useEffect(() => {
    if (unread > 0) {
      void rpc('news.mark_read', {}).catch(() => {});
    }
  }, [unread]);

  const heading = title || t('chNewsTitle');

  return (
    <div data-ui="chat-thread" data-kind="news" className="ch-thread">
      <div className="ch-thread__col">
        <header data-ui="chat-thread-header" className="ch-thread__head">
          {onBack && (
            <button
              type="button"
              className="ch-icon-round"
              aria-label={t('chThreadBack')}
              data-ui="back"
              onClick={onBack}
            >
              <ArrowLeftIcon size={16} />
            </button>
          )}
          <ConversationAvatar kind="news" src={null} name={heading} size={36} />
          <div className="ch-thread__head-info">
            <h2 className="ch-thread__name">{heading}</h2>
            <p className="ch-thread__sub">{t('chNewsSubtitle')}</p>
          </div>
        </header>
        <div className="ch-news-feed">
          {items.length === 0 ? (
            <div className="ch-thread__stub">
              <MegaphoneIcon size={24} />
              <span>{t('chNewsEmpty')}</span>
            </div>
          ) : (
            items.map((item) => <NewsFeedItem key={item.id} item={item} />)
          )}
        </div>
      </div>
    </div>
  );
});
