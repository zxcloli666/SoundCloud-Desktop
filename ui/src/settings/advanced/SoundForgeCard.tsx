import { type CSSProperties, memo, type ReactNode } from 'react';
import { useSlice } from '../../core';
import type { TranscoderState } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import {
  AlertCircleIcon,
  AudioLinesIcon,
  Disc3Icon,
  formatBytes,
  LoaderIcon,
  SparklesIcon,
  usePerfGates,
} from '../../ui';
import { SettingsCard } from '../primitives';
import './SoundForgeCard.css';

function stateColor(state: TranscoderState): { main: string; glow: string } {
  if (state === 'preparing') {
    return {
      main: 'rgb(var(--warn))',
      glow: 'rgb(var(--warn) / 0.3)',
    };
  }
  if (state === 'unavailable') {
    return {
      main: 'rgb(var(--ink) / 0.42)',
      glow: 'rgb(var(--ink) / 0.1)',
    };
  }
  return {
    main: 'var(--color-accent)',
    glow: 'var(--color-accent-glow)',
  };
}

const Conduit = memo(function Conduit({
  active,
  color,
  idleAnim,
  glow,
}: {
  active: boolean;
  color: string;
  idleAnim: boolean;
  glow: boolean;
}) {
  const flow = active && idleAnim;
  return (
    <div className="forge-conduit" aria-hidden="true">
      <div className="forge-conduit__rail" />
      {flow && (
        <div
          className="forge-conduit__flow forge-anim"
          style={
            {
              ['--forge-flow-color' as string]: color,
              filter: glow ? `drop-shadow(0 0 4px ${color})` : undefined,
            } as CSSProperties
          }
        />
      )}
    </div>
  );
});

const Glyph = memo(function Glyph({
  icon,
  accent,
  pulse,
  idleAnim,
  glow,
}: {
  icon: ReactNode;
  accent: boolean;
  pulse: boolean;
  idleAnim: boolean;
  glow: boolean;
}) {
  const bob = pulse && idleAnim;
  const cls = [
    'forge-glyph',
    accent && 'is-accent',
    accent && glow && 'has-glow',
    bob && 'is-bob forge-anim',
  ]
    .filter(Boolean)
    .join(' ');
  return <div className={cls}>{icon}</div>;
});

const NodeMeta = memo(function NodeMeta({
  label,
  value,
  sub,
  accent,
}: {
  label: string;
  value: string;
  sub: string;
  accent?: boolean;
}) {
  return (
    <div className="forge-node">
      <div className={accent ? 'forge-node__label is-accent' : 'forge-node__label'}>{label}</div>
      <div className="forge-node__value">{value}</div>
      <div className="forge-node__sub">{sub}</div>
    </div>
  );
});

const Core = memo(function Core({
  state,
  transcoding,
  idleAnim,
  glow,
  blurPx,
}: {
  state: TranscoderState;
  transcoding: number;
  idleAnim: boolean;
  glow: boolean;
  blurPx: number;
}) {
  const { main, glow: glowColor } = stateColor(state);
  const active = state === 'ready' && transcoding > 0;
  const spin = idleAnim && state !== 'unavailable';
  const unavail = state === 'unavailable';

  const center =
    state === 'preparing' || active ? (
      <span className="forge-spinner forge-anim">
        <LoaderIcon size={26} />
      </span>
    ) : unavail ? (
      <AlertCircleIcon size={26} />
    ) : (
      <AudioLinesIcon size={26} />
    );

  const vars = {
    ['--forge-main' as string]: main,
    ['--forge-glow' as string]: glowColor,
  } as CSSProperties;

  return (
    <div className="forge-core" style={vars}>
      <div
        aria-hidden="true"
        className={spin ? 'forge-core__bloom is-spin forge-anim' : 'forge-core__bloom'}
        style={{
          filter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
          opacity: blurPx > 0 ? 1 : 0.55,
        }}
      />
      {active &&
        idleAnim &&
        glow &&
        [0, 1].map((i) => (
          <div
            key={i}
            aria-hidden="true"
            className="forge-core__emit forge-anim"
            style={{ animationDelay: `${i * 1.1}s` }}
          />
        ))}
      <div
        aria-hidden="true"
        className={[
          'forge-core__outer',
          unavail && 'is-unavailable',
          spin && 'is-spin forge-anim',
          active && 'is-active',
        ]
          .filter(Boolean)
          .join(' ')}
      />
      <div
        aria-hidden="true"
        className={[
          'forge-core__inner',
          unavail && 'is-unavailable',
          spin && 'is-spin forge-anim',
          active && 'is-active',
        ]
          .filter(Boolean)
          .join(' ')}
      />
      <div className={glow ? 'forge-core__disc has-glow' : 'forge-core__disc'}>{center}</div>
      {active && <div className="forge-core__badge">{transcoding}</div>}
    </div>
  );
});

export const SoundForgeCard = memo(function SoundForgeCard() {
  const t = useT();
  const lang = useLang();
  const perf = usePerfGates();
  const forge = useSlice('cache.forge', (s) => s);

  const engine: TranscoderState = forge?.ffmpeg ?? 'preparing';
  const incoming = forge?.incoming ?? 0;
  const incomingBytes = forge?.incoming_bytes ?? 0;
  const transcoding = forge?.transcoding ?? 0;
  const clean = forge?.clean ?? 0;
  const cleanBytes = forge?.clean_bytes ?? 0;

  const active = engine === 'ready' && transcoding > 0;
  const idleAnim = !perf.light && !perf.reduced;
  const blurPx = perf.blur(26);
  const { main } = stateColor(engine);

  const pillLabel =
    engine === 'ready'
      ? active
        ? t('stForgeStatusWorking')
        : t('stForgeStatusReady')
      : engine === 'preparing'
        ? t('stForgeStatusPreparing')
        : t('stForgeStatusUnavailable');

  const message =
    engine === 'preparing'
      ? t('stForgeMsgPreparing')
      : engine === 'unavailable'
        ? t('stForgeMsgUnavailable')
        : transcoding > 0 || incoming > 0
          ? t('stForgeMsgWorking', { active: transcoding, queued: incoming })
          : t('stForgeMsgReady');

  const num = (n: number) => (forge === undefined ? '·' : String(n));

  return (
    <SettingsCard
      title={t('stForgeTitle')}
      desc={t('stForgeDesc')}
      icon={<SparklesIcon size={17} />}
      action={
        <span className="set-chip forge-pill" style={{ color: main }}>
          <span className="forge-pill__dot" style={{ background: main }} />
          {pillLabel}
        </span>
      }
    >
      <div className="forge-body">
        <div className="forge-rail">
          <Glyph
            icon={<AudioLinesIcon size={22} />}
            accent={false}
            pulse={incoming > 0}
            idleAnim={idleAnim}
            glow={perf.glow}
          />
          <Conduit
            active={incoming > 0 || active}
            color={main}
            idleAnim={idleAnim}
            glow={perf.glow}
          />
          <Core
            state={engine}
            transcoding={transcoding}
            idleAnim={idleAnim}
            glow={perf.glow}
            blurPx={blurPx}
          />
          <Conduit
            active={active}
            color="var(--color-accent)"
            idleAnim={idleAnim}
            glow={perf.glow}
          />
          <Glyph
            icon={<Disc3Icon size={22} />}
            accent
            pulse={false}
            idleAnim={idleAnim}
            glow={perf.glow}
          />
        </div>

        <div className="forge-meta">
          <NodeMeta
            label={t('stForgeIncoming')}
            value={num(incoming)}
            sub={incoming > 0 ? formatBytes(incomingBytes, lang) : t('stForgeEmpty')}
          />
          <span />
          <div
            className="forge-engine-label"
            style={{ color: engine === 'ready' ? 'var(--color-accent)' : main }}
          >
            {t('stForgeEngine')}
          </div>
          <span />
          <NodeMeta
            label={t('stForgeClean')}
            value={num(clean)}
            sub={formatBytes(cleanBytes, lang)}
            accent
          />
        </div>

        <div className="forge-banner">
          <span className="forge-banner__icon" style={{ color: main }}>
            {engine === 'unavailable' ? (
              <AlertCircleIcon size={14} />
            ) : engine === 'preparing' ? (
              <span className="forge-spinner forge-anim">
                <LoaderIcon size={14} />
              </span>
            ) : (
              <SparklesIcon size={14} />
            )}
          </span>
          <p className="forge-banner__msg">{message}</p>
        </div>
      </div>
    </SettingsCard>
  );
});
