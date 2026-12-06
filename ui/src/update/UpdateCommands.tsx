import { memo, useState } from 'react';
import { useT } from '../i18n';
import { CheckIcon, CopyIcon } from '../ui';

export const UpdateCommands = memo(function UpdateCommands({ commands }: { commands: string[] }) {
  const t = useT();
  const [copied, setCopied] = useState<string | null>(null);

  const copy = (cmd: string) => {
    void navigator.clipboard
      ?.writeText(cmd)
      .then(() => setCopied(cmd))
      .catch(() => {});
  };

  return (
    <div className="up-cmds">
      {commands.map((command) => (
        <div key={command} className="up-cmd">
          <span className="up-cmd__dollar">$</span>
          <code className="up-cmd__code" title={command}>
            {command}
          </code>
          <button
            type="button"
            onClick={() => copy(command)}
            aria-label={t('upCopyCommand')}
            title={t('upCopyCommand')}
            className="up-cmd__btn"
          >
            {copied === command ? (
              <span style={{ color: 'var(--color-accent)' }}>
                <CheckIcon size={12} />
              </span>
            ) : (
              <CopyIcon size={12} />
            )}
          </button>
        </div>
      ))}
    </div>
  );
});
