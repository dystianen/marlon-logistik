/** True when the OS asks for reduced motion. */
export function prefersReducedMotion(): boolean {
  return (
    typeof window !== 'undefined' &&
    !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  )
}

/** `ms`, or 0 under reduced motion. */
export function motionMs(ms: number): number {
  return prefersReducedMotion() ? 0 : ms
}

/** Style for the sliding pill behind the active bottom-nav item (`index` -1 = none). */
export function navIndicatorStyle(index: number, count: number): Record<string, string> {
  const style: Record<string, string> = {
    transform: `translateX(${Math.max(index, 0) * 100}%)`,
    width: `${100 / count}%`,
  }
  if (index < 0) style.opacity = '0'
  return style
}
