interface AppConfig {
  api_base_url: string
}

const config = {
  api_base_url: window.location.origin,
}

export { config }
