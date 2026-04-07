<script lang="ts">
  import type { RareDropEntry } from '$lib/types';

  let { drops = [] }: { drops: RareDropEntry[] } = $props();

  function formatTime(timestamp: string): string {
    try {
      const d = new Date(timestamp);
      return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
    } catch {
      return '';
    }
  }
</script>

<div class="rare-drops card">
  <div class="rare-header">
    <span class="rare-icon">✦</span>
    <span class="rare-title">Rare Drops</span>
    <span class="rare-count">{drops.length}</span>
  </div>

  <div class="rare-list">
    {#if drops.length === 0}
      <div class="rare-empty">No rare drops yet — keep grinding!</div>
    {:else}
      {#each drops.toReversed() as drop}
        <div class="rare-item">
          <span class="rare-item-icon">★</span>
          <span class="rare-item-name">{drop.item_name}</span>
          {#if drop.quantity > 1}
            <span class="rare-item-qty">x{drop.quantity}</span>
          {/if}
          <span class="rare-item-time">{formatTime(drop.timestamp)}</span>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .rare-drops {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    border-color: var(--accent-rare-glow);
  }

  .rare-header {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .rare-icon {
    color: var(--accent-rare);
    font-size: 1rem;
  }

  .rare-title {
    font-size: 0.875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--accent-rare);
    flex: 1;
  }

  .rare-count {
    font-family: var(--font-mono);
    font-size: 0.75rem;
    background: var(--bg-secondary);
    color: var(--accent-rare);
    padding: 2px 8px;
    border-radius: var(--radius-sm);
  }

  .rare-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 200px;
    overflow-y: auto;
  }

  .rare-empty {
    font-size: 0.8rem;
    color: var(--text-muted);
    font-style: italic;
    padding: 8px 0;
  }

  .rare-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    background: var(--bg-secondary);
    border-radius: var(--radius-sm);
    font-size: 0.85rem;
  }

  .rare-item-icon {
    color: var(--accent-rare);
    font-size: 0.7rem;
  }

  .rare-item-name {
    flex: 1;
    color: var(--text-primary);
    font-weight: 500;
  }

  .rare-item-qty {
    font-family: var(--font-mono);
    color: var(--text-secondary);
    font-size: 0.75rem;
  }

  .rare-item-time {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    color: var(--text-muted);
  }
</style>