<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import type { GrindSpot } from '$lib/types';

  let spots = $state<GrindSpot[]>([]);
  let activeSpotId = $state<string>('');
  let silverPerTrash = $state<number>(0);

  async function loadSpots() {
    try {
      spots = await invoke<GrindSpot[]>('get_grind_spots');
      const active = await invoke<GrindSpot | null>('get_active_spot');
      if (active) {
        activeSpotId = active.id;
        silverPerTrash = active.silver_per_trash;
      }
    } catch (e) {
      console.error('Failed to load grind spots:', e);
    }
  }

  async function selectSpot(id: string) {
    try {
      await invoke('set_grind_spot', { spotId: id });
      activeSpotId = id;
      const spot = spots.find(s => s.id === id);
      silverPerTrash = spot?.silver_per_trash ?? 0;
    } catch (e) {
      console.error('Failed to set grind spot:', e);
    }
  }

  onMount(loadSpots);
</script>

<div class="spot-picker">
  <label class="spot-label">Grind Spot</label>
  <select
    class="spot-select"
    value={activeSpotId}
    onchange={(e) => selectSpot((e.target as HTMLSelectElement).value)}
  >
    <option value="">— Select spot —</option>
    {#each spots as spot}
      <option value={spot.id}>
        {spot.name} ({spot.region})
      </option>
    {/each}
  </select>

  {#if silverPerTrash > 0}
    <span class="spot-info mono">{silverPerTrash.toLocaleString()} silver/trash</span>
  {/if}
</div>

<style>
  .spot-picker {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .spot-label {
    font-size: 0.75rem;
    font-weight: 500;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
    white-space: nowrap;
  }

  .spot-select {
    flex: 1;
    padding: 6px 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-card);
    color: var(--text-primary);
    font-family: var(--font-sans);
    font-size: 0.85rem;
    outline: none;
    cursor: pointer;
  }

  .spot-select:focus {
    border-color: var(--accent-primary);
  }

  .spot-select option {
    background: var(--bg-secondary);
    color: var(--text-primary);
  }

  .spot-info {
    font-size: 0.7rem;
    color: var(--accent-success);
    white-space: nowrap;
  }
</style>