import { derived, get } from 'svelte/store'
import type { Theme } from '../stores/options'
import { selectedTheme } from '../stores/options'

const initTheme = () => {
  const selected = get(selectedTheme)

  setThemeOverride(selected)

  selectedTheme.subscribe((theme) => {
    setThemeOverride(theme)
  })
}

const setThemeOverride = (theme: Theme) => {
  const root = document.querySelector('html')
  if (theme === 'system') {
    root.classList.remove('light', 'dark')
  } else if (theme === 'dark') {
    root.classList.remove('light')
    root.classList.add('dark')
  } else if (theme === 'light') {
    root.classList.remove('dark')
    root.classList.add('light')
  }
}

const darkSchemeQuery = '(prefers-color-scheme: dark)'

const getSystemTheme = (): 'dark' | 'light' => {
  const systemTheme: Theme = window.matchMedia && window.matchMedia(darkSchemeQuery).matches ? 'dark' : 'light'

  return systemTheme
}

const resolveTheme = (selected: Theme): 'light' | 'dark' => (selected === 'system' ? getSystemTheme() : selected)

const getActiveTheme = (): 'light' | 'dark' => resolveTheme(get(selectedTheme))

// Follows the OS color scheme while the selected theme is 'system'.
const activeTheme = derived<typeof selectedTheme, 'light' | 'dark'>(selectedTheme, (selected, set) => {
  set(resolveTheme(selected))

  if (selected !== 'system' || !window.matchMedia) {
    return
  }

  const query = window.matchMedia(darkSchemeQuery)
  const handleChange = () => set(resolveTheme(selected))

  query.addEventListener('change', handleChange)

  return () => query.removeEventListener('change', handleChange)
})

const updateTheme = (theme: Theme) => {
  const systemTheme = getSystemTheme()

  const themeToSet = theme === systemTheme ? 'system' : theme

  selectedTheme.set(themeToSet)
}

export { initTheme, activeTheme, getActiveTheme, updateTheme }
