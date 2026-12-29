<script lang="ts">
  import type { UniversalElementSelection, StyleReview } from "../types";

  let { selection, preview }: {
    selection: UniversalElementSelection;
    preview: (ids: string[], background?: string) => Promise<StyleReview>;
  } = $props();

  const eligible = $derived(selection.styleTargets.filter(item => !item.reason));
  let excluded = $state<string[]>([]);
  let mode = $state("palette");
  let background = $state("#ffdd88");
  let draft = $state<StyleReview | null>(null);
  let pending = $state(false);
  let error = $state("");
  const ids = $derived(eligible.filter(item => !excluded.includes(item.id)).map(item => item.id));
  const signature = $derived(JSON.stringify([ids, mode, background]));
  let reviewed = $state("");

  async function review() {
    pending = true;
    error = "";
    draft = null;
    reviewed = signature;
    try {
      draft = await preview(ids, mode === "background" ? background : undefined);
    } catch (e) {
      error = String(e);
    } finally {
      pending = false;
    }
  }

  async function commit() {
    if (!draft || reviewed !== signature || pending) return;
    pending = true;
    error = "";
    try {
      await draft.apply();
    } catch (e) {
      error = String(e);
    } finally {
      draft = null;
      pending = false;
    }
  }
</script>

<details>
  <summary>Estendi colori e bordi</summary>
  <fieldset disabled={pending}>
    <legend>Elementi dello stesso tipo nella pagina</legend>
    <div class="targets">
      {#each selection.styleTargets as item (item.id)}
        <label>
          <input type="checkbox" disabled={!!item.reason}
            checked={!item.reason && !excluded.includes(item.id)}
            onchange={(e) => excluded = e.currentTarget.checked
              ? excluded.filter(id => id !== item.id) : [...excluded, item.id]} />
          <span>{item.label} · {item.id}{item.reason ? " · " + item.reason : ""}</span>
        </label>
      {/each}
    </div>
    <div class="choices">
      <button onclick={() => excluded = []}>Tutti</button>
      <button onclick={() => excluded = eligible.map(item => item.id)}>Nessuno</button>
    </div>
    <label>Stile
      <select bind:value={mode}>
        <option value="palette">Colori e bordi della selezione</option>
        <option value="background">Solo sfondo</option>
      </select>
    </label>
    {#if mode === "background"}
      <label><input type="color" bind:value={background} /> {background}</label>
    {/if}
    <button class="primary" disabled={!ids.length || ids.length > 500} onclick={review}>
      Anteprima · {ids.length} di {eligible.length}
    </button>
    {#if ids.length > 500}<p>Seleziona al massimo 500 elementi.</p>{/if}
  </fieldset>
  {#if pending}<p role="status">Elaborazione in corso…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if draft && reviewed === signature}
    {#each [["Prima", draft.before_svg], ["Dopo", draft.svg]] as pair}
      <figure>
        <figcaption>{pair[0]}</figcaption>
        <img alt={pair[0] + " della modifica"} src={"data:image/svg+xml;charset=utf-8," + encodeURIComponent(pair[1])} />
      </figure>
    {/each}
    {#if draft.changes.length}
      <p role="status">Modifiche a {draft.changes.map(item => item.id).join(", ")}. Puoi annullarle insieme.</p>
      <button class="primary" disabled={pending} onclick={commit}>Applica nell’editor</button>
    {:else}
      <p role="status">Lo stile coincide già. Nessuna modifica.</p>
    {/if}
  {/if}
</details>

<style>
  details { margin: 10px 0; padding: 10px; border: 1px solid #8c9cae; border-radius: 10px; }
  summary { cursor: pointer; font-weight: 600; }
  fieldset { margin: 10px 0 0; padding: 0; border: 0; min-width: 0; }
  .targets { max-height: 12rem; overflow-y: auto; margin: 6px 0; }
  label, .choices { display: flex; align-items: center; gap: 6px; min-height: 34px; flex-wrap: wrap; }
  .targets label { flex-wrap: nowrap; border-bottom: 1px solid #8997aa55; }
  span, p { overflow-wrap: anywhere; min-width: 0; }
  select, button { max-width: 100%; min-height: 34px; border-radius: 6px; }
  button { cursor: pointer; }
  .primary { width: 100%; margin-top: 8px; background: #135b63; color: white; border: 0; }
  button:disabled { opacity: .6; cursor: default; }
  figure { margin: 8px 0; }
  img { width: 100%; display: block; background: white; }
</style>
