const FADE_WIDTH = 20
const HOVER_DELAY = 1000
const FORWARD_SPEED = 25
const RETURN_SPEED = 350

export const hoverScroll = (node: HTMLElement) => {
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)')

  let raf = 0
  let delayTimer = 0
  let appliedMask = ''

  const applyMask = () => {
    const maxScroll = node.scrollWidth - node.clientWidth
    const fadeLeft = node.scrollLeft > 1
    const fadeRight = node.scrollLeft < maxScroll - 1

    let mask = ''

    if (fadeLeft && fadeRight) {
      mask = `linear-gradient(to right, transparent 0, black ${FADE_WIDTH}px, black calc(100% - ${FADE_WIDTH}px), transparent 100%)`
    } else if (fadeRight) {
      mask = `linear-gradient(to right, black calc(100% - ${FADE_WIDTH}px), transparent 100%)`
    } else if (fadeLeft) {
      mask = `linear-gradient(to right, transparent 0, black ${FADE_WIDTH}px)`
    }

    if (mask === appliedMask) {
      return
    }

    appliedMask = mask

    if (mask) {
      node.style.setProperty('-webkit-mask-image', mask)
      node.style.setProperty('mask-image', mask)
    } else {
      node.style.removeProperty('-webkit-mask-image')
      node.style.removeProperty('mask-image')
    }
  }

  const scrollNameTo = (target: number, pxPerSec: number) => {
    cancelAnimationFrame(raf)

    const start = node.scrollLeft
    const distance = Math.abs(target - start)
    let startTime = 0

    const step = (now: number) => {
      if (!startTime) {
        startTime = now
      }

      const travelled = Math.min(pxPerSec * ((now - startTime) / 1000), distance)

      node.scrollLeft = start + Math.sign(target - start) * travelled
      applyMask()

      if (travelled < distance) {
        raf = requestAnimationFrame(step)
      }
    }

    raf = requestAnimationFrame(step)
  }

  const onEnter = () => {
    if (reduced.matches) {
      return
    }

    const maxScroll = node.scrollWidth - node.clientWidth

    if (maxScroll <= 1) {
      return
    }

    delayTimer = window.setTimeout(() => scrollNameTo(maxScroll, FORWARD_SPEED), HOVER_DELAY)
  }

  const onLeave = () => {
    clearTimeout(delayTimer)
    scrollNameTo(0, RETURN_SPEED)
  }

  node.addEventListener('pointerenter', onEnter)
  node.addEventListener('pointerleave', onLeave)

  const resizeObserver = new ResizeObserver(() => applyMask())
  resizeObserver.observe(node)

  applyMask()
  document.fonts.ready.then(() => applyMask())

  return {
    destroy() {
      clearTimeout(delayTimer)
      cancelAnimationFrame(raf)
      node.removeEventListener('pointerenter', onEnter)
      node.removeEventListener('pointerleave', onLeave)
      resizeObserver.disconnect()
    },
  }
}
