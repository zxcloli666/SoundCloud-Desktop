import { useEffect, useRef } from 'react';

type BackHandler = () => boolean;

declare global {
  interface Window {
    __scdBack?: () => boolean;
  }
}

const stack: BackHandler[] = [];
let installed = false;

function installBackBridge() {
  if (installed || typeof window === 'undefined') return;
  installed = true;
  window.__scdBack = () => {
    for (let index = stack.length - 1; index >= 0; index -= 1) {
      if (stack[index]?.()) return true;
    }
    return false;
  };
}

export function pushBackHandler(handler: BackHandler): () => void {
  installBackBridge();
  stack.push(handler);
  return () => {
    const index = stack.lastIndexOf(handler);
    if (index >= 0) stack.splice(index, 1);
  };
}

export function useBackHandler(active: boolean, onBack: () => void) {
  const ref = useRef(onBack);
  useEffect(() => {
    ref.current = onBack;
  }, [onBack]);
  useEffect(() => {
    if (!active) return;
    return pushBackHandler(() => {
      ref.current();
      return true;
    });
  }, [active]);
}
