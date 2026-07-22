const MULTIPLICATION_SIGN = `\u00D7`

const formatPrecision = (num: number, precision: number) =>
  (Math.round(num * Math.pow(10, precision)) / Math.pow(10, precision)).toFixed(precision)

const formatBytes = (bytes: number): string => {
  if (bytes < 1024) {
    return `${bytes} B`
  }

  const kb = bytes / 1024

  if (kb < 1024) {
    return `${kb.toFixed(1)} KB`
  }

  return `${(kb / 1024).toFixed(1)} MB`
}

const formatPageSize = (width: number, height: number): string => {
  const inches = (value: number) => (value / 72).toFixed(2)

  return `${inches(width)} ${MULTIPLICATION_SIGN} ${inches(height)} in`
}

export { formatPrecision, formatBytes, formatPageSize }
