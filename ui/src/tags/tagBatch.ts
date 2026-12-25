export function tagBatch(send: (ids: string[]) => void) {
  const pending = new Set<string>();
  function flush() {
    const ids = Array.from(pending);
    pending.clear();
    for (let i = 0; i < ids.length; i += 100) send(ids.slice(i, i + 100));
  }
  return (id: string) => {
    if (!id) return;
    if (!pending.size) setTimeout(flush, 60);
    pending.add(id);
  };
}
