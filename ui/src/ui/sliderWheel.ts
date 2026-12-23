export function bindSliderWheel(
  slider: HTMLElement,
  extra: HTMLElement | null | undefined,
  move: (steps: number) => void,
) {
  function wheel(event: WheelEvent) {
    if (event.ctrlKey || event.metaKey) return;
    const direction = Math.sign(-event.deltaY || event.deltaX);
    if (!direction) return;
    event.preventDefault();
    event.stopPropagation();
    move(direction * (event.shiftKey ? 1 : 5));
  }

  slider.addEventListener('wheel', wheel, { passive: false });
  extra?.addEventListener('wheel', wheel, { passive: false });
  return () => {
    slider.removeEventListener('wheel', wheel);
    extra?.removeEventListener('wheel', wheel);
  };
}
