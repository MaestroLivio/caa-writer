# CAA Writer 0.20.1

## Filtro dei contenuti espliciti

Con il filtro attivo, controlla la stessa parola nel documento, nel pannello Simboli e nell’Editor Universale. Le alternative escluse devono restare nascoste anche dopo una ricerca precedente con filtro disattivato. Il controllo usa termini, sinonimi e identificativi noti. Non analizza il contenuto visivo delle immagini.

## Riprodurre la revisione dei materiali

I nove pacchetti distribuiti restano alla versione 2026.12.29. La verifica della biblioteca inclusa può quindi ancora segnalare 1.600 avvisi. La correzione si applica a una copia locale attraverso il motore dell’Editor Universale. Il repository contiene le decisioni in `docs/pittogrammi_l13.csv` e `docs/semantica_l14.csv`. Il catalogo e le nuove immagini restano sul dispositivo.

Da una copia pulita dei sorgenti, con i prerequisiti di sviluppo e il catalogo ARASAAC 2.0.1 già installato, eseguire dalla radice del progetto su macOS o Linux. Adattare la prima riga al percorso del catalogo locale.

```sh
A="$HOME/Library/Application Support/CAAWriter-Dev/resources/symbol-packs/arasaac"
cargo build --manifest-path src-tauri/Cargo.toml --bin caa-cli
python3 scripts/resolve_library_symbols.py "$A"
python3 scripts/review_library_symbols.py "$A"
python3 scripts/check_library_semantics.py
```

La CLI di sviluppo crea prima `.local/Pittogrammi-L13` e poi `.local/Pittogrammi-L14`. Gli script richiedono destinazioni libere e non sostituiscono le copie personali. Aprire `.local/Pittogrammi-L14/Revisione.html` per confrontare le 90 posizioni esaminate. In 19 materiali sono cambiate 30 posizioni. Le 24 voci «Da provare» richiedono ancora una verifica con chi usa i materiali, anche quando il controllo tecnico dà zero avvisi.

Pittogrammi di Sergio Palao per [ARASAAC](https://arasaac.org/), Governo di Aragona, [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Le fonti individuali sono in `Registro.csv` nella copia locale.
