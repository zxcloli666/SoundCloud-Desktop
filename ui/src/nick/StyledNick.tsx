import { type CSSProperties, memo } from 'react';
import { useNickCss, useNickStyle } from './useNickStyle';
import './StyledNick.css';

export const StyledNick = memo(function StyledNick({
  userId,
  name,
  fallbackStyle,
  compact = false,
}: {
  userId: string | null | undefined;
  name: string;
  fallbackStyle?: CSSProperties;
  compact?: boolean;
}) {
  const nickStyle = useNickStyle(userId);
  const nickCss = useNickCss(nickStyle, { compact });
  const merged = nickCss ? { ...fallbackStyle, ...nickCss } : fallbackStyle;
  return (
    <span className={nickCss ? 'sc-styled-nick' : undefined} style={merged}>
      {name}
    </span>
  );
});
