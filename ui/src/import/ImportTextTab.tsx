import { memo, useEffect, useRef, useState } from 'react';
import { rpc } from '../core';
import type { TextPreview } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { Button, FileTextIcon, VkIcon } from '../ui';

export const ImportTextTab = memo(function ImportTextTab({ initialText }: { initialText: string }) {
  const t = useT();
  const [text, setText] = useState(initialText);
  const [preview, setPreview] = useState<TextPreview>({ count: 0, vk: false });
  const seqRef = useRef(0);

  useEffect(() => {
    setText(initialText);
  }, [initialText]);

  useEffect(() => {
    const seq = ++seqRef.current;
    if (!text.trim()) {
      setPreview({ count: 0, vk: false });
      return;
    }
    void rpc('import.text_preview', { text }).then(
      (found) => {
        if (seqRef.current === seq) setPreview(found);
      },
      () => {
        if (seqRef.current === seq) setPreview({ count: 0, vk: false });
      },
    );
  }, [text]);

  const pickFile = () => {
    void rpc('import.pick_list_file', null)
      .then((res) => {
        if (!res) return;
        setText(res.text);
        setPreview(res.preview);
      })
      .catch(() => {});
  };

  const start = () => {
    if (!text.trim()) return;
    void rpc('import.start', { kind: 'text', text }).catch(() => {});
  };

  return (
    <ProfileScope id="import-text-tab">
      <div className="imp-tab-body">
        <textarea
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder={t('impTextPlaceholder')}
          rows={8}
          spellCheck={false}
          className="imp-input imp-textarea"
        />
        <div className="imp-text-meta">
          <p className={preview.vk ? 'imp-vk is-vk' : 'imp-vk'}>
            <VkIcon size={13} />
            <span className="imp-truncate">{t('impVkHint')}</span>
          </p>
          <div className="imp-text-right">
            {preview.count > 0 && (
              <span className="imp-mono imp-count">
                {t('impSavedCount', { count: preview.count })}
              </span>
            )}
            <Button variant="ghost" size="xs" icon={<FileTextIcon size={12} />} onClick={pickFile}>
              {t('impPickFile')}
            </Button>
          </div>
        </div>
        <p className="imp-hint">{t('impLimitHint')}</p>
        <div className="imp-form-foot">
          <Button variant="primary" size="md" disabled={!text.trim()} onClick={start}>
            {t('impStart')}
          </Button>
        </div>
      </div>
    </ProfileScope>
  );
});
