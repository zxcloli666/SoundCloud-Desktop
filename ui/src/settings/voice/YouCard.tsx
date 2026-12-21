import { memo, type ReactNode, useEffect, useId, useRef, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  VoiceAddress,
  VoiceGender,
  VoiceRelationRole,
  VoiceYouSettingsUiView,
} from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { CloseIcon, MessageCircleIcon, UserIcon, UsersIcon } from '../../ui';
import { SettingsButton, SettingsCard } from '../primitives';
import { VoiceBlock, VoicePill } from './Block';
import { MemoryBlock } from './MemoryBlock';
import {
  AtSignIcon,
  ConciergeBellIcon,
  DramaIcon,
  GraduationCapIcon,
  HandHelpingIcon,
  HandIcon,
  HeartHandshakeIcon,
  PenLineIcon,
} from './voiceIcons';

const GENDERS: ReadonlyArray<VoiceGender> = ['male', 'female'];
const FORMS: ReadonlyArray<VoiceAddress> = ['informal', 'formal'];

const ROLES: ReadonlyArray<{ id: VoiceRelationRole; icon: ReactNode }> = [
  { id: 'friend', icon: <HeartHandshakeIcon size={16} /> },
  { id: 'assistant', icon: <HandHelpingIcon size={16} /> },
  { id: 'butler', icon: <ConciergeBellIcon size={16} /> },
  { id: 'mentor', icon: <GraduationCapIcon size={16} /> },
  { id: 'own', icon: <PenLineIcon size={16} /> },
];

function roleLabelKey(role: VoiceRelationRole, gender: VoiceGender): MessageKey {
  switch (role) {
    case 'friend':
      return gender === 'male' ? 'vsYouRoleFriendMale' : 'vsYouRoleFriend';
    case 'assistant':
      return gender === 'male' ? 'vsYouRoleAssistantMale' : 'vsYouRoleAssistant';
    case 'butler':
      return 'vsYouRoleButler';
    case 'mentor':
      return gender === 'male' ? 'vsYouRoleMentorMale' : 'vsYouRoleMentor';
    case 'own':
      return 'vsYouRoleOwn';
  }
}

const LineField = memo(function LineField({
  value,
  max,
  label,
  icon,
  counted = false,
  autoFocus = false,
  onCommit,
}: {
  value: string;
  max: number;
  label: string;
  icon: ReactNode;
  counted?: boolean;
  autoFocus?: boolean;
  onCommit: (next: string) => void;
}) {
  const t = useT();
  const [draft, setDraft] = useState(value);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    setDraft(value);
  }, [value]);

  useEffect(() => {
    if (autoFocus) inputRef.current?.focus();
  }, [autoFocus]);

  const commit = (text: string) => {
    const clean = text.trim();
    setDraft(clean);
    if (clean !== value) onCommit(clean);
  };

  const count = draft.length;
  const tone = count >= max ? 'warn' : count > 0 ? 'accent' : 'muted';

  return (
    <div className="vs-line">
      <span style={{ display: 'flex', flexShrink: 0, color: 'rgb(var(--ink) / 0.34)' }}>
        {icon}
      </span>
      <input
        ref={inputRef}
        value={draft}
        maxLength={max}
        spellCheck={false}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={() => commit(draft)}
        onKeyDown={(e) => {
          if (e.key === 'Enter') e.currentTarget.blur();
        }}
        placeholder={label}
        aria-label={label}
        className="vs-line__input"
      />
      {counted && (
        <VoicePill tone={tone}>
          <span style={{ fontFamily: 'var(--font-mono)', fontVariantNumeric: 'tabular-nums' }}>
            {count}/{max}
          </span>
        </VoicePill>
      )}
      {draft && (
        <button
          type="button"
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => commit('')}
          aria-label={t('vsYouClear')}
          title={t('vsYouClear')}
          className="vs-line__clear"
        >
          <CloseIcon size={12} />
        </button>
      )}
    </div>
  );
});

const AddressPicker = memo(function AddressPicker({ you }: { you: VoiceYouSettingsUiView }) {
  const t = useT();
  const hintId = useId();
  const impliedHint = t('vsYouFormImplied');

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div style={{ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: 10 }}>
        <div role="group" aria-label={t('vsYouGenderLabel')} style={{ display: 'flex', gap: 6 }}>
          {GENDERS.map((g) => {
            const on = you.listener_gender === g;
            return (
              <button
                key={g}
                type="button"
                aria-pressed={on}
                data-look={on ? 'on' : 'off'}
                className="vs-choice-chip"
                onClick={() =>
                  void rpc('voice.patch', {
                    listener: { gender: on ? null : g },
                  }).catch(() => {})
                }
              >
                {t(g === 'male' ? 'vsYouGenderMale' : 'vsYouGenderFemale')}
              </button>
            );
          })}
        </div>

        <span aria-hidden="true" style={{ width: 1, height: 20, background: 'var(--set-rule)' }} />

        <div role="group" aria-label={t('vsYouFormLabel')} style={{ display: 'flex', gap: 6 }}>
          {FORMS.map((form) => {
            const on = you.listener_address === form;
            const implied = !on && you.listener_address === null && you.implied_address === form;
            const look = on ? 'on' : implied ? 'implied' : 'off';
            return (
              <button
                key={form}
                type="button"
                aria-pressed={on}
                aria-describedby={implied ? hintId : undefined}
                title={implied ? impliedHint : undefined}
                data-look={look}
                className="vs-choice-chip"
                onClick={() =>
                  void rpc('voice.patch', {
                    listener: { address: on ? null : form },
                  }).catch(() => {})
                }
              >
                {t(form === 'informal' ? 'vsYouFormInformal' : 'vsYouFormFormal')}
              </button>
            );
          })}
          <span id={hintId} hidden>
            {impliedHint}
          </span>
        </div>
      </div>

      <div style={{ maxWidth: 340 }}>
        <LineField
          value={you.listener_name}
          max={you.name_max}
          label={t('vsYouName')}
          icon={<AtSignIcon size={13} />}
          onCommit={(name) => void rpc('voice.patch', { listener: { name } }).catch(() => {})}
        />
      </div>
    </div>
  );
});

const RolePicker = memo(function RolePicker({ you }: { you: VoiceYouSettingsUiView }) {
  const t = useT();
  const [pickedOwn, setPickedOwn] = useState(false);

  const toggle = (role: VoiceRelationRole) => {
    const next = you.role === role ? null : role;
    setPickedOwn(next === 'own');
    void rpc('voice.patch', { relation: { role: next } }).catch(() => {});
  };

  return (
    <div>
      <div role="group" aria-label={t('vsYouRole')} className="vs-roles">
        {ROLES.map((item) => {
          const on = you.role === item.id;
          return (
            <button
              key={item.id}
              type="button"
              data-ui="voice-role"
              data-on={on ? 'true' : 'false'}
              aria-pressed={on}
              className="vs-role"
              onClick={() => toggle(item.id)}
            >
              <span className="vs-role__icon">{item.icon}</span>
              <span className="vs-role__name">{t(roleLabelKey(item.id, you.voice_gender))}</span>
            </button>
          );
        })}
      </div>

      {you.role === 'own' && (
        <div style={{ marginTop: 10 }}>
          <LineField
            value={you.own}
            max={you.own_max}
            label={t('vsYouOwn')}
            icon={<PenLineIcon size={13} />}
            counted
            autoFocus={pickedOwn}
            onCommit={(own) => void rpc('voice.patch', { relation: { own } }).catch(() => {})}
          />
        </div>
      )}
    </div>
  );
});

export const YouCard = memo(function YouCard() {
  const t = useT();
  const you = useSlice('ui.voice_settings_you', (y) => y);
  if (!you) return null;

  const action = !you.llm ? (
    <SettingsButton
      icon={<MessageCircleIcon size={13} />}
      label={t('vsYouChatOn')}
      onClick={() => void rpc('voice.patch', { llm: true }).catch(() => {})}
    />
  ) : you.can_talk ? (
    <SettingsButton
      disabled={you.say_hi_busy}
      icon={<HandIcon size={13} />}
      label={t('vsYouTry')}
      onClick={() => void rpc('voice.text', { text: t('vsYouHello') }).catch(() => {})}
    />
  ) : undefined;

  return (
    <SettingsCard title={t('vsYouTitle')} icon={<UsersIcon size={17} />} action={action}>
      <fieldset disabled={!you.llm} className="vs-fieldset">
        <VoiceBlock mark="settings-row" icon={<UserIcon size={14} />} title={t('vsYouAddress')}>
          <AddressPicker you={you} />
        </VoiceBlock>
        <VoiceBlock mark="settings-row" icon={<DramaIcon size={14} />} title={t('vsYouRole')}>
          <RolePicker you={you} />
        </VoiceBlock>
        <MemoryBlock />
      </fieldset>
    </SettingsCard>
  );
});
