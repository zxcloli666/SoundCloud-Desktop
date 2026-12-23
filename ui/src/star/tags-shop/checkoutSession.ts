export function checkoutSession() {
  let state: 'closed' | 'idle' | 'busy' = 'closed';
  function close() {
    state = 'closed';
  }
  return {
    open() {
      state = 'idle';
      return close;
    },
    close,
    active: () => state !== 'closed',
    begin() {
      if (state !== 'idle') return false;
      state = 'busy';
      return true;
    },
    finish() {
      if (state === 'busy') state = 'idle';
    },
  };
}
