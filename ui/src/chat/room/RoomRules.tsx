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
        <span className={rules.chat_enabled ? 'ch-bg-accent' : 'ch-rm-muted-ico'}>
          <MessageCircleIcon size={14} />
        </span>
        <span className="ch-rm-rule-label">{t('chRmRulesChat')}</span>
        <Switch
          checked={rules.chat_enabled}
          label={t('chRmRulesChat')}
          onChange={(on) => void rpc('ui.chat_room_set_chat', { on }).catch(() => {})}
        />
      </div>

      {rules.chat_enabled && (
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
                className={rules.slow_mode_s > 0 ? 'ch-bg-accent' : 'ch-rm-muted-ico'}
              />
              <span className="ch-rm-rule-label">{t('chRmRulesSlow')}</span>
            </div>
            <div role="radiogroup" className="ch-rm-slow__group">
              {rules.slow_options.map((sec) => {
                const on = rules.slow_mode_s === sec;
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
        policy={rules.room_images}
        options={rules.image_options}
        busy={rules.images_busy}
        starState={rules.star_state}
      />
      <RoomCover starHost={rules.star_host} />
      <BackdropEntry
        isHost={rules.is_host}
        starHost={rules.star_host}
        presetId={rules.backdrop_preset}
        hasImage={rules.backdrop_has_image}
        hidden={rules.backdrop_hidden}
        canReport={rules.backdrop_can_report}
        convId={rules.backdrop_conv_id}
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
