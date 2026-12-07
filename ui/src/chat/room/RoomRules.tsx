import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { LinkIcon, MessageCircleIcon, SettingsIcon, Switch, TimerIcon } from '../../ui';
import { BackdropEntry } from './BackdropEntry';
import { RoomCover } from './CoverPicker';
import { RoomImagesPolicy } from './RoomImagesPolicy';
import { RoomPopover } from './RoomPopover';

const RoomRulesPanel = memo(function RoomRulesPanel() {
  const t = useT();
  const rules = useSlice('ui.chat_room_rules', (r) => r);
  if (!rules) return null;

  return (
    <div className="ch-rm-rules-panel">
      <div className="ch-rm-rule-row">
        <span className={rules.chatEnabled ? 'ch-bg-accent' : 'ch-rm-muted-ico'}>
          <MessageCircleIcon size={14} />
        </span>
        <span className="ch-rm-rule-label">{t('chRmRulesChat')}</span>
        <Switch
          checked={rules.chatEnabled}
          label={t('chRmRulesChat')}
          onChange={(on) => void rpc('ui.chat_room_set_chat', { on }).catch(() => {})}
        />
      </div>

      {rules.chatEnabled && (
        <>
          <div className="ch-rm-rule-row">
            <span className={rules.links ? 'ch-bg-accent' : 'ch-rm-muted-ico'}>
              <LinkIcon size={14} />
            </span>
            <span className="ch-rm-rule-label">{t('chRmRulesLinks')}</span>
            <Switch
              checked={rules.links}
              label={t('chRmRulesLinks')}
              onChange={(on) => void rpc('ui.chat_room_set_links', { on }).catch(() => {})}
            />
          </div>

          <div className="ch-rm-slow">
            <div className="ch-rm-slow__head">
              <TimerIcon
                size={14}
                className={rules.slowModeS > 0 ? 'ch-bg-accent' : 'ch-rm-muted-ico'}
              />
              <span className="ch-rm-rule-label">{t('chRmRulesSlow')}</span>
            </div>
            <div role="radiogroup" className="ch-rm-slow__group">
              {rules.slowOptions.map((sec) => {
                const on = rules.slowModeS === sec;
                return (
                  <button
                    key={sec}
                    type="button"
                    role="radio"
                    aria-checked={on}
                    onClick={() =>
                      void rpc('ui.chat_room_set_slow', { seconds: sec }).catch(() => {})
                    }
                    className={on ? 'ch-rm-slow__opt is-on' : 'ch-rm-slow__opt'}
                  >
                    {sec === 0 ? t('chRmRulesSlowOff') : t('chRmRulesSeconds', { value: sec })}
                  </button>
                );
              })}
            </div>
          </div>
        </>
      )}

      <RoomImagesPolicy
        policy={rules.roomImages}
        options={rules.imageOptions}
        busy={rules.imagesBusy}
        starState={rules.starState}
      />
      <RoomCover starHost={rules.starHost} />
      <BackdropEntry
        isHost={rules.isHost}
        starHost={rules.starHost}
        presetId={rules.backdropPreset}
        hasImage={rules.backdropHasImage}
        hidden={rules.backdropHidden}
        canReport={rules.backdropCanReport}
        convId={rules.backdropConvId}
      />
    </div>
  );
});

export const RoomRules = memo(function RoomRules() {
  const t = useT();
  const [open, setOpen] = useState(false);
  return (
    <RoomPopover
      open={open}
      onOpenChange={setOpen}
      width={260}
      trigger={
        <button
          type="button"
          data-ui="room-rules"
          title={t('chRmRulesTitle')}
          aria-label={t('chRmRulesTitle')}
          aria-expanded={open}
          onClick={() => setOpen((v) => !v)}
          className="ch-rm-icon-btn"
        >
          <SettingsIcon size={13} />
        </button>
      }
    >
      <RoomRulesPanel />
    </RoomPopover>
  );
});
