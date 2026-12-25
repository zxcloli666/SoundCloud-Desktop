export function latestRequest() {
  let generation = 0;
  return {
    start() {
      const id = ++generation;
      return () => id === generation;
    },
    invalidate() {
      generation++;
    },
  };
}
