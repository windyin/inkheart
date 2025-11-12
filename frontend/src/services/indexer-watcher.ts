import { writable } from 'svelte/store'
import { createGetRequest } from '../lib/create-request'
import { showIndexerFinishedToast } from './indexer-service'
import { apiUrl } from '../utils/api'

const createIndexerWatcher = () => {
  const { subscribe, set } = writable(false)
  let timeoutId: ReturnType<typeof setTimeout> | null = null
  let isPolling = false

  const checkIndexer = async (): Promise<boolean> => {
    const res = await fetch(...createGetRequest(apiUrl('api/indexer/status')))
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
        showIndexerFinishedToast()
      } else {
        // Schedule next poll if indexer is still running
        timeoutId = setTimeout(poll, 2000)
      }
    } catch {
      stop()
      set(false)
    } finally {
      isPolling = false
    }
  }

  const start = async (): Promise<void> => {
    if (timeoutId) {
      return
    }

    await poll()
    // No need to set timeout here as poll() will set it if needed
  }

  const stop = (): void => {
    if (!timeoutId) {
      return
    }

    clearTimeout(timeoutId)
    timeoutId = null
  }

  return {
    subscribe,
    start,
    stop,
  }
}

export const IndexerWatcher = createIndexerWatcher()
