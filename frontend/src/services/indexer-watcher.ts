import { writable } from 'svelte/store'
import { createGetRequest } from '../lib/create-request'
import { showIndexingFinishedToast } from './indexer-service'

const createIndexerWatcher = () => {
  const { subscribe, set } = writable(false)
  let intervalId: ReturnType<typeof setInterval> | null = null
  let isPolling = false

  const checkIndexer = async (): Promise<boolean> => {
    const res = await fetch(...createGetRequest('/api/indexer/status'))
    const { running } = await res.json()
    return running
  }

  const poll = async (): Promise<void> => {
    if (isPolling) {
      return
    }
    isPolling = true

    try {
      const isRunning = await checkIndexer()
      set(isRunning)

      if (!isRunning) {
        stop()
        showIndexingFinishedToast()
      }
    } catch {
      stop()
      set(false)
    } finally {
      isPolling = false
    }
  }

  const start = async (): Promise<void> => {
    if (intervalId) {
      return
    }

    await poll()
    intervalId = setInterval(poll, 2000)
  }

  const stop = (): void => {
    if (!intervalId) {
      return
    }

    clearInterval(intervalId)
    intervalId = null
  }

  return {
    subscribe,
    start,
    stop,
  }
}

export const IndexerWatcher = createIndexerWatcher()
