<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import type { SessionStats } from '$lib/types';
  import StatCard from '$lib/components/StatCard.svelte';
  import RareDropList from '$lib/components/RareDropList.svelte';
  import TrashBreakdown from '$lib/components/TrashBreakdown.svelte';
  import SessionControls from '$lib/components/SessionControls.svelte';
  import CalibrationModal from '$lib/components/CalibrationModal.svelte';
  import GrindSpotPicker from '$lib/components/GrindSpotPicker.svelte';

  let stats = $state<SessionStats>({
    total_trash: 0,
    total_silver: 0,
    rare_drops: [],
    trash_items: {},
    start_time: null,
    elapsed_seconds: 0,
  });

  let isRunning = $state(false);
  let showCalibration = $state(false);

  let trashPerHour = $derived(
    stats.elapsed_seconds > 0
      ? Math.round(stats.total_trash / (stats.elapsed_seconds / 3600))
      : 0
  );

  let silverPerHour = $derived(
    stats.elapsed_seconds > 0
      ? Math.round(stats.total_silver / (stats.elapsed_seconds / 3600))
      : 0
  );

  function formatSilver(amount: number): string {
    if (amount >= 1_000_000_000) return (amount / 1_000_000_000).toFixed(2) + 'B';
    if (amount >= 1_000_000) return (amount / 1_000_000).toFixed(1) + 'M';
    if (amount >= 1_000) return (amount / 1_000).toFixed(1) + 'K';
    return amount.toLocaleString();
  }

  async function startSession() {
    try {
      await invoke('start_session');
      isRunning = true;
    } catch (e) {
      console.error('Failed to start session:', e);
    }
  }

  async function stopSession() {
    try {
      await invoke('stop_session');
      isRunning = false;
    } catch (e) {
      console.error('Failed to stop session:', e);
    }
  }

  async function resetSession() {
    try {
      await invoke('reset_session');
      stats = {
        total_trash: 0,
        total_silver: 0,
        rare_drops: [],
        trash_items: {},
        start_time: null,
        elapsed_seconds: 0,
      };
    } catch (e) {
      console.error('Failed to reset session:', e);
    }
  }

  onMount(() => {
    const unlisten = listen<SessionStats>('stats-update', (event) => {
      stats = event.payload;
    });

    const interval = setInterval(async () => {
      if (isRunning) {
        try {
          stats = await invoke<SessionStats>('get_stats');
        } catch {
          // ignore polling errors
        }
      }
    }, 1000);

    return () => {
      unlisten.then((fn) => fn());
      clearInterval(interval);
    };
  });
</script>

<main>
  <header>
    <div class="header-left">
      <h1>BDO Grind Tracker</h1>
    </div>
    <div class="header-right">
      <button class="btn btn-sm" onclick={() => (showCalibration = true)}>
        📐 Calibrate
      </button>
    </div>
  </header>

  <section class="spot-section">
    <GrindSpotPicker />
  </section>

  <section class="controls-section">
    <SessionControls
      {isRunning}
      elapsed={stats.elapsed_seconds}
      onstart={startSession}
      onstop={stopSession}
      onreset={resetSession}
    />
  </section>

  <section class="stats-grid">
    <StatCard
      label="Trash Loot"
      value={stats.total_trash.toLocaleString()}
      subvalue="{trashPerHour.toLocaleString()}/hr"
      accent="primary"
    />
    <StatCard
      label="Silver"
      value={formatSilver(stats.total_silver)}
      subvalue="{formatSilver(silverPerHour)}/hr"
      accent="success"
    />
    <StatCard
      label="Rare Drops"
      value={stats.rare_drops.length.toString()}
      accent="rare"
    />
  </section>

  <section class="details-grid">
    <RareDropList drops={stats.rare_drops} />
    <TrashBreakdown items={stats.trash_items} />
  </section>
</main>

<CalibrationModal
  visible={showCalibration}
  onclose={() => (showCalibration = false)}
/>

<style>
  main {
    height: 100vh;
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 20px 24px;
    overflow-y: auto;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h1 {
    font-size: 1.25rem;
    font-weight: 700;
    letter-spacing: -0.01em;
    background: linear-gradient(135deg, var(--accent-primary), var(--accent-secondary));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .controls-section {
    padding-bottom: 4px;
    border-bottom: 1px solid var(--border-color);
  }

  .spot-section {
    padding-bottom: 8px;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
  }

  .details-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
    flex: 1;
    min-height: 0;
  }

  @media (max-width: 640px) {
    .stats-grid {
      grid-template-columns: 1fr;
    }
    .details-grid {
      grid-template-columns: 1fr;
    }
  }
</style>