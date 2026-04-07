<script lang="ts">
  let { items = {} }: { items: Record<string, number> } = $props();

  let sortedItems = $derived(
    Object.entries(items)
      .sort(([, a], [, b]) => b - a)
  );
</script>

<div class="trash-breakdown card">
  <div class="trash-header">
    <span class="trash-title">Trash Loot Breakdown</span>
  </div>

  <div class="trash-list">
    {#if sortedItems.length === 0}
      <div class="trash-empty">No trash loot recorded yet.</div>
    {:else}
      {#each sortedItems as [name, count]}
        <div class="trash-item">
          <span class="trash-item-name">{name}</span>
          <span class="trash-item-count mono">{count.toLocaleString()}</span>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .trash-breakdown {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .trash-header {
    display: flex;
    align-items: center;
  }

  .trash-title {
    font-size: 0.875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-secondary);
  }

  .trash-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-height: 200px;
    overflow-y: auto;
  }

  .trash-empty {
    font-size: 0.8rem;
    color: var(--text-muted);
    font-style: italic;
    padding: 8px 0;
  }

  .trash-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 6px 8px;
    background: var(--bg-secondary);
    border-radius: var(--radius-sm);
    font-size: 0.85rem;
  }

  .trash-item-name {
    color: var(--text-primary);
  }

  .trash-item-count {
    color: var(--accent-primary);
    font-size: 0.85rem;
    font-weight: 500;
  }
</style>