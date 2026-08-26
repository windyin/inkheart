import { persist, createLocalStorage } from '@macfja/svelte-persistent-store'
import { writable, get } from 'svelte/store'

export interface TabEntry {
  fileId: string
  title: string
}

const openTabs = persist<TabEntry[]>(writable<TabEntry[]>([]), createLocalStorage(), 'readerOpenTabs')

const activeTabId = persist<string | null>(writable<string | null>(null), createLocalStorage(), 'readerActiveTab')

const isOpen = (tabs: TabEntry[], fileId: string): boolean => tabs.some((tab) => tab.fileId === fileId)

export const openOrActivate = (fileId: string, title: string): void => {
  const tabs = get(openTabs)

  if (!isOpen(tabs, fileId)) {
    openTabs.set([...tabs, { fileId, title }])
  }

  activeTabId.set(fileId)
}

export const replaceActive = (fileId: string, title: string): void => {
  const tabs = get(openTabs)

  if (isOpen(tabs, fileId)) {
    activeTabId.set(fileId)
    return
  }

  const activeIndex = tabs.findIndex((tab) => tab.fileId === get(activeTabId))

  if (activeIndex === -1) {
    openTabs.set([...tabs, { fileId, title }])
  } else {
    const next = [...tabs]
    next[activeIndex] = { fileId, title }
    openTabs.set(next)
  }

  activeTabId.set(fileId)
}

export const setActive = (fileId: string): void => {
  if (isOpen(get(openTabs), fileId)) {
    activeTabId.set(fileId)
  }
}

export const closeTab = (fileId: string): void => {
  const tabs = get(openTabs)

  openTabs.set(tabs.filter((tab) => tab.fileId !== fileId))

  if (get(activeTabId) === fileId) {
    activeTabId.set(null)
  }
}

export const updateTabTitle = (fileId: string, title: string): void => {
  const tabs = get(openTabs)
  const index = tabs.findIndex((tab) => tab.fileId === fileId)

  if (index === -1 || tabs[index].title === title) {
    return
  }

  const next = [...tabs]
  next[index] = { ...next[index], title }
  openTabs.set(next)
}

interface EntryTarget {
  fileId: string
  page: number
}

// Pending ?page target from the URL.
const entryTarget = writable<EntryTarget | null>(null)

export const setEntryPage = (fileId: string, page: number): void => {
  entryTarget.set({ fileId, page })
}

export const takeEntryPage = (fileId: string): number | null => {
  const target = get(entryTarget)

  if (target?.fileId !== fileId) {
    return null
  }

  entryTarget.set(null)
  return target.page
}

export { openTabs, activeTabId, entryTarget }
