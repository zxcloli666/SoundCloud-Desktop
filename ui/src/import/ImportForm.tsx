import { memo, useEffect, useState } from 'react';
import { useSlice } from '../core';
import type { ImportTab } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { ImportLinkTab } from './ImportLinkTab';
import { ImportTextTab } from './ImportTextTab';
import { ImportYandexTab } from './ImportYandexTab';
import './ImportForm.css';

const TABS: ReadonlyArray<{ id: ImportTab; label: MessageKey }> = [
  { id: 'yandex', label: 'impTabYandex' },
  { id: 'link', label: 'impTabLink' },
  { id: 'text', label: 'impTabText' },
];

export const ImportForm = memo(function ImportForm() {
  const t = useT();
  const prefill = useSlice('import.state', (s) => s?.prefill ?? null);
  const [tab, setTab] = useState<ImportTab>(prefill?.tab ?? 'yandex');

  useEffect(() => {
    if (prefill?.tab) setTab(prefill.tab);
  }, [prefill]);

  return (
    <div className="imp-form">
      <div role="tablist" className="imp-seg imp-seg--full">
        {TABS.map(({ id, label }) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            onClick={() => setTab(id)}
            className={tab === id ? 'imp-seg__opt is-on' : 'imp-seg__opt'}
          >
            {t(label)}
          </button>
        ))}
      </div>

      {tab === 'yandex' && <ImportYandexTab />}
      {tab === 'link' && (
        <ImportLinkTab initialUrl={prefill?.tab === 'link' ? prefill.value : ''} />
      )}
      {tab === 'text' && (
        <ImportTextTab initialText={prefill?.tab === 'text' ? prefill.value : ''} />
      )}
    </div>
  );
});
