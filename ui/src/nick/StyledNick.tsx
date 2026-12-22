import { type CSSProperties, memo } from 'react';
import { useNickCss, useNickStyle } from './useNickStyle';

const CLIP_GUARD_STYLE: CSSProperties = {
  display: 'inline-block',
  padding: '0.08em 0.08em',
  margin: '-0.08em -0.08em',
  WebkitBoxDecorationBreak: 'clone',
  boxDecorationBreak: 'clone',
};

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
  const merged = nickCss ? { ...fallbackStyle, ...CLIP_GUARD_STYLE, ...nickCss } : fallbackStyle;
  return <span style={merged}>{name}</span>;
});
