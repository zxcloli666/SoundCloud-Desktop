import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { EqPresetItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, ExpandIcon, MinimizeIcon, Switch } from '../ui';
import { EqCurve, EqPreampControl } from './EqCurve';

const EMPTY_PRESETS: EqPresetItem[] = [];

export const EqSection = memo(function EqSection({
  full,
  onToggleExpand,
}: {
  full: boolean;
  onToggleExpand: () => void;
}) {
  const t = useT();
  const enabled = useSlice('sound.eq', (s) => s?.enabled ?? false);
  const preset = useSlice('sound.eq', (s) => s?.preset ?? 'flat');
  const presets = useSlice('sound.presets', (s) => s?.items ?? EMPTY_PRESETS);
  const presetsFull = useSlice('sound.presets', (s) => s?.full ?? false);

  const [saving, setSaving] = useState(false);
  const [name, setName] = useState('');
  const [transfer, setTransfer] = useState<'none' | 'import' | 'export'>('none');
  const [importText, setImportText] = useState('');
  const [exportFormat, setExportFormat] = useState<'apo' | 'graphic'>('apo');
  const [exportText, setExportText] = useState('');

  const openExport = (fmt: 'apo' | 'graphic') => {
    setExportFormat(fmt);
    setTransfer('export');
    void rpc('sound.export_eq', { format: fmt })
      .then(setExportText)
      .catch(() => {});
  };

  const savePreset = () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    void rpc('sound.save_eq_preset', { name: trimmed })
      .then(() => {
        setName('');
        setSaving(false);
      })
      .catch(() => {});
  };

  return (
    <section data-ui="sound-eq" className="sound-card">
      <div className="sound-card__head">
        <h4 className="sound-card__title">{t('sndEqTitle')}</h4>
        <div className="sound-card__tools">
          {full && (
            <div data-ui="sound-eq-actions" className="set-inline-row">
              <button
                type="button"
                className="sound-mini-btn"
                onClick={() => void rpc('sound.reset_eq').catch(() => {})}
              >
                {t('sndEqReset')}
              </button>
              <button
                type="button"
                className="sound-mini-btn"
                data-active={transfer === 'import' ? 'true' : 'false'}
                onClick={() => setTransfer(transfer === 'import' ? 'none' : 'import')}
              >
                {t('sndEqImport')}
              </button>
              <button
                type="button"
                className="sound-mini-btn"
                data-active={transfer === 'export' ? 'true' : 'false'}
                onClick={() =>
                  transfer === 'export' ? setTransfer('none') : openExport(exportFormat)
                }
              >
                {t('sndEqExport')}
              </button>
              {!presetsFull && (
                <button
                  type="button"
                  className="sound-mini-btn"
                  onClick={() => setSaving((v) => !v)}
                >
                  {t('sndEqSaveAs')}
                </button>
              )}
            </div>
          )}
          <button
            type="button"
            data-ui="sound-expand"
            className="sound-mini-btn"
            aria-label={full ? t('sndCollapse') : t('sndExpand')}
            onClick={onToggleExpand}
          >
            {full ? <MinimizeIcon size={12} /> : <ExpandIcon size={12} />}
          </button>
          <Switch
            checked={enabled}
            label={t('sndEqTitle')}
            onChange={(on) => void rpc('sound.set_eq_enabled', { on }).catch(() => {})}
          />
        </div>
      </div>

      {saving && (
        <div data-ui="sound-eq-save" className="set-inline-row">
          <input
            type="text"
            maxLength={24}
            value={name}
            placeholder={t('sndEqSavePlaceholder')}
            className="set-input"
            style={{ flex: 1 }}
            onChange={(e) => setName(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') savePreset();
            }}
          />
          <button type="button" className="set-btn" data-tone="accent" onClick={savePreset}>
            {t('sndEqSave')}
          </button>
        </div>
      )}

      {transfer !== 'none' && (
        <div data-ui="sound-eq-transfer" className="sound-transfer">
          {transfer === 'import' ? (
            <>
              <textarea
                value={importText}
                placeholder={t('sndEqImportPlaceholder')}
                className="set-textarea"
                style={{ minHeight: 84 }}
                onChange={(e) => setImportText(e.target.value)}
              />
              <div className="set-inline-row">
                <button
                  type="button"
                  className="set-btn"
                  onClick={() => void rpc('sound.import_eq_pick', {}).catch(() => {})}
                >
                  {t('sndEqImportFile')}
                </button>
                <button
                  type="button"
                  className="set-btn"
                  data-tone="accent"
                  onClick={() => {
                    void rpc('sound.import_eq', { text: importText })
                      .then(() => setTransfer('none'))
                      .catch(() => {});
                  }}
                >
                  {t('sndEqApply')}
                </button>
              </div>
            </>
          ) : (
            <>
              <div className="set-inline-row">
                <button
                  type="button"
                  className="sound-mini-btn"
                  data-active={exportFormat === 'apo' ? 'true' : 'false'}
                  onClick={() => openExport('apo')}
                >
                  APO
                </button>
                <button
                  type="button"
                  className="sound-mini-btn"
                  data-active={exportFormat === 'graphic' ? 'true' : 'false'}
                  onClick={() => openExport('graphic')}
                >
                  GraphicEQ
                </button>
                <button
                  type="button"
                  className="sound-mini-btn"
                  onClick={() => void navigator.clipboard?.writeText(exportText)}
                >
                  {t('sndEqCopy')}
                </button>
                <button
                  type="button"
                  className="sound-mini-btn"
                  onClick={() =>
                    void rpc('sound.save_eq_pick', { format: exportFormat }).catch(() => {})
                  }
                >
                  {t('sndEqSaveFile')}
                </button>
              </div>
              <textarea
                readOnly
                value={exportText}
                className="set-textarea"
                style={{ minHeight: 72 }}
              />
            </>
          )}
        </div>
      )}

      <div className="sound-eq-stage">
        {full && <EqPreampControl />}
        <EqCurve full={full} />
      </div>

      <div data-ui="sound-eq-presets" className="sound-presets">
        {presets.map((item) => {
          const isOn = preset === item.id;
          return (
            <button
              key={item.id}
              type="button"
              className="sound-preset"
              data-active={isOn ? 'true' : 'false'}
              onClick={() => void rpc('sound.apply_eq_preset', { id: item.id }).catch(() => {})}
            >
              <span>{item.name}</span>
              {full && item.own && (
                <span
                  role="button"
                  tabIndex={0}
                  aria-label={t('sndEqDeletePreset')}
                  className="sound-preset__del"
                  onClick={(e) => {
                    e.stopPropagation();
                    void rpc('sound.delete_eq_preset', { id: item.id }).catch(() => {});
                  }}
                >
                  <CloseIcon size={10} />
                </span>
              )}
            </button>
          );
        })}
      </div>
    </section>
  );
});
