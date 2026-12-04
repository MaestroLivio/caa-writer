<script lang="ts">
  let { enabled, onChange }: { enabled: boolean; onChange: (enabled: boolean) => void } = $props();
</script>

<label>
  <input type="checkbox" checked={enabled} onchange={(event) => onChange(event.currentTarget.checked)} />
  <span>Global Symbols (scelta non sicura, alcuni simboli potrebbero essere inappropriati)</span>
</label>

<style>
  label { display: flex; align-items: start; gap: .45rem; padding: .35rem 0; font-size: .85em; }
  input { flex: none; }
</style>
