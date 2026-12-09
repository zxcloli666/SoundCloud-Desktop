import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { Switch } from '../ui';
import { EqActions, type EqForm, SavePresetForm } from './EqActions';
import { EqCurve } from './EqCurve';
import { EqPreamp } from './EqPreamp';
import { EqPresets } from './EqPresets';
import { EqExportForm, EqImportForm } from './EqTransfer';
import { ExpandBtn } from './ExpandBtn';
import './sound-eq.css';
import './sound-transfer.css';

export const EqSection = memo(function EqSection({ full }: { full: boolean }) {
  const t = useT();
  const on = useSlice('sound.eq', (s) => s?.enabled ?? false);
  const [form, setForm] = useState<EqForm | null>(null);
  const close = () => setForm(null);

  return (
    <section role="group" data-ui="sound-eq" aria-label={t('sndEqTitle')} className="sound-col">
      <div className="sound-col__head">
        <span className="sound-label">{t('sndEqTitle')}</span>
        <span className="sound-col__gap" />
        {full && form === 'save' && <SavePresetForm onDone={close} />}
        {full && form !== 'save' && <EqActions form={form} onForm={setForm} />}
        <ExpandBtn full={full} section="eq" onToggle={close} />
        <Switch
          checked={on}
          label={t('sndEqTitle')}
          onChange={(next) => void rpc('sound.set_eq_enabled', { on: next }).catch(() => {})}
        />
      </div>
      <div className="sound-eq-body">
        {full && <EqPreamp />}
        <EqCurve full={full} />
      </div>
      {form === 'import' && <EqImportForm onDone={close} />}
      {form === 'export' && <EqExportForm onDone={close} />}
      {(form === null || form === 'save') && (
        <EqPresets full={full} onSave={() => setForm('save')} />
      )}
    </section>
  );
});
