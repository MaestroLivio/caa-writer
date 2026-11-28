// Pittogrammi ARASAAC per la versione web.
//
// La API pubblica `api.arasaac.org` espone CORS `*`: il browser può cercare e
// mostrare i pittogrammi senza il motore Rust. Serve la rete; il testo resta
// comunque scrivibile e stampabile offline. I pittogrammi ARASAAC sono di
// Sergio Palao per il Governo d'Aragona, licenza CC BY-NC-SA 4.0: l'autore,
// il titolare e la licenza sono mostrati nell'interfaccia e conservati qui.
//
// Le ricerche sono memorizzate in `localStorage` (parole → id) per non
// ripetere le richieste a ogni tasto. Le immagini restano remote e richiedono
// la rete (o la cache HTTP del browser).

import { demoAnalyze } from "../api";
import type { CaaToken, ParagraphResult } from "../types";

export const ARASAAC_CREDIT = {
  author: "Sergio Palao",
  owner: "Governo d'Aragona",
  license: "CC BY-NC-SA 4.0",
  url: "https://arasaac.org",
  api: "https://api.arasaac.org",
} as const;

export type SymbolLanguage = "it" | "en";

const API = "https://api.arasaac.org/api/pictograms";
const STATIC = "https://static.arasaac.org/pictograms";
const CACHE_KEY = "caa.arasaac.cache.v1";
const CACHE_LIMIT = 900;
/// Dopo un errore di rete si smette di interrogare la API per un po':
/// altrimenti ogni tasto produrrebbe una raffica di richieste destinate a
/// fallire mentre il dispositivo è offline.
const RETRY_AFTER_MS = 30_000;

type CacheMap = Record<string, number>;

let memoryCache: CacheMap | null = null;
let blockedUntil = 0;

function loadCache(): CacheMap {
  if (memoryCache) return memoryCache;
  try {
    const raw = localStorage.getItem(CACHE_KEY);
    const parsed = raw ? (JSON.parse(raw) as CacheMap) : {};
    memoryCache = parsed && typeof parsed === "object" ? parsed : {};
  } catch {
    memoryCache = {};
  }
  return memoryCache;
}

function writeCache(map: CacheMap): void {
  try {
    const keys = Object.keys(map);
    if (keys.length > CACHE_LIMIT) {
      // Le voci più vecchie non hanno un ordine: si eliminano le prime
      // inserite, che sono anche le meno recenti per costruzione.
      for (const key of keys.slice(0, keys.length - CACHE_LIMIT)) delete map[key];
    }
    localStorage.setItem(CACHE_KEY, JSON.stringify(map));
  } catch {
    /* quota piena: la cache resta in memoria per questa sessione */
  }
}

function cacheKey(lang: SymbolLanguage, term: string): string {
  return `${lang}:${term}`;
}

export function pictogramImage(id: number, size: 300 | 500 = 300): string {
  return `${STATIC}/${id}/${id}_${size}.png`;
}

/// Parole che non hanno un pittogramma utile e che la CAA di base non
/// simbolizza: articoli, preposizioni, congiunzioni, ausiliari e pronomi.
const STOPWORDS = new Set([
  "il", "lo", "la", "i", "gli", "le", "un", "uno", "una",
  "di", "a", "da", "in", "con", "su", "per", "tra", "fra",
  "del", "dello", "della", "dei", "degli", "delle",
  "al", "allo", "alla", "ai", "agli", "alle",
  "dal", "dallo", "dalla", "dai", "dagli", "dalle",
  "nel", "nello", "nella", "nei", "negli", "nelle",
  "sul", "sullo", "sulla", "sui", "sugli", "sulle",
  "e", "ed", "o", "od", "ma", "che", "perché", "come", "quando", "dove",
  "io", "tu", "lui", "lei", "noi", "voi", "loro",
  "mi", "ti", "si", "ci", "vi", "ne", "lo", "la", "li", "le",
  "mio", "mia", "miei", "mie", "tuo", "tua", "tuoi", "tue",
  "suo", "sua", "suoi", "sue", "nostro", "nostra", "vostro", "vostra",
  "questo", "questa", "questi", "queste", "quello", "quella", "quelli", "quelle",
  "è", "e'", "sono", "sei", "siamo", "siete", "era", "erano",
  "ho", "hai", "ha", "abbiamo", "avete", "hanno", "avere",
  "essere", "stato", "stata", "stati", "state",
  "non", "più", "molto", "poco", "già", "ancora", "anche", "solo",
  "the", "a", "an", "of", "to", "in", "on", "at", "for", "with", "and",
  "or", "but", "is", "are", "was", "were", "be", "been", "am",
  "i", "you", "he", "she", "it", "we", "they", "my", "your", "his", "her",
  "this", "that", "these", "those", "not", "very", "more", "only", "also",
]);

function normalize(word: string): string {
  // L'apostrofo divide le parole CAA («l'acqua» → «acqua»).
  return word
    .toLocaleLowerCase("it-IT")
    .replace(/^[^\p{L}]+|[^\p{L}]+$/gu, "")
    .trim();
}

/// Il motore nativo lemmatizza; nel browser si prova la parola così com'è
/// (ARASAAC gestisce già plurali e femminili) e, se non basta, pochi
/// infiniti plausibili per i verbi coniugati.
function infinitiveGuesses(word: string): string[] {
  const w = word;
  const guesses: string[] = [];
  const add = (value: string) => {
    if (value.length > 2 && value !== w && !guesses.includes(value)) guesses.push(value);
  };
  const endings: Array<[RegExp, number]> = [
    [/iamo$/, 2],
    [/[aei]mo$/, 2],
    [/[ae]te$/, 3],
    [/[aei]te$/, 3],
    [/[ae]no$/, 3],
    [/[aei]va$/, 3],
    [/[aei]vi$/, 3],
    [/[aei]vo$/, 3],
    [/ando$/, 4],
    [/endo$/, 4],
    [/[ai]to$/, 3],
    [/[ei]to$/, 3],
    [/uto$/, 3],
  ];
  for (const [pattern, cut] of endings) {
    if (!pattern.test(w)) continue;
    const stem = w.slice(0, -cut);
    for (const suffix of ["are", "ere", "ire"]) add(stem + suffix);
  }
  if (/[aeo]$/.test(w)) {
    const stem = w.slice(0, -1);
    for (const suffix of ["are", "ere", "ire"]) add(stem + suffix);
  }
  if (w.endsWith("iamo")) {
    const stem = w.slice(0, -2);
    add(stem + "re");
  }
  return guesses.slice(0, 4);
}

function readCached(lang: SymbolLanguage, term: string): number | undefined {
  const map = loadCache();
  const value = map[cacheKey(lang, term)];
  return typeof value === "number" ? value : undefined;
}

function storeCached(lang: SymbolLanguage, term: string, id: number | null): void {
  const map = loadCache();
  map[cacheKey(lang, term)] = id ?? 0;
  writeCache(map);
}

async function bestSearch(term: string, lang: SymbolLanguage): Promise<number | null> {
  if (Date.now() < blockedUntil) throw new Error("ARASAAC non disponibile (offline)");
  const response = await fetch(`${API}/${lang}/bestsearch/${encodeURIComponent(term)}`, {
    headers: { Accept: "application/json" },
  });
  if (response.status === 429) {
    blockedUntil = Date.now() + RETRY_AFTER_MS;
    throw new Error("ARASAAC: troppe richieste");
  }
  // 404 non è un guasto: la API risponde così quando nessun pittogramma
  // corrisponde (nomi propri, parole rare). Va memorizzato come assenza,
  // altrimenti una sola parola sconosciuta interromperebbe la frase intera.
  if (response.status === 404) return null;
  if (!response.ok) {
    throw new Error(`ARASAAC ${response.status}`);
  }
  const list: unknown = await response.json();
  if (!Array.isArray(list) || list.length === 0) return null;
  const first = list[0] as { _id?: unknown; id?: unknown };
  const raw = typeof first._id === "number" ? first._id : typeof first.id === "number" ? first.id : null;
  return raw && raw > 0 ? raw : null;
}

/// Cerca un pittogramma per una parola. Restituisce l'id ARASAAC oppure null.
/// Le risposte negative sono in cache: una parola assente non viene richiesta
/// di nuovo a ogni paragrafo.
///
/// `allowGuess` abilita la ricerca dell'infinito per le forme coniugate. In
/// simbolizzazione è sempre attivo perché le parole scritte solo con
/// l'iniziale maiuscola vengono escluse prima: senza un lemmatizzatore
/// «Marco» diventerebbe «marcare» e il foglio mostrerebbe il pittogramma
/// sbagliato. ARASAAC cerca comunque senza distinzione di maiuscole, quindi i
/// nomi comuni con iniziale maiuscola restano coperti.
export async function lookupPictogram(
  word: string,
  lang: SymbolLanguage,
  allowGuess = true
): Promise<number | null> {
  const term = normalize(word);
  if (term.length < 3 || STOPWORDS.has(term)) return null;
  for (const candidate of [term, ...(allowGuess ? infinitiveGuesses(term) : [])]) {
    const cached = readCached(lang, candidate);
    if (cached !== undefined) {
      if (cached > 0) return cached;
      continue;
    }
    const id = await bestSearch(candidate, lang);
    storeCached(lang, candidate, id);
    if (id) return id;
  }
  return null;
}

function isContentWord(token: CaaToken): boolean {
  if (token.is_punct) return false;
  const word = normalize(token.surface);
  if (word.length < 3) return false;
  if (STOPWORDS.has(word)) return false;
  return /\p{L}/u.test(word);
}

/// Ricerca libera nella API pubblica: serve al pannello «Cambia pittogramma»
/// della PWA, dove l'utente sceglie a mano il disegno giusto.
export interface WebPictogram {
  id: number;
  label: string;
  url: string;
}

export async function searchPictograms(
  term: string,
  lang: SymbolLanguage,
  limit = 24
): Promise<WebPictogram[]> {
  const clean = normalize(term);
  if (clean.length < 2) return [];
  if (Date.now() < blockedUntil) throw new Error("ARASAAC non disponibile (offline)");
  // La ricerca libera lavora sui lemmi: «mangia» non esiste, «mangiare» sì.
  // Si prova la parola scritta e poi gli infiniti plausibili.
  for (const candidate of [clean, ...infinitiveGuesses(clean)]) {
    const found = await searchTerm(candidate, lang, limit);
    if (found.length > 0) return found;
  }
  return [];
}

async function searchTerm(
  term: string,
  lang: SymbolLanguage,
  limit: number
): Promise<WebPictogram[]> {
  const response = await fetch(`${API}/${lang}/search/${encodeURIComponent(term)}`, {
    headers: { Accept: "application/json" },
  });
  if (response.status === 429) {
    blockedUntil = Date.now() + RETRY_AFTER_MS;
    throw new Error("ARASAAC: troppe richieste");
  }
  if (response.status === 404) return [];
  if (!response.ok) throw new Error(`ARASAAC ${response.status}`);
  let list: unknown;
  try {
    list = await response.json();
  } catch {
    return [];
  }
  if (!Array.isArray(list)) return [];
  const out: WebPictogram[] = [];
  // La ricerca per parola chiave ripete lo stesso pittogramma per ogni
  // sinonimo: in una griglia da scegliere i doppioni sono solo rumore.
  const seen = new Set<number>();
  for (const item of list) {
    const row = item as { _id?: unknown; id?: unknown; keywords?: Array<{ keyword?: unknown }> };
    const raw = typeof row._id === "number" ? row._id : typeof row.id === "number" ? row.id : null;
    if (!raw || raw <= 0 || seen.has(raw)) continue;
    seen.add(raw);
    const keywords = (row.keywords ?? [])
      .map((entry) => (typeof entry.keyword === "string" ? entry.keyword : ""))
      .filter(Boolean);
    const exact = keywords.find(
      (value) => value.toLocaleLowerCase("it-IT") === term.toLocaleLowerCase("it-IT")
    );
    out.push({
      id: raw,
      label: exact ?? keywords[0] ?? term,
      url: pictogramImage(raw),
    });
    if (out.length >= limit) break;
  }
  return out;
}

/// Simbolizza un paragrafo con la API pubblica di ARASAAC.
///
/// Non è il motore semantico del desktop: ogni parola viene cercata nella
/// lingua dell'interfaccia e si usa il primo risultato (bestsearch). Il
/// risultato dichiara `strategy: "arasaac-online"` per non confonderlo con
/// una scelta del motore locale.
export async function webSymbolizeParagraph(
  text: string,
  paragraphId: string,
  lang: SymbolLanguage
): Promise<ParagraphResult> {
  const base = demoAnalyze(text, paragraphId);
  const tokens = base.tokens;
  const content = tokens.filter(isContentWord);

  if (content.length === 0) {
    return { ...base, missing: 0 };
  }

  const words = [...new Set(content.map((token) => normalize(token.surface)))];
  // Solo le parole che compaiono almeno una volta in minuscolo ricevono un
  // pittogramma. Una parola scritta sempre con l'iniziale maiuscola è
  // trattata come nome proprio: senza lemmatizzatore «Maria» diventerebbe la
  // Madonna e «Marco» il verbo «marcare». Meglio nessun simbolo che uno
  // sbagliato.
  const lowerWords = new Set<string>();
  // La ricerca dell'infinito vale solo per le forme scritte in minuscolo:
  // con l'iniziale maiuscola la parola può essere un nome proprio.
  const guessable = new Map<string, boolean>();
  for (const token of content) {
    const word = normalize(token.surface);
    const trimmed = token.surface.trim();
    const first = trimmed.charAt(0);
    const lower = first !== "" && first === first.toLocaleLowerCase("it-IT");
    if (lower) {
      lowerWords.add(word);
      guessable.set(word, true);
    }
  }
  const found = new Map<string, number>();
  let networkDown = false;
  const queue = words.filter((word) => lowerWords.has(word)).slice(0, 80);

  const worker = async () => {
    for (;;) {
      const word = queue.shift();
      if (word === undefined) return;
      if (networkDown) return;
      try {
        const id = await lookupPictogram(word, lang, guessable.get(word) ?? false);
        if (id) found.set(word, id);
      } catch {
        networkDown = true;
        return;
      }
    }
  };
  // Tre richieste alla volta: sufficiente per un paragrafo e rispettoso
  // della API pubblica, che non richiede autenticazione.
  await Promise.all([worker(), worker(), worker()]);

  let symbolized = 0;
  for (const token of tokens) {
    const word = normalize(token.surface);
    if (!lowerWords.has(word)) continue;
    const id = found.get(word);
    if (!id) continue;
    token.symbol_id = String(id);
    token.pack_id = "arasaac-online";
    token.image = pictogramImage(id);
    token.symbol_label = token.surface;
    token.strategy = "arasaac-online";
    token.confidence = 0.5;
    token.approximate = false;
    symbolized += 1;
  }

  const considered = content.filter((token) => lowerWords.has(normalize(token.surface))).length;
  return {
    ...base,
    tokens,
    symbolized,
    missing: Math.max(0, considered - symbolized),
    approximate: 0,
  };
}
