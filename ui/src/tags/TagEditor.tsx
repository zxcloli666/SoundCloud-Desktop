import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { UserTagBadge, useUserTag } from './UserTagBadge';
import './tags.css';

export const TagEditor = memo(function TagEditor({
  userUrn,
  hasStar,
}: {
  userUrn: string;
  hasStar: boolean;
}) {
  const tag = useUserTag(userUrn);
  const presets = useSlice('ui.user_tags', (v) => v?.presets ?? []);
  const saving = useSlice('ui.user_tags', (v) => v?.saving ?? false);

  const [open, setOpen] = useState(false);
  const [label, setLabel] = useState(tag?.customLabel ?? '');
  const [gradient, setGradient] = useState(tag?.gradient ?? 'aurora');

  useEffect(() => {
    if (tag?.customLabel) setLabel(tag.customLabel);
    if (tag?.gradient) setGradient(tag.gradient);
  }, [tag?.customLabel, tag?.gradient]);

  if (!hasStar) return null;

  if (!open) {
    return (
      <button type="button" className="sc-tag-editor__btn" onClick={() => setOpen(true)}>
        {tag?.customLabel ? 'Изменить тег' : 'Добавить градиентный тег'}
      </button>
    );
  }

  const trimmed = label.trim();
  const save = () => {
    if (!trimmed || saving) return;
    void rpc('ui.tags_set_me', { label: trimmed, gradient })
      .then((ok) => {
        if (ok) setOpen(false);
      })
      .catch(() => {});
  };

  const clear = () => {
    if (saving) return;
    void rpc('ui.tags_clear_me')
      .then((ok) => {
        if (ok) {
          setLabel('');
          setOpen(false);
        }
      })
      .catch(() => {});
  };

  return (
    <div className="sc-tag-editor">
      <div className="sc-tag-editor__row">
        <input
          type="text"
          maxLength={24}
          value={label}
          placeholder="Свой тег (до 24 символов)"
          className="sc-tag-editor__input"
          onChange={(e) => setLabel(e.target.value)}
        />
        {trimmed && (
          <UserTagBadge
            tag={{
              userUrn,
              role: null,
              customLabel: trimmed,
              gradient,
            }}
          />
        )}
      </div>
      <div className="sc-tag-editor__presets">
        {presets.map((p) => (
          <button
            key={p.id}
            type="button"
            title={p.id}
            aria-label={p.id}
            className={gradient === p.id ? 'sc-tag-swatch is-active' : 'sc-tag-swatch'}
            style={{ background: `linear-gradient(135deg, ${p.colors[0]}, ${p.colors[1]})` }}
            onClick={() => setGradient(p.id)}
          />
        ))}
      </div>
      <div className="sc-tag-editor__row">
        <button
          type="button"
          className="sc-tag-editor__btn"
          disabled={!trimmed || saving}
          onClick={save}
        >
          Сохранить
        </button>
        {tag?.customLabel && (
          <button type="button" className="sc-tag-editor__btn" disabled={saving} onClick={clear}>
            Убрать
          </button>
        )}
        <button type="button" className="sc-tag-editor__btn" onClick={() => setOpen(false)}>
          Отмена
        </button>
      </div>
    </div>
  );
});
