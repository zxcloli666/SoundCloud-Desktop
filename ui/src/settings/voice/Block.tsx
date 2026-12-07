import { memo, type ReactNode } from 'react';

export const VoiceBlock = memo(function VoiceBlock({
  icon,
  title,
  desc,
  control,
  children,
  mark,
}: {
  icon: ReactNode;
  title: ReactNode;
  desc?: ReactNode;
  control?: ReactNode;
  children?: ReactNode;
  mark?: string;
}) {
  return (
    <div data-ui={mark} className="vs-block">
      <div className="vs-block__head">
        <span className="vs-block__icon">{icon}</span>
        <span className="vs-block__text">
          <span className="vs-block__title">{title}</span>
          {desc && <span className="vs-block__desc">{desc}</span>}
        </span>
        {control && <span className="vs-block__ctrl">{control}</span>}
      </div>
      {children && <div className="vs-block__body">{children}</div>}
    </div>
  );
});

export const VoicePill = memo(function VoicePill({
  tone = 'muted',
  children,
}: {
  tone?: 'ok' | 'warn' | 'bad' | 'muted' | 'accent';
  children: ReactNode;
}) {
  return (
    <span className="vs-pill" data-tone={tone === 'muted' ? undefined : tone}>
      {children}
    </span>
  );
});

export const VoiceEmpty = memo(function VoiceEmpty({
  icon,
  text,
  action,
}: {
  icon: ReactNode;
  text: string;
  action?: ReactNode;
}) {
  return (
    <div className="vs-empty">
      <div className="vs-empty__icon">{icon}</div>
      <p className="vs-empty__text">{text}</p>
      {action}
    </div>
  );
});
