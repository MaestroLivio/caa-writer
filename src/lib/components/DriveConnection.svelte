<script lang="ts">
  import { api, type DriveState, type DriveItem } from "../api";

  let { id, creatorPin, onRestored, working = $bindable(false) }: {
    id: string;
    creatorPin: string;
    working: boolean;
    onRestored: () => Promise<void>;
  } = $props();

  type Action = Parameters<typeof api.driveAuth>[2];
  let info = $state<Awaited<ReturnType<typeof api.driveAuth>>>(null);
  let pending = $state<Action | null>(null);
  let message = $state("");
  let error = $state("");
  let confirmDisconnect = $state(false);
  let sync = $state<DriveState>({});
  let consent = $state(false);
  let space = $state("");
  let restore = $state<DriveItem | null>(null);
  let transferring = $state(false);

  async function transfer(action: "spaces" | "enable" | "restore" | "sync" | "list") {
    if (working) return;
    working = transferring = true;
    message = error = "";
    try {
      const result = await api.driveSync(id, creatorPin || null, action,
        action === "restore" ? restore?.id : space);
      if (action === "restore") {
        if (result.settings) {
          await onRestored();
          message = "Preferenze recuperate. La versione precedente è conservata su Drive.";
        } else message = `Copia recuperata: ${result.restored}`;
      } else {
        sync = result;
        if (action === "spaces") {
          space = "";
          consent = false;
        } else if (action === "enable" || action === "sync") {
          message = action === "enable" && space
            ? "Cartella collegata. Scegli le versioni da recuperare."
            : `Invio completato. Nuove versioni: ${result.uploaded ?? 0}.`;
        }
      }
    } catch (e) {
      error = String(e);
      const state = await api.driveSync(id, creatorPin || null, "status").catch(() => null);
      if (state) sync = state;
    } finally {
      restore = null;
      working = transferring = false;
    }
  }

  async function run(action: Action) {
    if (pending) return;
    pending = action;
    working = true;
    confirmDisconnect = false;
    error = "";
    message = "";
    try {
      const result = await api.driveAuth(id, creatorPin || null, action);
      if (result) info = result;
      sync = info?.email ? await api.driveSync(id, creatorPin || null, "status") : {};
      consent = false;
      restore = null;
      if (action === "pause") message = "Sincronizzazione sospesa. Le copie restano disponibili.";
      if (action === "verify" || action === "connect") message = "Accesso a Google Drive verificato.";
      if (action === "disconnect") message = "Account scollegato da questo profilo sul computer.";
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      pending = null;
      working = false;
    }
  }

  async function cancel() {
    try {
      await api.driveAuth(id, creatorPin || null, "cancel");
    } catch (e) {
      error = String(e);
    }
  }
</script>

<fieldset class="drive">
  <legend>Google Drive</legend>
  {#if pending === "connect"}
    <p role="status">Scegli un account nel browser e autorizza CAA Writer entro tre minuti.</p>
    <button class="btn" onclick={cancel}>Annulla accesso</button>
  {:else if transferring}
    <p role="status">Comunicazione con Google Drive in corso…</p>
  {:else if pending}
    <p role="status">Controllo del collegamento in corso…</p>
  {:else if !info}
    <p class="hint">Facoltativo. Il profilo funziona anche senza account Google.</p>
    <button class="btn" onclick={() => run("status")}>Gestisci collegamento</button>
  {:else if !info.supported}
    <p>Accesso disponibile su macOS e Windows.</p>
  {:else}
    {#if info.email}
      <p>Account collegato: <strong>{info.email}</strong></p>
    {/if}
    <p class="hint">CAA Writer può gestire solo i file Drive creati o aperti con l'app.</p>
    {#if !info.configured}
      <p>Per abilitare l'accesso, salva il file JSON del client OAuth Google di tipo Desktop in <code>{info.path}</code>.</p>
      <button class="btn" onclick={() => run("status")}>Ricontrolla configurazione</button>
    {:else if !info.email}
      <button class="btn btn--solid" onclick={() => run("connect")}>Accedi con Google</button>
    {:else if !confirmDisconnect}
      <button class="btn" onclick={() => run("verify")}>Verifica accesso</button>
    {/if}
    {#if info.email}
      {#if info.configured && !confirmDisconnect}
        {#if sync.enabled}
          <p><strong>Sincronizzazione attiva.</strong> Con il profilo attivo, salva i documenti qui: <code>{sync.folder}</code></p>
          <p class="hint">Invio automatico delle versioni locali. Per ricevere modifiche da altri computer aggiorna l'elenco e scegli la versione.</p>
          <button class="btn" onclick={() => transfer("sync")}>Sincronizza ora</button>
          <button class="btn" onclick={() => transfer("list")}>Versioni su Drive</button>
          <button class="btn" onclick={() => run("pause")}>Sospendi</button>
          {#if restore}
            <p>Recuperare {restore.name} del {new Date(restore.createdTime).toLocaleString()}?
              {restore.name === "profilo.json" ? "Le preferenze salvate saranno sostituite. Le modifiche non salvate nel pannello andranno perse." : "Se esiste un file diverso verrà creata una copia separata."}</p>
            <button class="btn btn--solid" onclick={() => transfer("restore")}>Conferma recupero</button>
            <button class="btn" onclick={() => restore = null}>Annulla</button>
          {:else if sync.files}
            <ul>
              {#each sync.files as item (item.id)}
                <li><button class="btn" onclick={() => restore = item}>Recupera</button>
                  {item.name === "profilo.json" ? "Preferenze del profilo" : item.name} · {new Date(item.createdTime).toLocaleString()}</li>
              {:else}
                <li>Nessuna versione disponibile.</li>
              {/each}
            </ul>
          {/if}
        {:else if sync.spaces}
          <label>Cartella su Drive
            <select bind:value={space}>
              <option value="">Crea una nuova cartella per il profilo</option>
              {#each sync.spaces as item (item.id)}
                <option value={item.id}>{item.name} · {new Date(item.createdTime).toLocaleString()} · {item.id.slice(-6)}</option>
              {/each}
            </select>
          </label>
          <p>Su un secondo computer scegli la cartella già creata. Ogni versione occupa spazio su Drive. Limite per documento: 5 MiB.</p>
          <label><input type="checkbox" bind:checked={consent} />
            Autorizzo l'invio a {info.email} di nome, tema, livello editor, accessibilità, navigazione e file .caadoc nella cartella locale dedicata, incluse le immagini incorporate. Ho verificato di poter condividere questi dati.</label>
          <button class="btn btn--solid" disabled={!consent} onclick={() => transfer("enable")}>Attiva sincronizzazione</button>
        {:else}
          <button class="btn" onclick={() => transfer("spaces")}>Configura sincronizzazione</button>
        {/if}
      {/if}
      {#if confirmDisconnect}
        <p>Rimuovere le credenziali locali per questo profilo? I file restano invariati. Per revocare l'autorizzazione generale usa le impostazioni del tuo account Google.</p>
        <button class="btn" onclick={() => run("disconnect")}>Conferma scollegamento</button>
        <button class="btn" onclick={() => confirmDisconnect = false}>Annulla</button>
      {:else}
        <button class="btn" onclick={() => confirmDisconnect = true}>Scollega account</button>
      {/if}
    {/if}
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if message}<p role="status">{message}</p>{/if}
</fieldset>

<style>
  .drive { min-width: 0; overflow-wrap: anywhere; border: 1px solid var(--border); border-radius: 8px; margin: 10px 0; }
  .drive ul { max-height: 14rem; overflow: auto; padding: 0; list-style: none; }
  .drive select { max-width: 100%; }
  .drive p { margin: 0.4rem 0; }
  .drive button { margin: 0.25rem 0.25rem 0 0; }
</style>
