import { memo } from 'react';
import { CloseIcon, OpenExternalIcon } from '../ui';
import { StudioMarkIcon, StudioWaveArt } from './StudioArtwork';
import './StudioCard.css';
import './StudioCardParts.css';

export type StudioCardVariant = 'home' | 'profile';

export type StudioCardLabels = {
  badge?: string;
  title: string;
  subtitle: string;
  chips: ReadonlyArray<string>;
  cta: string;
  dismissAria: string;
};

export type StudioCardProps = {
  variant: StudioCardVariant;
  labels: StudioCardLabels;
  onOpen: () => void;
  onDismiss: () => void;
  className?: string;
};

export const StudioCard = memo(function StudioCard({
  variant,
  labels,
  onOpen,
  onDismiss,
  className,
}: StudioCardProps) {
  const rootClass = className
    ? `sc-studio-card sc-studio-card--${variant} ${className}`
    : `sc-studio-card sc-studio-card--${variant}`;

  return (
    <section
      data-ui="artist-studio-card"
      data-variant={variant}
      className={rootClass}
      aria-label={labels.title}
    >
      <div className="sc-studio-card__glow" aria-hidden="true" />
      <StudioWaveArt variant={variant} />

      <div className="sc-studio-card__inner">
        <div className="sc-studio-card__lead">
          <div className="sc-studio-card__icon" aria-hidden="true">
            <StudioMarkIcon size={variant === 'home' ? 18 : 20} />
          </div>

          <div className="sc-studio-card__copy">
            <div className="sc-studio-card__heading">
              <h3 className="sc-studio-card__title">{labels.title}</h3>
              {labels.badge ? <span className="sc-studio-card__badge">{labels.badge}</span> : null}
            </div>
            <p className="sc-studio-card__subtitle">{labels.subtitle}</p>
          </div>
        </div>

        {labels.chips.length > 0 ? (
          <ul className="sc-studio-card__chips">
            {labels.chips.slice(0, 4).map((chip) => (
              <li key={chip} className="sc-studio-card__chip">
                <span className="sc-studio-card__dot" aria-hidden="true" />
                <span>{chip}</span>
              </li>
            ))}
          </ul>
        ) : null}

        <div className="sc-studio-card__actions">
          <button
            type="button"
            className="sc-studio-card__cta"
            data-ui="artist-studio-open"
            onClick={onOpen}
          >
            <span>{labels.cta}</span>
            <span className="sc-studio-card__cta-icon" aria-hidden="true">
              <OpenExternalIcon size={13} />
            </span>
          </button>

          <button
            type="button"
            className="sc-studio-card__dismiss"
            data-ui="artist-studio-dismiss"
            aria-label={labels.dismissAria}
            title={labels.dismissAria}
            onClick={onDismiss}
          >
            <CloseIcon size={11} />
          </button>
        </div>
      </div>
    </section>
  );
});
