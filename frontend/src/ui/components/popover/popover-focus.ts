export const focusPanelItem = (position: number): void => {
  const panel = document.querySelector<HTMLElement>('.panel[role="menu"]')

  if (!panel) {
    return
  }

  const items = Array.from(panel.querySelectorAll<HTMLElement>('[data-popover-item]'))

  if (items.length === 0) {
    panel.focus()
    return
  }

  items[Math.min(position, items.length - 1)].focus()
}
