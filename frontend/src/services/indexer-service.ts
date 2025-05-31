import { toast } from '@zerodevx/svelte-toast'
import { createPostRequest } from '../lib/create-request'
import IndexingFinishedToast from '../ui/toasts/IndexerFinishedToast.svelte'

const startIndexer = async (): Promise<void> => {
  const response = await fetch(...createPostRequest('/api/indexer/start'))

  if (!response.ok) {
    throw new Error(`Failed to start indexer: ${response.statusText}`)
  }
}

const isLibraryPage = () => {
  const path = window.location.pathname
  return path === '/' || path.startsWith('/library')
}

const showIndexingFinishedToast = () => {
  if (isLibraryPage()) {
    toast.push({
      component: {
        src: IndexingFinishedToast,
        // you can pass props here if needed
        props: {},
        sendIdTo: 'toastId', // optional, if you want the toast id
      },
      dismissable: true,
      duration: 5000,
    })
  } else {
    // fallback: simple toast without reload button
    toast.push('Indexing finished.', {
      dismissable: true,
      duration: 3000,
    })
  }
}

export { startIndexer, showIndexingFinishedToast }
