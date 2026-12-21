import { memo } from 'react';
import type { Language, SuperlikeSlotItem } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import {
  CloseIcon,
  imageProxyUrl,
  LoaderIcon,
  MusicNoteIcon,
  RepeatIcon,
  SafeImg,
  Skeleton,
} from '../ui';

const pluralCache = new Map<string, Intl.PluralRules>();

function pluralKey(
  lang: Language,
  count: number,
  one: MessageKey,
  few: MessageKey,
  other: MessageKey,
): MessageKey {
  let pr = pluralCache.get(lang);
  if (!pr) {
    pr = new Intl.PluralRules(lang);
    pluralCache.set(lang, pr);
  }
  const form = pr.select(count);
  if (form === 'one') return one;
  if (form === 'few') return few;
  return other;
}

const SlotCover = memo(function SlotCover({
  slot,
  moves,
  busy,
  disabled,
  onPick,
}: {
  slot: SuperlikeSlotItem;
  moves: boolean;
  busy: boolean;
  disabled: boolean;
  onPick: (urn: string) => void;
}) {
  const t = useT();
  const cover = imageProxyUrl(slot.cover_raw, 't200x200');
  const label = t(moves ? 'libSuperMoveFrom' : 'libSuperRemoveFrom', { title: slot.title });

  return (
    <button
      type="button"
      data-ui="superlike-slot"
      title={label}
      aria-label={label}
      disabled={disabled}
      onClick={() => onPick(slot.urn)}
      className={busy ? 'sl-slot is-busy' : 'sl-slot'}
    >
      <SafeImg
        src={cover}
        alt=""
        className="sl-slot__img"
        decoding="async"
        draggable={false}
        fallback={
          <span className="sl-slot__fb" aria-hidden="true">
            <MusicNoteIcon size={16} />
          </span>
        }
      />
      <span className="sl-slot__ov" aria-hidden="true">
        {busy ? (
          <LoaderIcon size={16} className="sl-slot__spin" />
        ) : moves ? (
          <RepeatIcon size={18} />
        ) : (
          <CloseIcon size={18} />
        )}
      </span>
    </button>
  );
});

export const SlotPicker = memo(function SlotPicker({
  slots,
  toFree,
  loading,
  busyUrn,
  onPick,
}: {
  slots: ReadonlyArray<SuperlikeSlotItem>;
  toFree: number;
  loading: boolean;
  busyUrn: string | null;
  onPick: (urn: string) => void;
}) {
  const t = useT();
  const lang = useLang();

  if (loading && (slots.length === 0 || toFree === 0)) {
    return (
      <div className="sl-slots" data-ui="superlike-slots">
        <div className="sl-slots__grid">
          {Array.from({ length: 5 }, (_, i) => (
            <Skeleton key={i} height={74} radius={12} />
          ))}
        </div>
      </div>
    );
  }

  if (slots.length === 0 || toFree === 0) return null;

  const moves = toFree <= 1;
  const prompt = moves
    ? t('libSuperFreeSlot')
    : t(
        pluralKey(
          lang,
          toFree,
          'libSuperFreeSlotsOne',
          'libSuperFreeSlotsFew',
          'libSuperFreeSlotsOther',
        ),
        { count: toFree },
      );

  return (
    <div className="sl-slots" data-ui="superlike-slots">
      <p className="sl-slots__label">{prompt}</p>
      <div className="sl-slots__grid">
        {slots.map((slot) => (
          <SlotCover
            key={slot.urn}
            slot={slot}
            moves={moves}
            busy={busyUrn === slot.urn}
            disabled={busyUrn !== null}
            onPick={onPick}
          />
        ))}
      </div>
    </div>
  );
});
