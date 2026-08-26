// Focuses the item at `position` among the open popover panel's [data-popover-item] elements.
export const focusPanelItem = (position: number): void => {
  const panel = document.querySelector('.panel[role="menu"]')

  if (!panel) {
    return
  }

  const items = Array.from(panel.querySelectorAll<HTMLElement>('[data-popover-item]'))

  if (items.length === 0) {
    return
  }

  items[Math.min(position, items.length - 1)].focus()
}
