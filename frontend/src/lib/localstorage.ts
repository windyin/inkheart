const setToken = (token: string) => {
  localStorage.setItem('google_id', token)
}

const getToken = (): String => {
  return localStorage.getItem('google_id') || ''
}

export { setToken, getToken }
