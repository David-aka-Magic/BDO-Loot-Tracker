<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';

  let {
    visible = false,
    onselect,
    oncancel,
  }: {
    visible: boolean;
    onselect: (region: { x: number; y: number; width: number; height: number }) => void;
    oncancel: () => void;
  } = $props();

  let screenshotSrc = $state('');
  let loading = $state(false);
  let dragging = $state(false);
  let startX = $state(0);
  let startY = $state(0);
  let currentX = $state(0);
  let currentY = $state(0);

  // The actual screen dimensions vs the displayed image dimensions
  let imgElement: HTMLImageElement | null = $state(null);
  let naturalWidth = $state(1920);
  let naturalHeight = $state(1080);

  let selectionRect = $derived(() => {
    const x = Math.min(startX, currentX);
    const y = Math.min(startY, currentY);
    const w = Math.abs(currentX - startX);
    const h = Math.abs(currentY - startY);
    return { x, y, width: w, height: h };
  });

  // Convert displayed coordinates to actual screen coordinates
  function toScreenCoords(rect: { x: number; y: number; width: number; height: number }) {
    if (!imgElement) return rect;
    const displayedW = imgElement.clientWidth;
    const displayedH = imgElement.clientHeight;
    const scaleX = naturalWidth / displayedW;
    const scaleY = naturalHeight / displayedH;
    return {
      x: Math.round(rect.x * scaleX),
      y: Math.round(rect.y * scaleY),
      width: Math.round(rect.width * scaleX),
      height: Math.round(rect.height * scaleY),
    };
  }

  async function takeScreenshot() {
    loading = true;
    try {
      screenshotSrc = await invoke<string>('capture_screenshot');
    } catch (e) {
      console.error('Failed to capture screenshot:', e);
    }
    loading = false;
  }

  function handleMouseDown(e: MouseEvent) {
    if (!imgElement) return;
    const rect = imgElement.getBoundingClientRect();
    startX = e.clientX - rect.left;
    startY = e.clientY - rect.top;
    currentX = startX;
    currentY = startY;
    dragging = true;
  }

  function handleMouseMove(e: MouseEvent) {
    if (!dragging || !imgElement) return;
    const rect = imgElement.getBoundingClientRect();
    currentX = Math.max(0, Math.min(e.clientX - rect.left, rect.width));
    currentY = Math.max(0, Math.min(e.clientY - rect.top, rect.height));
  }

  function handleMouseUp() {
    if (!dragging) return;
    dragging = false;

    const sel = selectionRect();
    if (sel.width > 10 && sel.height > 10) {
      const screenCoords = toScreenCoords(sel);
      onselect(screenCoords);
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      oncancel();
    }
  }

  function onImageLoad(e: Event) {
    const img = e.target as HTMLImageElement;
    naturalWidth = img.naturalWidth;
    naturalHeight = img.naturalHeight;
  }

  $effect(() => {
    if (visible) {
      takeScreenshot();
    } else {
      screenshotSrc = '';
      dragging = false;
    }
  });
</script>

<svelte:window onkeydown={handleKeyDown} />

{#if visible}
  <div class="selector-overlay">
    {#if loading}
      <div class="selector-loading">
        <div class="spinner"></div>
        <span>Capturing screen...</span>
      </div>
    {:else if screenshotSrc}
      <div class="selector-header">
        <span class="selector-hint">Click and drag to select your chat region. Press <kbd>Esc</kbd> to cancel.</span>
      </div>

      <div
        class="selector-canvas"
        onmousedown={handleMouseDown}
        onmousemove={handleMouseMove}
        onmouseup={handleMouseUp}
        role="application"
      >
        <img
          bind:this={imgElement}
          src={screenshotSrc}
          alt="Screenshot"
          class="selector-screenshot"
          draggable="false"
          onload={onImageLoad}
        />

        <!-- Dark overlay with cutout -->
        {#if dragging || (selectionRect().width > 0 && selectionRect().height > 0)}
          {@const rect = selectionRect()}
          <div class="selector-dimmer">
            <!-- top -->
            <div class="dim-region" style="top:0;left:0;right:0;height:{rect.y}px;"></div>
            <!-- bottom -->
            <div class="dim-region" style="top:{rect.y + rect.height}px;left:0;right:0;bottom:0;"></div>
            <!-- left -->
            <div class="dim-region" style="top:{rect.y}px;left:0;width:{rect.x}px;height:{rect.height}px;"></div>
            <!-- right -->
            <div class="dim-region" style="top:{rect.y}px;left:{rect.x + rect.width}px;right:0;height:{rect.height}px;"></div>
          </div>

          <!-- Selection box -->
          <div
            class="selector-box"
            style="left:{rect.x}px;top:{rect.y}px;width:{rect.width}px;height:{rect.height}px;"
          >
            <span class="selector-dimensions mono">
              {toScreenCoords(rect).width} × {toScreenCoords(rect).height}
            </span>
          </div>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .selector-overlay {
    position: fixed;
    inset: 0;
    z-index: 9999;
    background: #000;
    display: flex;
    flex-direction: column;
  }

  .selector-loading {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    color: #e2e8f0;
    font-size: 1rem;
  }

  .spinner {
    width: 32px;
    height: 32px;
    border: 3px solid #333;
    border-top-color: var(--accent-primary, #6366f1);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .selector-header {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    z-index: 10;
    padding: 12px 20px;
    background: rgba(0, 0, 0, 0.8);
    text-align: center;
  }

  .selector-hint {
    color: #e2e8f0;
    font-size: 0.9rem;
  }

  kbd {
    display: inline-block;
    padding: 2px 6px;
    font-size: 0.75rem;
    font-family: var(--font-mono, monospace);
    background: #333;
    border: 1px solid #555;
    border-radius: 3px;
    color: #fff;
  }

  .selector-canvas {
    flex: 1;
    position: relative;
    cursor: crosshair;
    overflow: hidden;
    user-select: none;
  }

  .selector-screenshot {
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
    pointer-events: none;
  }

  .selector-dimmer {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .dim-region {
    position: absolute;
    background: rgba(0, 0, 0, 0.5);
  }

  .selector-box {
    position: absolute;
    border: 2px solid #6366f1;
    box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.5), 0 0 20px rgba(99, 102, 241, 0.4);
    pointer-events: none;
  }

  .selector-dimensions {
    position: absolute;
    bottom: -28px;
    left: 50%;
    transform: translateX(-50%);
    background: rgba(0, 0, 0, 0.8);
    color: #6366f1;
    padding: 2px 8px;
    border-radius: 3px;
    font-size: 0.75rem;
    white-space: nowrap;
  }
</style>