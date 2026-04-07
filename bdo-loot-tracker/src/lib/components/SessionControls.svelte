<script lang="ts">
  import { themes, currentTheme, type ThemeName } from '$lib/stores/theme';

  let {
    isRunning = false,
    elapsed = 0,
    onstart,
    onstop,
    onreset,
  }: {
    isRunning: boolean;
    elapsed: number;
    onstart: () => void;
    onstop: () => void;
    onreset: () => void;
  } = $props();

  let showSettings = $state(false);

  function formatElapsed(seconds: number): string {
    const h = Math.floor(seconds / 3600);
    const m = Math.floor((seconds % 3600) / 60);
    const s = Math.floor(seconds % 60);
    return `${h.toString().padStart(2, '0')}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
  }

  function setTheme(id: ThemeName) {
    currentTheme.set(id);
  }

  let selectedTheme = $state<ThemeName>('dark-gaming');
  currentTheme.subscribe((v) => (selectedTheme = v));
</script>

<div class="controls">
  <div class="controls-main">
    <div class="timer mono" class:running={isRunning}>
      {formatElapsed(elapsed)}
    </div>

    <div class="controls-buttons">
      {#if !isRunning}
        <button class="btn btn-primary" onclick={onstart}>
          ▶ Start
        </button>
      {:else}
        <button class="btn btn-danger" onclick={onstop}>
          ■ Stop
        </button>
      {/if}

      <button class="btn btn-sm" onclick={onreset}>
        ↺ Reset
      </button>

      <button class="btn btn-sm" onclick={() => (showSettings = !showSettings)}>
        ⚙
      </button>
    </div>
  </div>

  {#if showSettings}
    <div class="settings card">
      <div class="settings-section">
        <span class="settings-label">Theme</span>
        <div class="theme-picker">
          {#each themes as theme}
            <button
              class="theme-btn"
              class:active={selectedTheme === theme.id}
              onclick={() => setTheme(theme.id)}
            >
              {theme.label}
            </button>
          {/each}
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .controls {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .controls-main {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  .timer {
    font-size: 1.75rem;
    font-weight: 600;
    color: var(--text-muted);
    letter-spacing: 0.05em;
    transition: color 0.3s ease;
  }

  .timer.running {
    color: var(--accent-success);
    text-shadow: 0 0 12px var(--accent-success-glow);
  }

  .controls-buttons {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .settings {
    padding: 16px;
    animation: slideDown 0.15s ease;
  }

  .settings-section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .settings-label {
    font-size: 0.75rem;
    font-weight: 500;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .theme-picker {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }

  .theme-btn {
    padding: 6px 12px;
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm);
    background: var(--bg-secondary);
    color: var(--text-secondary);
    font-size: 0.8rem;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .theme-btn:hover {
    border-color: var(--accent-primary);
    color: var(--text-primary);
  }

  .theme-btn.active {
    border-color: var(--accent-primary);
    background: var(--accent-primary);
    color: #fff;
  }

  @keyframes slideDown {
    from {
      opacity: 0;
      transform: translateY(-8px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
</style>