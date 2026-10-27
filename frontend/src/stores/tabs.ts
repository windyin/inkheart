import { persist, createLocalStorage } from '@macfja/svelte-persistent-store'
import { writable, get } from 'svelte/store'

export interface TabEntry {
  fileId: string
  title: string
  preview?: boolean
}

const openTabs = persist<TabEntry[]>(writable<TabEntry[]>([]), createLocalStorage(), 'readerOpenTabs')

const activeTabId = persist<string | null>(writable<string | null>(null), createLocalStorage(), 'readerActiveTab')

const isOpen = (tabs: TabEntry[], fileId: string): boolean => tabs.some((tab) => tab.fileId === fileId)

export const keepTab = (fileId: string): void => {
  const tabs = get(openTabs)
  const index = tabs.findIndex((tab) => tab.fileId === fileId)

  if (index === -1 || !tabs[index].preview) {
    return
  }

  const updated = [...tabs]
  updated[index] = { fileId, title: tabs[index].title }
  openTabs.set(updated)
}

export const openOrActivate = (fileId: string, title: string): void => {
  const tabs = get(openTabs)

  if (isOpen(tabs, fileId)) {
    keepTab(fileId)
  } else {
    const insertAt = tabs[0]?.preview ? 1 : 0
    openTabs.set([...tabs.slice(0, insertAt), { fileId, title }, ...tabs.slice(insertAt)])
  }

  activeTabId.set(fileId)
}

export const openPreview = (fileId: string, title: string): void => {
  const tabs = get(openTabs)

  if (isOpen(tabs, fileId)) {
    activeTabId.set(fileId)
    return
  }

  openTabs.set([{ fileId, title, preview: true }, ...tabs.filter((tab) => !tab.preview)])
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
