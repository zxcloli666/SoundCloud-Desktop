import { useCallback, useEffect, useState } from 'react';
import { rpc } from '../../core';

type PendingLike = { urn: string; on: boolean };

export function useLikeToggle(urn: string | null | undefined, liked: boolean) {
  const [pending, setPending] = useState<PendingLike | null>(null);
  const active = pending && pending.urn === urn ? pending.on : liked;

  useEffect(() => {
    if (pending && pending.urn === urn && pending.on === liked) {
      setPending(null);
    }
  }, [liked, pending, urn]);

  const toggle = useCallback(() => {
    if (!urn) return;
    const on = !active;
    setPending({ urn, on });
    void rpc('ui.like_track', { urn, on })
      .then((ok) => {
        if (ok) return;
        setPending((current) =>
          current && current.urn === urn && current.on === on ? null : current,
        );
      })
      .catch(() => {
        setPending((current) =>
          current && current.urn === urn && current.on === on ? null : current,
        );
      });
  }, [active, urn]);

  return { liked: active, toggle };
}
