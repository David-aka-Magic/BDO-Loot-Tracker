<script lang="ts">
  let {
    label,
    value,
    subvalue = '',
    accent = 'primary',
  }: {
    label: string;
    value: string;
    subvalue?: string;
    accent?: 'primary' | 'success' | 'warning' | 'rare';
  } = $props();
</script>

<div class="stat-card card" class:glow-primary={accent === 'primary'} class:glow-success={accent === 'success'} class:glow-rare={accent === 'rare'}>
  <span class="stat-label">{label}</span>
  <span class="stat-value mono" data-accent={accent}>{value}</span>
  {#if subvalue}
    <span class="stat-sub">{subvalue}</span>
  {/if}
</div>

<style>
  .stat-card {
    padding: 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .stat-label {
    font-size: 0.75rem;
    font-weight: 500;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .stat-value {
    font-size: 1.5rem;
    font-weight: 600;
    line-height: 1.2;
  }

  .stat-value[data-accent="primary"] {
    color: var(--accent-primary);
  }
  .stat-value[data-accent="success"] {
    color: var(--accent-success);
  }
  .stat-value[data-accent="warning"] {
    color: var(--accent-warning);
  }
  .stat-value[data-accent="rare"] {
    color: var(--accent-rare);
  }

  .stat-sub {
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .glow-primary {
    border-color: var(--border-glow);
  }

  .glow-success {
    border-color: var(--accent-success-glow);
  }

  .glow-rare {
    border-color: var(--accent-rare-glow);
  }
</style>