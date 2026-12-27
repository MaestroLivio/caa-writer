<script lang="ts">
  interface Props {
    offerHorizon: boolean;
    offerPiper: boolean;
    onStart: (ids: string[]) => void;
  }

  let { onStart, offerHorizon, offerPiper }: Props = $props();

  type OptionalPackage = {
    id: string;
    name: string;
    note: string;
    size: string;
  };

  const optionalPackages: OptionalPackage[] = [
    {
      id: "symbols:arasaac",
      name: "Pittogrammi ARASAAC — catalogo completo",
      note: "Tutte le immagini del catalogo italiano ARASAAC, non solo le parole del lessico. Restano nella cartella dati dell'utente.",
      size: "circa 14.000 immagini",
    },
    {
      id: "semantic",
      name: "Motore semantico Horizon",
      note: "Analizza la frase per scegliere fra i pittogrammi già proposti. È il modello Horizon Large (568 milioni di parametri): il download è di circa 1,5 GB e la prima analisi può richiedere qualche secondo. Senza questo modello il programma usa le sole regole deterministiche e lo dichiara.",
      size: "circa 1,5 GB",
    },
    {
      id: "voice",
      name: "Voce neurale italiana",
      note: "Lettura offline con Piper, attiva subito. In assenza della voce, la sintesi usa la voce di sistema.",
      size: "circa 60 MB",
    },
  ];

  const available = $derived(optionalPackages.filter(item =>
    item.id === "semantic" ? offerHorizon : item.id === "voice" ? offerPiper : true));
  let selected = $state<string[]>(["symbols:arasaac"]);

  function toggle(id: string) {
    selected = selected.includes(id)
      ? selected.filter((entry) => entry !== id)
      : [...selected, id];
  }
</script>

<div class="firstrun" role="dialog" aria-modal="true" aria-labelledby="firstrun-title">
  <div class="firstrun__card">
    <header class="firstrun__head">
      <div>
        <h1 id="firstrun-title">Installazione dei componenti</h1>
        <p>
          Scegli i componenti da scaricare per l'uso offline. Puoi anche aprire subito l'editor.
          {#if !offerHorizon}Questa versione usa le regole locali. Horizon richiede il motore ONNX.{/if}
        </p>
      </div>
    </header>

    <fieldset class="firstrun__list">
      <legend class="sr-only">Pacchetti disponibili</legend>
      {#each available as item (item.id)}
        <label class="firstrun__item" class:firstrun__item--on={selected.includes(item.id)}>
          <input
            type="checkbox"
            checked={selected.includes(item.id)}
            onchange={() => toggle(item.id)}
          />
          <span class="firstrun__text">
            <strong>{item.name}</strong>
            <span>{item.note}</span>
            <span class="firstrun__size">
              {item.size}
            </span>
          </span>
        </label>
      {/each}
    </fieldset>

    <p class="firstrun__hint">
      Per scaricare i pacchetti usa una connessione stabile e lascia aperta l'app.
    </p>

    <footer class="firstrun__actions">
      <button class="btn" onclick={() => onStart([])}>Continua offline</button>
      <button class="btn btn--solid" disabled={!selected.length} onclick={() => onStart(selected)}>
        Scarica selezionati
      </button>
    </footer>
  </div>
</div>

<style>
  .firstrun {
    position: fixed;
    inset: 0;
    z-index: 200;
    display: grid;
    place-items: center;
    padding: 16px;
    background: rgba(15, 23, 42, 0.5);
    overflow: auto;
  }
  .firstrun__card {
    width: min(720px, 100%);
    max-height: min(88vh, 760px);
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 20px;
    background: var(--surface, #fff);
    color: var(--ink, #17202a);
    border-radius: 16px;
    box-shadow: 0 24px 60px rgba(15, 23, 42, 0.32);
    overflow: auto;
  }
  .firstrun__head {
    display: flex;
    justify-content: space-between;
    gap: 16px;
  }
  .firstrun__head h1 {
    margin: 0;
    font-size: 1.35rem;
  }
  .firstrun__head p {
    margin: 6px 0 0;
    color: #475569;
    font-size: 0.9rem;
    line-height: 1.45;
  }
  .firstrun__close {
    flex: none;
    width: 40px;
    height: 40px;
    border: 1px solid var(--border, #cfd8e3);
    border-radius: 10px;
    background: transparent;
    font-size: 1.3rem;
    cursor: pointer;
  }
  .firstrun__list {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    border: 0;
  }
  .firstrun__item {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    padding: 12px;
    border: 1px solid var(--border, #cfd8e3);
    border-radius: 12px;
    background: var(--surface, #fff);
    cursor: pointer;
  }
  .firstrun__item--on {
    border-color: var(--accent, #1f5bd8);
    background: var(--accent-soft, #dbe7ff);
  }
  .firstrun__item input {
    margin-top: 3px;
    width: 20px;
    height: 20px;
    flex: none;
  }
  .firstrun__text {
    display: grid;
    gap: 3px;
    font-size: 0.86rem;
    line-height: 1.4;
  }
  .firstrun__size {
    color: #64748b;
    font-size: 0.76rem;
  }
  .firstrun__hint {
    margin: 0;
    padding: 10px 12px;
    border-radius: 10px;
    background: #f1f5f9;
    color: #334155;
    font-size: 0.8rem;
    line-height: 1.45;
  }
  .firstrun__actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 8px;
    position: sticky;
    bottom: 0;
    padding-top: 8px;
    background: var(--surface, #fff);
  }
  .btn {
    border: 1px solid #cbd5e1;
    background: #fff;
    color: #1e293b;
    border-radius: 9px;
    padding: 9px 14px;
    font: inherit;
    font-size: 0.86rem;
    cursor: pointer;
  }
  .btn:hover { background: #f1f5f9; }
  .btn--solid {
    background: #1f5bd8;
    border-color: #1f5bd8;
    color: #fff;
    font-weight: 700;
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
  }
</style>
