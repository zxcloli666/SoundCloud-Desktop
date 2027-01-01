import { type KeyboardEvent, memo, useRef } from 'react';
import { rpc, useCapabilities } from '../../core';
import type { RoomImages, RoomStarState } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import { Button, CrownIcon, ImageIcon, LoaderIcon, ShieldIcon, StarIcon, UserIcon } from '../../ui';
import { useRoomPopoverClose } from './RoomPopover';

type Who = 'host' | 'mod' | 'member';
const PEOPLE: readonly Who[] = ['host', 'mod', 'member', 'member'];
const STEP: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

function allowed(policy: RoomImages, who: Who): boolean {
  if (policy === 'off') return false;
  return policy === 'members' || who !== 'member';
}

function PolicyGlyph({ policy }: { policy: RoomImages }) {
  return (
    <span aria-hidden="true" className="ch-rm-pglyph">
      {PEOPLE.map((who, idx) => {
        const on = allowed(policy, who);
        return (
          <span key={idx} className={on ? 'ch-rm-pglyph__face is-on' : 'ch-rm-pglyph__face'}>
            {who === 'host' ? (
              <CrownIcon size={8} />
            ) : who === 'mod' ? (
              <ShieldIcon size={8} />
            ) : (
              <UserIcon size={8} />
            )}
          </span>
        );
      })}
      {policy === 'off' && <span className="ch-rm-pglyph__slash" />}
    </span>
  );
}

export const RoomImagesPolicy = memo(function RoomImagesPolicy({
  policy,
  options,
  busy,
  starState,
}: {
  policy: RoomImages;
  options: readonly RoomImages[];
  busy: boolean;
  starState: RoomStarState;
}) {
  const t = useT();
  const caps = useCapabilities();
  const closePop = useRoomPopoverClose();
  const radios = useRef<(HTMLButtonElement | null)[]>([]);

  const pick = (next: RoomImages) => {
    if (next !== policy) {
      void rpc('ui.chat_room_set_images', { policy: next }).catch(() => {});
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = STEP[event.key];
    if (step === undefined) return;
    event.preventDefault();
    const from = Math.max(0, options.indexOf(policy));
    const to = (from + step + options.length) % options.length;
    const chosen = options[to];
    if (chosen) pick(chosen);
    radios.current[to]?.focus();
  };

  return (
    <div data-ui="room-images-policy" className="ch-rm-policy">
      <div className="ch-rm-policy__head">
        <ImageIcon
          size={14}
          className={policy !== 'off' && starState === 'star' ? 'ch-bg-accent' : 'ch-rm-muted-ico'}
        />
        <span className="ch-rm-rule-label">{t('chRmPerksImagesTitle')}</span>
        {busy && <LoaderIcon size={12} className="ch-bg-spin ch-rm-muted-ico" />}
        {starState !== 'star' && (
          <span className="ch-rm-star-mark" title={t('chRmPerksNeedsStar')}>
            <StarIcon size={9} filled />
          </span>
        )}
      </div>

      <div
        role="radiogroup"
        aria-label={t('chRmPerksImagesTitle')}
        aria-busy={busy}
        onKeyDown={onKeyDown}
        className="ch-rm-policy__group"
      >
        {options.map((val, idx) => {
          const on = policy === val;
          return (
            <button
              key={val}
              ref={(el) => {
                radios.current[idx] = el;
              }}
              type="button"
              role="radio"
              aria-checked={on}
              tabIndex={on ? 0 : -1}
              onClick={() => pick(val)}
              className={on ? 'ch-rm-policy__opt is-on' : 'ch-rm-policy__opt'}
            >
              <PolicyGlyph policy={val} />
              <span className="ch-rm-policy__opt-lbl">
                {t(
                  val === 'members'
                    ? 'chRmPerksImagesMembers'
                    : val === 'mods'
                      ? 'chRmPerksImagesMods'
                      : 'chRmPerksImagesOff',
                )}
              </span>
            </button>
          );
        })}
      </div>

      {starState !== 'star' && caps.payments && (
        <div className="ch-rm-policy__star">
          {starState === 'free' ? (
            <>
              <span className="ch-rm-policy__star-lbl">{t('chRmPerksImagesWithStar')}</span>
              <Button
                variant="primary"
                size="sm"
                onClick={() => {
                  closePop();
                  navigate('/star');
                }}
              >
                STAR
              </Button>
            </>
          ) : (
            <span className="ch-rm-policy__soon">{t('chRmPerksStarSoon')}</span>
          )}
        </div>
      )}
    </div>
  );
});
