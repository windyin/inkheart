<style>
  .body {
    width: 50rem;
    max-width: 90vw;
    max-height: 80vh;
    background: var(--background);
    border: 2px solid var(--card-color);
    display: flex;
    flex-direction: column;

    box-sizing: border-box;
  }

  .header {
    padding: 1.5rem 2rem;
    border-bottom: 2px solid var(--card-color);
    display: flex;
    justify-content: space-between;
  }

  h2 {
    margin: 0;
    font-size: var(--font-lg);
    font-weight: var(--weight-body);
    color: var(--text-color-default);
  }

  .close-button {
    all: unset;
    cursor: pointer;
    color: var(--text-color-light);
    font-size: var(--font-2xl);
  }

  .close-button:hover {
    color: var(--text-color-default);
  }

  .content {
    padding: 2rem;
    overflow-y: auto;
    flex: 1;
    text-align: left;
  }

  h3 {
    margin: 0 0 0.75rem 0;
    font-size: var(--font-base);
    font-weight: var(--weight-body);
    color: var(--text-color-default);
  }

  p {
    margin: 0 0 1rem 0;
    color: var(--text-color-default);
    font-size: var(--font-sm);
    line-height: 1.5;
  }

  p:last-child {
    margin-bottom: 0;
  }

  ul {
    margin: 0 0 1rem 0;
    padding-left: 1.5rem;
    color: var(--text-color-default);
    font-size: var(--font-sm);
    line-height: 1.5;
  }

  li {
    margin-bottom: 0.5rem;
  }

  .section {
    margin-bottom: 1.5rem;
  }

  .section:last-child {
    margin-bottom: 0;
  }

  @media (max-width: 768px) {
    .body {
      width: 90vw;
      max-height: 85vh;
    }

    .header,
    .content {
      padding: 1.5rem;
    }
  }
</style>

<script lang="ts">
  import Modal from '../modal/Modal.svelte'

  export let open = false

  const handleClose = () => {
    open = false
  }
</script>

<Modal bind:open="{open}">
  <div class="body">
    <div class="header">
      <h2>Privacy & Telemetry</h2>
      <button class="close-button" on:click="{handleClose}" aria-label="Close">×</button>
    </div>

    <div class="content">
      <p>Inkheart sends anonymous usage statistics to count active installations and guide development priorities.</p>

      <div class="section">
        <h3>What is collected</h3>
        <ul>
          <li>Server ping when the index page is loaded</li>
          <li>Version number (e.g., "1.0.5")</li>
          <li>Library size bucket (e.g., "100-500 PDFs" - not exact count)</li>
          <li>Country-level location (derived from server IP; IP itself is not stored)</li>
          <li>CPU architecture (e.g., x86_64, arm64)</li>
        </ul>
      </div>

      <div class="section">
        <h3>What is NOT collected</h3>
        <ul>
          <li>Individual user pageviews or navigation</li>
          <li>File names, paths, or PDF contents</li>
          <li>User behavior or interaction tracking</li>
          <li>Any personally identifying information</li>
        </ul>
      </div>

      <div class="section">
        <h3>Technical note</h3>
        <p>
          Events are labeled as "pageview" for data visualization, but represent instance activity - not actual user
          browsing data.
        </p>
      </div>

      <div class="section">
        <p>Telemetry preferences can be changed at any time in Settings.</p>
      </div>
    </div>
  </div>
</Modal>
