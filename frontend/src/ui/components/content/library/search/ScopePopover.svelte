<script lang="ts">
  import Icon from '@iconify/svelte'
  import OptionRow from '../../../popover/OptionRow.svelte'
  import { searchScope, setFolderScope, setGlobalScope } from '../../../../../stores/search-scope'

  export let currentFolderId: string | null = null
  export let currentFolderName: string = ''
  export let close: () => void = () => {}

  const selectFolder = () => {
    if (currentFolderId && currentFolderName) {
      setFolderScope(currentFolderId, currentFolderName)
      close()
    }
  }

  const selectGlobal = () => {
    setGlobalScope()
    close()
  }

  $: isFolderActive = $searchScope.type === 'folder'
  $: isGlobalActive = $searchScope.type === 'global'
</script>

{#if currentFolderId && currentFolderName}
  <OptionRow selected="{isFolderActive}" check="{true}" onSelect="{selectFolder}">
    <span slot="leading"><Icon icon="carbon:folder" /></span>
    {currentFolderName}
  </OptionRow>
{/if}

<OptionRow selected="{isGlobalActive}" check="{true}" onSelect="{selectGlobal}">
  <span slot="leading"><Icon icon="mdi:collection" /></span>
  All files
</OptionRow>
