import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { OwnCheck } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Button } from '../ui';

export const LyricsPasteTab = memo(function LyricsPasteTab({
  urn,
  onCancel,
}: {
  urn: string;
  onCancel: () => void;
}) {
  const t = useT();
  const saving = useSlice('ui.lyrics_editor', (e) => e?.urn === urn && e.busy.kind === 'paste');
  const failed = useSlice('ui.lyrics_editor', (e) => e?.urn === urn && e.failed === 'paste');
  const [text, setText] = useState('');
  const revision = useRef(0);
  const [check, setCheck] = useState<OwnCheck | null>(null);
  const edit = useCallback((value: string) => {
    revision.current++;
    setCheck(null);
    setText(value);
  }, []);
  const areaRef = useRef<HTMLTextAreaElement | null>(null);

  useEffect(() => {
    let alive = true;
    void rpc('lyrics.edit_text', { urn })
      .then((initial) => {
        if (alive && initial && revision.current === 0) edit(initial);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [urn, edit]);

  useEffect(() => {
    let alive = true;
    const version = revision.current;
    void rpc('lyrics.check', { text })
      .then((res) => {
        if (alive && revision.current === version) setCheck(res);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [text]);

  const jumpToLine = (lineIdx: number) => {
    const el = areaRef.current;
    if (!el) return;
    const rows = text.split('\n');
    let start = 0;
    for (let i = 0; i < lineIdx && i < rows.length; i += 1) {
      start += (rows[i]?.length ?? 0) + 1;
    }
    const end = start + (rows[lineIdx]?.length ?? 0);
    el.focus();
    el.setSelectionRange(start, end);
  };

  const save = () => {
    if (!check?.can_save || saving) return;
    void rpc('ui.lyrics_editor_paste', { urn, text }).catch(() => {});
  };

  return (
    <div data-ui="lyrics-paste" className="ly-attach__body">
      <textarea
        ref={areaRef}
        value={text}
        onChange={(e) => edit(e.target.value)}
        onKeyDown={(e) => {
          if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
            e.preventDefault();
            save();
          }
        }}
        rows={10}
        placeholder={t('trLyricsPastePlaceholder')}
        className="ly-attach__area"
      />
      <div className="ly-attach__foot">
        <div className="ly-attach__status">
          {failed ? (
            <span className="ly-attach__err">{t('lySaveRefused')}</span>
          ) : check?.too_long ? (
            <span className="ly-attach__err">{t('trLyricsPasteTooLong')}</span>
          ) : check?.bad_line != null ? (
            <button
              type="button"
              className="ly-attach__bad"
              onClick={() => jumpToLine(check.bad_line as number)}
            >
              {t('trLyricsPasteBadLine', { line: check.bad_line + 1 })}
            </button>
          ) : check && check.lines > 0 ? (
            <span className="ly-attach__hint">
              {check.kind === 'synced' ? t('lySynced') : t('lyPlain')} ·{' '}
              {t('trLyricsPasteHint', { lines: check.lines })}
            </span>
          ) : null}
        </div>
        <div className="ly-attach__btns">
          <Button variant="ghost" size="sm" onClick={onCancel}>
            {t('cancel')}
          </Button>
          <Button variant="primary" size="sm" disabled={!check?.can_save || saving} onClick={save}>
            {saving ? t('plSaving') : t('plSave')}
          </Button>
        </div>
      </div>
    </div>
  );
});
