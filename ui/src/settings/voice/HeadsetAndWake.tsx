import { memo } from 'react';
import { rpc } from '../../core';
import type {
  VoiceActivationSettingsUiView,
  VoiceHeadsetGesture,
  VoiceWakeHourUi,
} from '../../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../../i18n';
import { CheckIcon } from '../../ui';
import { CountdownRing } from '../../voice/CountdownRing';
import { SettingsButton, SettingsRange, SettingsSegmented } from '../primitives';
import { VoicePill } from './Block';
import { HeadsetIcon } from './voiceIcons';

type BoundGesture = Exclude<VoiceHeadsetGesture, 'off'>;

const BOUND_LABELS: Record<BoundGesture, MessageKey> = {
  double: 'vsActBoundDouble',
  triple: 'vsActBoundTriple',
  next: 'vsActBoundNext',
  previous: 'vsActBoundPrevious',
};

function falseWakeKey(lang: string, count: number): MessageKey {
  if (lang === 'ru') {
    const mod10 = count % 10;
    const mod100 = count % 100;
    if (mod10 === 1 && mod100 !== 11) return 'vsActFalseOne';
    if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return 'vsActFalseFew';
    return 'vsActFalseMany';
  }
  return count === 1 ? 'vsActFalseOne' : 'vsActFalseOther';
}

export const HeadsetTester = memo(function HeadsetTester({
  act,
}: {
  act: VoiceActivationSettingsUiView;
}) {
  const t = useT();
  const phase = act.headset_phase;
  const learning = phase === 'learning' || phase === 'single';
  const shown = act.headset === 'off' ? null : act.headset;

  const title =
    phase === 'learning'
      ? t('vsActLearnNow')
      : phase === 'single'
        ? t('vsActLearnSingle')
        : phase === 'missed' || !shown
          ? t('vsActLearnMissed')
          : t(BOUND_LABELS[shown]);

  return (
    <div>
      <div data-ui="voice-headset-tester" data-phase={phase} className="vs-headset">
        {phase === 'learned' ? (
          <span className="vs-headset__badge is-ok">
            <CheckIcon size={16} />
          </span>
        ) : learning ? (
          <CountdownRing key={phase} ms={act.headset_learn_ms} size={36}>
            <HeadsetIcon size={15} />
          </CountdownRing>
        ) : (
          <span className="vs-headset__badge">
            <HeadsetIcon size={15} />
          </span>
        )}

        <span className="vs-headset__body">
          {shown && !learning && phase !== 'missed' && act.headset_dots > 0 && (
            <span aria-hidden="true" className="vs-headset__dots">
              {Array.from({ length: act.headset_dots }, (_, i) => (
                <span
                  key={i}
                  className={phase === 'learned' ? 'vs-headset__dot is-lit' : 'vs-headset__dot'}
                />
              ))}
            </span>
          )}
          <span className="vs-headset__label">{title}</span>
        </span>

        {learning ? (
          <SettingsButton
            label={t('vsActStopTest')}
            onClick={() => void rpc('voice.headset_learn_stop').catch(() => {})}
          />
        ) : (
          <SettingsButton
            label={phase === 'missed' ? t('vsActAgain') : t('vsActRebind')}
            onClick={() => void rpc('voice.headset_learn').catch(() => {})}
          />
        )}
      </div>

      <div className="vs-headset-pick">
        <SettingsSegmented<BoundGesture>
          value={shown ?? 'double'}
          options={[
            { id: 'double', label: t('vsActGestureDouble') },
            { id: 'triple', label: t('vsActGestureTriple') },
            { id: 'next', label: t('vsActGestureNext') },
            { id: 'previous', label: t('vsActGesturePrevious') },
          ]}
          onChange={(gesture) =>
            void rpc('ui.voice_set_headset_gesture', { gesture }).catch(() => {})
          }
        />
      </div>
    </div>
  );
});

const Sparkline = memo(function Sparkline({ hours }: { hours: VoiceWakeHourUi[] }) {
  return (
    <span aria-hidden="true" className="vs-spark">
      {hours.map((bin, i) => (
        <span key={i} className="vs-spark__bar">
          <span className="vs-spark__ok" style={{ height: `${bin.ok_pct}%` }} />
          <span className="vs-spark__bad" style={{ height: `${bin.bad_pct}%` }} />
        </span>
      ))}
    </span>
  );
});

export const WakeBlock = memo(function WakeBlock({ act }: { act: VoiceActivationSettingsUiView }) {
  const t = useT();
  const lang = useLang();

  return (
    <div className="vs-wake">
      {act.echo_off && (
        <div className="vs-wake__warn">
          <span className="vs-wake__warn-text">{t('vsActNeedsEcho')}</span>
          <SettingsButton
            label={t('vsActEchoOn')}
            onClick={() => void rpc('voice.patch', { echo: 'auto' }).catch(() => {})}
          />
        </div>
      )}

      {act.wake_names.length > 0 && (
        <ul aria-label={t('vsActNames')} className="vs-wake__names">
          {act.wake_names.map((name) => (
            <li key={name}>
              <VoicePill tone="accent">{name}</VoicePill>
            </li>
          ))}
        </ul>
      )}

      <div>
        <div className="vs-wake__scale">
          <span>{t('vsActRarer')}</span>
          <span className="vs-slider__val">{Math.round(act.wake_sensitivity * 100)}</span>
          <span>{t('vsActOftener')}</span>
        </div>
        <SettingsRange
          value={act.wake_sensitivity}
          min={0}
          max={1}
          step={0.05}
          ariaLabel={t('vsActWake')}
          onChange={(sensitivity) =>
            void rpc('voice.patch', { activation: { wake: { sensitivity } } }).catch(() => {})
          }
        />
      </div>

      <div className="vs-wake__stat">
        <Sparkline hours={act.wake_hours} />
        <span style={{ fontSize: 12, lineHeight: 1.25 }}>
          <span
            style={{
              display: 'block',
              fontWeight: 600,
              color: act.wake_false_warn ? 'rgb(var(--bad))' : 'rgb(var(--ink) / 0.82)',
            }}
          >
            {t(falseWakeKey(lang, act.wake_false_today), { count: act.wake_false_today })}
          </span>
          <span style={{ color: 'rgb(var(--ink) / 0.42)' }}>{t('vsActLastDay')}</span>
        </span>
      </div>
    </div>
  );
});
