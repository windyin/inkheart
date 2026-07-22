import type { PDFDocumentProxy } from 'pdfjs-dist'

export interface OutlineNode {
  title: string
  pageNumber: number | null
  dest: unknown
  items: OutlineNode[]
}

export const resolveDestPage = async (pdfDocument: PDFDocumentProxy, dest: unknown): Promise<number | null> => {
  let explicit = dest

  if (typeof dest === 'string') {
    explicit = await pdfDocument.getDestination(dest)
  }

  if (Array.isArray(explicit) && explicit[0]) {
    const index = await pdfDocument.getPageIndex(explicit[0])

    return index + 1
  }

  return null
}

export const enrichOutline = async (pdfDocument: PDFDocumentProxy, items: any[]): Promise<OutlineNode[]> => {
  const result: OutlineNode[] = []

  for (const item of items) {
    let pageNumber: number | null = null

    try {
      pageNumber = await resolveDestPage(pdfDocument, item.dest)
    } catch (e) {
      pageNumber = null
    }

    result.push({
      title: item.title,
      dest: item.dest,
      pageNumber,
      items: await enrichOutline(pdfDocument, item.items || []),
    })
  }

  return result
}
