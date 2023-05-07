import './theme.css'
import './fonts.css'
import './app.css'
import App from './App.svelte'
import { getMeta } from './utils/meta'

const metaTags = getMeta()

const useAuth = metaTags['inkheart:use-auth'] === '$INK:USEAUTH' ? false : metaTags['inkheart:use-auth'] === 'true'

const app = new App({
  target: document.getElementById('app'),
  props: { useAuth },
})

export default app
