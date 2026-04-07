<script lang="ts">
  import '../app.css';
  import '../themes.css';
  import '$lib/stores/theme';

  let { children } = $props();
</script>

{@render children()}