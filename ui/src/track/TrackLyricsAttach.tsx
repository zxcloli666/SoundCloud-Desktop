import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { EditTab, OwnCheck } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Button, Input, RefreshIcon, Segmented } from '../ui';
import './TrackLyricsAttach.css';

const LyricsFindTab = memo(function LyricsFindTab({
  urn,
  onDone,
}: {
  urn: string;
  onDone: () => void;
}) {
  const t = useT();
  const find = useSlice('lyrics.find', (f) => f);

  useEffect(() => {
    void rpc('lyrics.find_open', { urn }).catch(() => {});
    return () => {
      void rpc('lyrics.find_close').catch(() => {});
    };
  }, [urn]);

  const query = find?.query ?? '';
  const picks = find?.picks ?? [];

  return (
    <div className="tr-lattach__body">
      <div className="tr-lattach__search">
        <Input
          value={query}
          onChange={(val) => void rpc('lyrics.find_type', { query: val }).catch(() => {})}
          placeholder={t('trLyricsFindPlaceholder')}
        />
        <Button
          variant="ghost"
          size="sm"
          icon={<RefreshIcon size={13} />}
          onClick={() => void rpc('lyrics.find_retry').catch(() => {})}
        >
          {t('retry')}
        </Button>
      </div>

      {find?.loading || find?.searching ? (
        <p className="tr-lyrics__hint">{t('trLyricsLoading')}</p>
      ) : find?.failed ? (
        <p className="tr-lyrics__hint">{t('trLyricsError')}</p>
      ) : picks.length === 0 ? (
        <p className="tr-lyrics__hint">{t('trLyricsFindEmpty')}</p>
      ) : (
        <div className="tr-lattach__picks">
          {picks.map((pick) => (
            <div
              key={pick.lrclibId}
              data-ui="lyrics-candidate"
              data-active={pick.current ? 'true' : undefined}
              className="tr-cand"
            >
              <div className="tr-cand__meta">
                <div className="tr-cand__top">
                  <strong>{pick.title}</strong>
                  <span>{pick.artist}</span>
                  <span className="tr-cand__len">{pick.length}</span>
                  {pick.synced && <span className="tr-cand__badge">LRC</span>}
                </div>
                {pick.preview.length > 0 && (
                  <p className="tr-cand__prev">{pick.preview.slice(0, 2).join(' / ')}</p>
                )}
              </div>
              <Button
                variant={pick.current ? 'default' : 'primary'}
                size="xs"
                onClick={() => {
                  void rpc('lyrics.find_use', { lrclibId: pick.lrclibId })
                    .then(() => onDone())
                    .catch(() => {});
                }}
              >
                {t('trLyricsUse')}
              </Button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
});

const LyricsPasteTab = memo(function LyricsPasteTab({
  urn,
  onDone,
}: {
  urn: string;
  onDone: () => void;
}) {
  const t = useT();
  const [text, setText] = useState('');
  const [check, setCheck] = useState<OwnCheck | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    let alive = true;
    void rpc('lyrics.edit_text', { urn })
      .then((initial) => {
        if (alive && initial) setText(initial);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [urn]);

  useEffect(() => {
    let alive = true;
    void rpc('lyrics.check', { text })
      .then((res) => {
        if (alive) setCheck(res);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [text]);

  const save = () => {
    if (!check?.canSave || saving) return;
    setSaving(true);
    void rpc('lyrics.paste', { urn, text })
      .then(() => onDone())
      .catch(() => {})
      .finally(() => setSaving(false));
  };

  return (
    <div data-ui="lyrics-paste" className="tr-lattach__body">
      <textarea
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
            e.preventDefault();
            save();
          }
        }}
        rows={8}
        placeholder={t('trLyricsPastePlaceholder')}
        className="tr-lattach__area"
      />
      <div className="tr-lattach__foot">
        <span className="tr-lyrics__hint">
          {check?.tooLong
            ? t('trLyricsPasteTooLong')
            : check?.badLine != null
              ? t('trLyricsPasteBadLine', { line: check.badLine + 1 })
              : check && check.lines > 0
                ? t('trLyricsPasteHint', { lines: check.lines })
                : ''}
        </span>
        <div className="tr-lattach__btns">
          <Button variant="ghost" size="sm" onClick={onDone}>
            {t('cancel')}
          </Button>
          <Button variant="primary" size="sm" disabled={!check?.canSave || saving} onClick={save}>
            {saving ? t('plSaving') : t('plSave')}
          </Button>
        </div>
      </div>
    </div>
  );
});

export const TrackLyricsAttach = memo(function TrackLyricsAttach({
  urn,
  initialTab,
  onClose,
}: {
  urn: string;
  initialTab: EditTab;
  onClose: () => void;
}) {
  const t = useT();
  const [tab, setTab] = useState<EditTab>(initialTab);

  return (
    <div data-ui="lyrics-attach" className="tr-lattach">
      <div className="tr-lattach__head">
        <Segmented
          value={tab}
          onChange={setTab}
          ariaLabel={t('trLyricsEdit')}
          options={[
            { value: 'find', label: t('trLyricsFind') },
            { value: 'paste', label: t('trLyricsPaste') },
          ]}
        />
        <Button variant="ghost" size="xs" onClick={onClose}>
          {t('close')}
        </Button>
      </div>
      {tab === 'find' ? (
        <LyricsFindTab urn={urn} onDone={onClose} />
      ) : (
        <LyricsPasteTab urn={urn} onDone={onClose} />
      )}
    </div>
  );
});
