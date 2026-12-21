import { memo, useCallback, useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { isPageVisible, onEvent, rpc, useSlice } from '../core';
import type { NewsAction, NewsAnnouncement } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { Button, CloseIcon, LoaderIcon, Modal, SafeImg } from '../ui';
import { NewsBannerCard, newsAccentKey, newsActionVariant } from './NewsBannerCard';
import { NewsBody, newsSnippet } from './NewsBody';
import './news.css';
import './news-modal.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const NewsAnnouncementCard = memo(function NewsAnnouncementCard({
  item,
}: {
  item: NewsAnnouncement;
}) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [actionErr, setActionErr] = useState<string | null>(null);

  useEffect(() => {
    setOpen(false);
    setBusyId(null);
    setActionErr(null);
    if (isPageVisible()) {
      void rpc('news.mark_seen', { id: item.id }).catch(() => {});
    }
  }, [item.id]);

  useEffect(() => {
    return onEvent('voice.open_news', () => setOpen(true));
  }, []);

  const dismiss = useCallback(() => {
    setOpen(false);
    void rpc('news.dismiss', { id: item.id }).catch(() => {});
  }, [item.id]);

  const runAction = useCallback(
    async (action: NewsAction) => {
      setBusyId(action.id);
      setActionErr(null);
      try {
        const res = await rpc('news.act', { item_id: item.id, action_id: action.id });
        if (!res.ok) {
          setActionErr(res.error || t('newsActionFailed'));
          return;
        }
        dismiss();
      } catch {
        setActionErr(t('newsActionFailed'));
      } finally {
        setBusyId(null);
      }
    },
    [dismiss, item.id, t],
  );

  const accent = newsAccentKey(item.accent);
  const thumb = item.media.find((m) => m.url)?.url ?? null;
  const heroMedia = item.media.filter((m) => m.url);
  const preview = newsSnippet(item.summary, item.body);

  return (
    <>
      <div data-ui="toast" data-news-accent={accent} data-tone={item.tone} className="news-toast">
        <button type="button" className="news-toast__card" onClick={() => setOpen(true)}>
          <span className="news-toast__dot" aria-hidden="true" />
          <div className="news-toast__content">
            <div className="news-toast__title-row">
              {item.badge && <span className="news-toast__badge">{item.badge}</span>}
              <span className="news-toast__title">{item.title}</span>
            </div>
            {preview && <p className="news-toast__desc">{preview}</p>}
          </div>
          <SafeImg src={thumb} alt="" className="news-toast__thumb" decoding="async" />
        </button>
        <button
          type="button"
          className="news-toast__close"
          aria-label={t('close')}
          onClick={(e) => {
            e.stopPropagation();
            dismiss();
          }}
        >
          <CloseIcon size={11} />
        </button>
      </div>

      <Modal open={open} bare width={480} closeLabel={t('newsClose')} onClose={dismiss}>
        <div className="news-modal" data-news-accent={accent}>
          <div className="news-modal__head">
            <div className="news-modal__head-left">
              <span className="news-modal__dot" aria-hidden="true" />
              {item.badge && <span className="news-toast__badge">{item.badge}</span>}
              <h2 className="news-modal__title">{item.title}</h2>
            </div>
            <button
              type="button"
              className="news-modal__x"
              aria-label={t('newsClose')}
              onClick={dismiss}
            >
              <CloseIcon size={13} />
            </button>
          </div>

          {heroMedia.length > 0 && (
            <div className="news-modal__media">
              {heroMedia.map((media) => (
                <SafeImg
                  key={media.sha256}
                  src={media.url}
                  alt={media.alt ?? ''}
                  className="news-modal__img"
                  decoding="async"
                />
              ))}
            </div>
          )}

          <div className="news-modal__body">
            {item.body.length > 0 ? (
              <NewsBody blocks={item.body} />
            ) : (
              item.summary && <p className="news-body__p">{item.summary}</p>
            )}
            {actionErr && (
              <p role="alert" className="news-modal__err">
                {actionErr}
              </p>
            )}
          </div>

          <div className="news-modal__foot">
            {item.actions.map((action) => (
              <Button
                key={action.id}
                variant={newsActionVariant(action.style)}
                size="md"
                disabled={busyId !== null}
                icon={
                  busyId === action.id ? <LoaderIcon size={13} className="tg-spin" /> : undefined
                }
                className="news-modal__btn"
                onClick={() => void runAction(action)}
              >
                {action.label}
              </Button>
            ))}
            <Button variant="default" size="md" className="news-modal__btn" onClick={dismiss}>
              {t('newsClose')}
            </Button>
          </div>
        </div>
      </Modal>
    </>
  );
});

const NewsAnnouncementHost = memo(function NewsAnnouncementHost() {
  const item = useSlice('news.announcement', (s) => s?.item ?? null);
  return (
    <ProfileScope id="news-announcement">
      {item ? <NewsAnnouncementCard item={item} /> : null}
    </ProfileScope>
  );
});

const NewsBannerHost = memo(function NewsBannerHost() {
  const item = useSlice('news.banner', (s) => s?.item ?? null);
  return (
    <ProfileScope id="news-banner">{item ? <NewsBannerCard item={item} /> : null}</ProfileScope>
  );
});

export const NewsToast = memo(function NewsToast() {
  return createPortal(
    <div className="news-stack" aria-live="polite">
      <NewsBannerHost />
      <NewsAnnouncementHost />
    </div>,
    portalRoot(),
  );
});
