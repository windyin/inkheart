import { globalHistory } from 'svelte-navigator'
import { routeUrl } from '../utils/path'

const isFirstEntry = (): boolean => globalHistory.location._key === 'initial'

const navigateBack = () => {
  if (isFirstEntry()) {
    globalHistory.navigate(routeUrl('/'), { replace: true })
  } else {
    globalHistory.navigate(-1)
  }
}

export { isFirstEntry, navigateBack }
