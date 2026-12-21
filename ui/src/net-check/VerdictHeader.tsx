import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ExcludeList, NetCheckChip } from '../core/gen/rpc';
import { IconTile } from '../host-status';
import { useLang, useT } from '../i18n';
import { OpenExternalIcon } from '../ui';
import { CopyLine } from './CopyLine';
import { VerdictIcon } from './VerdictIcon';

function zapretGuideUrl(lang: string): string {
  return lang === 'ru' ? 'https://docs.scnative.dev/ru/zapret' : 'https://docs.scnative.dev/zapret';
}

function formatCheckedTime(ms: number, lang: string): string {
  try {
    return new Intl.DateTimeFormat(lang, { hour: '2-digit', minute: '2-digit' }).format(
      new Date(ms),
    );
  } catch {
    return new Date(ms).toLocaleTimeString();
  }
}

const ListLines = memo(function ListLines({ list }: { list: ExcludeList }) {
  return (
    <div>
      {list.file && (
        <div className="nc-caption nc-caption--mono" title={list.file}>
          {list.file}
        </div>
      )}
      <CopyLine text={list.lines.join('\n')} />
    </div>
  );
});

const EnvChip = memo(function EnvChip({ chip }: { chip: NetCheckChip }) {
  const t = useT();
  const label =
    chip.kind === 'dpi'
      ? t('ncEnvDpi', { name: chip.name ?? '' })
      : chip.kind === 'timestamps_off'
        ? t('ncEnvTimestampsOff')
        : chip.kind === 'proxy'
          ? t('ncEnvProxy')
          : t('ncEnvVpn', { name: chip.name ?? '' });

  return (
    <span className={`nc-chip nc-chip--${chip.tone}`}>
      <span className="nc-chip__dot-wrap">
        <span className="nc-chip__dot" />
      </span>
      <span>{label}</span>
    </span>
  );
});

export const VerdictHeader = memo(function VerdictHeader() {
  const t = useT();
  const lang = useLang();
  const verdict = useSlice('ui.netcheck', (s) => s?.verdict ?? 'checking');
  const title = useSlice('ui.netcheck', (s) => s?.title ?? '');
  const hint = useSlice('ui.netcheck', (s) => s?.hint ?? '');
  const failed = useSlice('ui.netcheck', (s) => s?.failed ?? false);
  const checkedAtMs = useSlice('ui.netcheck', (s) => s?.checked_at_ms ?? null);
  const chips = useSlice('ui.netcheck', (s) => s?.chips ?? []);
  const fixCommand = useSlice('ui.netcheck', (s) => s?.fix_command ?? null);
  const fixAdmin = useSlice('ui.netcheck', (s) => s?.fix_admin ?? false);
  const dpiAdvice = useSlice('ui.netcheck', (s) => s?.dpi_advice ?? null);
  const cutPlan = useSlice('ui.netcheck', (s) => s?.cut_plan ?? null);

  const time = checkedAtMs !== null ? formatCheckedTime(checkedAtMs, lang) : null;

  return (
    <div className="nc-head">
      <IconTile>
        <VerdictIcon verdict={verdict} size={24} />
      </IconTile>
      <h2 className="nc-title">{title}</h2>

      {cutPlan ? (
        <>
          <p className="nc-hint">{cutPlan.lead}</p>
          <ol className="nc-cut-list">
            {cutPlan.steps.map((step, at) => (
              <li key={step} className="nc-cut-item">
                <span className="nc-cut-num">{at + 1}</span>
                <span>{step}</span>
              </li>
            ))}
          </ol>
          <div className="nc-block">
            <CopyLine text={cutPlan.domains.join('\n')} />
            {cutPlan.addrs_list && <ListLines list={cutPlan.addrs_list} />}
          </div>
        </>
      ) : (
        <>
          {hint && <p className="nc-hint">{hint}</p>}
          {fixCommand && (
            <div className="nc-block">
              <CopyLine text={fixCommand} />
              {fixAdmin && <p className="nc-admin">{t('ncHintAdmin')}</p>}
            </div>
          )}
          {dpiAdvice && (dpiAdvice.lists.length > 0 || dpiAdvice.apply) && (
            <div className="nc-block">
              {dpiAdvice.lists.map((list) => (
                <ListLines key={list.file ?? 'domains'} list={list} />
              ))}
              {dpiAdvice.apply && (
                <div>
                  <div className="nc-caption">{t('ncHintApply')}</div>
                  <CopyLine text={dpiAdvice.apply} />
                </div>
              )}
              {dpiAdvice.kind === 'flowseal' && (
                <button
                  type="button"
                  onClick={() =>
                    void rpc('opener.open_url', { url: zapretGuideUrl(lang) }).catch(() => {})
                  }
                  className="nc-guide"
                >
                  <OpenExternalIcon size={10} />
                  {t('ncHintGuide')}
                </button>
              )}
            </div>
          )}
        </>
      )}

      {chips.length > 0 && (
        <div className="nc-chips">
          {chips.map((chip) => (
            <EnvChip key={chip.key} chip={chip} />
          ))}
        </div>
      )}

      {time && <div className="nc-time">{t(failed ? 'ncFailedAt' : 'ncCheckedAt', { time })}</div>}
    </div>
  );
});
