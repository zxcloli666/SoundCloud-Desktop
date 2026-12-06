import { memo } from 'react';
import type { VoiceErrorCode, VoiceErrorFix, VoiceGender } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { SearchIcon } from '../../ui';
import { errorMessageKey, fixLabelKey } from '../format';
import { VxAlert, VxSearchX } from '../icons';
import { CloseX, IconTile, IslandAction, IslandText } from './parts';

export const NotFoundView = memo(function NotFoundView({
  heard,
  onFind,
  onClose,
}: {
  heard: string;
  onFind: (query: string) => void;
  onClose: () => void;
}) {
  const t = useT();

  return (
    <>
      <IconTile tone="muted">
        <VxSearchX size={17} />
      </IconTile>
      <IslandText title={t('vxHudNotFound')} sub={t('vxQuote', { text: heard })} />
      <IslandAction primary onClick={() => onFind(heard)}>
        <SearchIcon size={13} />
        {t('vxHudFind')}
      </IslandAction>
      <CloseX onClick={onClose} label={t('close')} />
    </>
  );
});

export const FailedView = memo(function FailedView({
  display,
  onClose,
}: {
  display: string;
  onClose: () => void;
}) {
  const t = useT();

  return (
    <>
      <IconTile tone="muted">
        <VxAlert size={17} />
      </IconTile>
      <IslandText title={display} />
      <CloseX onClick={onClose} label={t('close')} />
    </>
  );
});

export const ErrorView = memo(function ErrorView({
  code,
  gender,
  fix,
  onFix,
  onClose,
}: {
  code: VoiceErrorCode;
  gender: VoiceGender;
  fix: VoiceErrorFix | null;
  onFix: (code: VoiceErrorCode) => void;
  onClose: () => void;
}) {
  const t = useT();

  return (
    <>
      <IconTile tone="bad">
        <VxAlert size={17} />
      </IconTile>
      <IslandText title={t(errorMessageKey(code, gender))} />
      {fix && (
        <IslandAction primary onClick={() => onFix(code)}>
          {fix === 'star' ? 'STAR' : t(fixLabelKey(fix))}
        </IslandAction>
      )}
      <CloseX onClick={onClose} label={t('close')} />
    </>
  );
});
