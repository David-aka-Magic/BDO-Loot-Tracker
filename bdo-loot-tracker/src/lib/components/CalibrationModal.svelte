<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { CaptureRegion } from '$lib/types';
  import RegionSelector from './RegionSelector.svelte';

  let {
    visible = false,
    onclose,
  }: {
    visible: boolean;
    onclose: () => void;
  } = $props();

  let region = $state<CaptureRegion>({ x: 0, y: 700, width: 500, height: 300 });
  let testLines = $state<string[]>([]);
  let testing = $state(false);
  let bdoDetected = $state(false);
  let showSelector = $state(false);

  async function loadRegion() {
    try {
      region = await invoke<CaptureRegion>('get_capture_region');
    } catch (e) {
      console.error('Failed to load region:', e);
    }
  }

  async function saveRegion() {
    try {
      await invoke('set_capture_region', {
        x: region.x,
        y: region.y,
        width: region.width,
        height: region.height,
      });
    } catch (e) {
      console.error('Failed to save region:', e);
    }
  }

  async function testScan() {
    testing = true;
    testLines = [];
    try {
      await saveRegion();
      testLines = await invoke<string[]>('test_scan');
    } catch (e) {
      testLines = [`Error: ${e}`];
    }
    testing = false;
  }

  async function checkBdo() {
    try {
      bdoDetected = await invoke<boolean>('check_bdo_window');
    } catch {
      bdoDetected = false;
    }
  }

  function handleRegionSelected(selected: { x: number; y: number; width: number; height: number }) {
    region = selected;
    showSelector = false;
  }

  $effect(() => {
    if (visible) {
      loadRegion();
      checkBdo();
    }
  });
</script>

{#if visible}
  <div class="modal-overlay" onclick={onclose} role="presentation">
    <div class="modal card" onclick={(e) => e.stopPropagation()} role="dialog">
      <div class="modal-header">
        <h2>Capture Region Calibration</h2>
        <button class="btn btn-sm" onclick={onclose}>✕</button>
      </div>

      <div class="modal-body">
        <div class="bdo-status" class:detected={bdoDetected}>
          {bdoDetected ? '✓ BDO window detected' : '✗ BDO window not found'}
        </div>

        <button class="btn btn-primary select-btn" onclick={() => (showSelector = true)}>
          🖱️ Select Region Visually
        </button>

        <div class="region-inputs">
          <label>
            <span>X</span>
            <input type="number" bind:value={region.x} />
          </label>
          <label>
            <span>Y</span>
            <input type="number" bind:value={region.y} />
          </label>
          <label>
            <span>Width</span>
            <input type="number" bind:value={region.width} />
          </label>
          <label>
            <span>Height</span>
            <input type="number" bind:value={region.height} />
          </label>
        </div>

        <div class="test-section">
          <button class="btn btn-primary" onclick={testScan} disabled={testing}>
            {testing ? 'Scanning...' : '🔍 Test Scan'}
          </button>

          {#if testLines.length > 0}
            <div class="test-output mono">
              {#each testLines as line}
                <div class="test-line">{line}</div>
              {/each}
            </div>
          {/if}
        </div>
      </div>

      <div class="modal-footer">
        <button class="btn" onclick={onclose}>Cancel</button>
        <button class="btn btn-primary" onclick={async () => { await saveRegion(); onclose(); }}>
          Save
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .modal-overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 100;
  }

  .modal {
    width: 480px;
    max-width: 90vw;
    padding: 0;
    overflow: hidden;
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--border-color);
  }

  .modal-header h2 {
    font-size: 1rem;
    font-weight: 600;
  }

  .modal-body {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .bdo-status {
    font-size: 0.85rem;
    color: var(--accent-danger);
    font-weight: 500;
  }

  .bdo-status.detected {
    color: var(--accent-success);
  }

  .region-inputs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .region-inputs label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .region-inputs span {
    font-size: 0.75rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .region-inputs input {
    padding: 8px 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-secondary);
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 0.9rem;
    outline: none;
  }

  .region-inputs input:focus {
    border-color: var(--accent-primary);
  }

  .test-section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .test-output {
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    padding: 10px;
    max-height: 150px;
    overflow-y: auto;
    font-size: 0.75rem;
  }

  .test-line {
    padding: 2px 0;
    color: var(--text-secondary);
    word-break: break-all;
  }

  .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 20px;
    border-top: 1px solid var(--border-color);
  }

  .select-btn {
    width: 100%;
  }
</style>

<RegionSelector
  visible={showSelector}
  onselect={handleRegionSelected}
  oncancel={() => (showSelector = false)}
/>