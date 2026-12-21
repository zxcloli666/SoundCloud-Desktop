import { memo, useCallback, useState } from 'react';
import { rpc } from '../core';
import type { NewsAction, NewsBanner } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Button, type ButtonVariant, CloseIcon, LoaderIcon, Modal } from '../ui';
import { NewsBody, newsSnippet } from './NewsBody';

export function newsAccentKey(accent: string): string {
  if (accent === 'amber' || accent === 'sky' || accent === 'emerald' || accent === 'rose') {
    return accent;
  }
  return 'violet';
}

export function newsActionVariant(style: NewsAction['style']): ButtonVariant {
  if (style === 'primary') return 'primary';
  if (style === 'ghost') return 'ghost';
  return 'default';
}

export const NewsBannerCard = memo(function NewsBannerCard({ item }: { item: NewsBanner }) {
  const t = useT();
  const [busy, setBusy] = useState(false);
  const [open, setOpen] = useState(false);

  const dismiss = useCallback(() => {
    setOpen(false);
    if (item.dismissible) {
      void rpc('news.dismiss', { id: item.id }).catch(() => {});
    }
  }, [item.dismissible, item.id]);

  const act = useCallback(async () => {
    if (!item.action) return;
    setBusy(true);
    try {
      const res = await rpc('news.act', { item_id: item.id, action_id: item.action.id });
      if (res.ok && item.dismissible) {
        dismiss();
      }
    } catch {
      return;
    } finally {
      setBusy(false);
    }
  }, [dismiss, item.action, item.dismissible, item.id]);

  const accent = newsAccentKey(item.accent);
  const preview = newsSnippet(item.summary, item.body);

  return (
    <>
      <div
        data-ui="toast"
        data-news-accent={accent}
        data-tone={item.tone}
        className="news-toast news-toast--banner"
      >
        <div
          className={item.body.length > 0 ? 'news-toast__card is-clickable' : 'news-toast__card'}
          onClick={item.body.length > 0 ? () => setOpen(true) : undefined}
        >
          <span className="news-toast__dot" aria-hidden="true" />
          <div className="news-toast__content">
            <span className="news-toast__title">{item.title}</span>
            {preview && <p className="news-toast__desc">{preview}</p>}
            {item.action && (
              <div className="news-toast__actions">
                <Button
                  variant={newsActionVariant(item.action.style)}
                  size="xs"
                  pill
                  disabled={busy}
                  icon={busy ? <LoaderIcon size={11} className="tg-spin" /> : undefined}
                  onClick={(e) => {
                    e.stopPropagation();
                    void act();
                  }}
                >
                  {item.action.label}
                </Button>
              </div>
            )}
          </div>
        </div>
        {item.dismissible && (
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
        )}
      </div>

      {item.body.length > 0 && (
        <Modal
          open={open}
          bare
          width={460}
          closeLabel={t('newsClose')}
          onClose={() => setOpen(false)}
        >
          <div className="news-modal" data-news-accent={accent}>
            <div className="news-modal__head">
              <div className="news-modal__head-left">
                <span className="news-modal__dot" aria-hidden="true" />
                <h2 className="news-modal__title">{item.title}</h2>
              </div>
              <button
                type="button"
                className="news-modal__x"
                aria-label={t('newsClose')}
                onClick={() => setOpen(false)}
              >
                <CloseIcon size={13} />
              </button>
            </div>
            <div className="news-modal__body">
              <NewsBody blocks={item.body} />
            </div>
            <div className="news-modal__foot">
              {item.action && (
                <Button
                  variant={newsActionVariant(item.action.style)}
                  size="md"
                  disabled={busy}
                  icon={busy ? <LoaderIcon size={13} className="tg-spin" /> : undefined}
                  className="news-modal__btn"
                  onClick={() => void act()}
                >
                  {item.action.label}
                </Button>
              )}
              <Button
                variant="default"
                size="md"
                className="news-modal__btn"
                onClick={() => setOpen(false)}
              >
                {t('newsClose')}
              </Button>
            </div>
          </div>
        </Modal>
      )}
    </>
  );
});
