// Tipi condivisi con il backend Rust (`src-tauri/src/model.rs`).
// I nomi dei campi restano in snake_case per non duplicare mappature.

export type Intensity = "minima" | "media" | "completa";
export type CaaMode = "testo" | "sopra" | "sotto" | "solo_simboli" | "semplificata";
/// Bordo del pittogramma: nessuno, solo immagine, immagine e testo,
/// bordi separati, bordo con divisore fra immagine e didascalia.
export type BorderStyle =
  | "nessuno"
  | "immagine"
  | "immagine_testo"
  | "separato"
  | "divisore";

/// Modalità di creazione scelte nella schermata iniziale.
export type CreationMode = "word" | "grid" | "schedule" | "aba" | "teacch" | "smart" | "free";

export interface ManualRange {
  start: number;
  end: number;
}

export interface SymbolizeOptions {
  intensity: Intensity;
  mode: CaaMode;
  document_key: string;
  commercial_only: boolean;
  pack_id: string | null;
  paragraph_id: string;
  /// Parole grammaticali simbolizzate solo se la categoria è attiva.
  symbolize_articles: boolean;
  symbolize_prepositions: boolean;
  symbolize_conjunctions: boolean;
  /// Espressioni unite manualmente (offset UTF-16 nel paragrafo).
  manual_units: ManualRange[];
  /// Intervalli in cui non unire automaticamente un'espressione.
  split_ranges: ManualRange[];
  /// Profilo Utilizzatore attivo: le preferenze restano separate per profilo.
  profile_id: string | null;
}

/// Modificatori grafici del pittogramma (stile ARASAAC).
/// `manual` significa che la configurazione è stata fissata dall'utente: il
/// motore non la ricalcola più finché non viene ripristinata.
export interface UnitModifiers {
  plural: boolean;
  negation: boolean;
  past: boolean;
  future: boolean;
  manual: boolean;
}

export const noModifiers: UnitModifiers = {
  plural: false,
  negation: false,
  past: false,
  future: false,
  manual: false,
};

export interface SymbolPart {
  concept_id: string;
  label: string;
  symbol_id: string | null;
  svg: string | null;
  /// PNG come data URL: alternativa raster a `svg`.
  image?: string | null;
}

export interface Alternative {
  symbol_id: string;
  concept_id: string | null;
  label: string;
  meaning: string;
  pack_id: string;
  pack_name: string;
  format: string;
  svg: string | null;
  /// PNG come data URL (ARASAAC e import). Alternativa a `svg`.
  image?: string | null;
  approximate: boolean;
  /// Vero se l'alternativa viene dal modello neurale (parole affini o campo
  /// semantico della frase): è un suggerimento, non una scelta automatica.
  neural?: boolean;
  license: string;
  source_url: string | null;
  author: string | null;
}

export interface AiChatMessage {
  role: "user" | "assistant" | "system";
  content: string;
}

export interface AiChatReply {
  reply: string;
  backend: string;
  elapsed_ms: number;
}

/// Alternative aggiunte dalla ricerca in inglese (termine tradotto dal modello
/// locale o dal glossario, pittogrammi ARASAAC importati come copie offline).
export interface EnglishAlternatives {
  term: string;
  items: Alternative[];
  warnings: string[];
}

/// Livello di affinità, dal più forte al più debole.
export type AffinityLevel =
  | "exact"
  | "lemma"
  | "variant"
  | "synonym"
  | "general"
  | "related";

export interface AffinityCandidate {
  symbol: Alternative;
  /// Indice interno 0–100: non è una probabilità calibrata.
  score: number;
  approximate: boolean;
  reason: string;
}

export interface AffinityGroup {
  level: AffinityLevel;
  title: string;
  approximate: boolean;
  candidates: AffinityCandidate[];
}

export interface WordAffinity {
  word: string;
  normalized: string;
  lemma: string | null;
  known: boolean;
  explanation: string;
  groups: AffinityGroup[];
}

export interface CaaToken {
  index: number;
  /// Chiave stabile dell'unità nel paragrafo (parola + occorrenza): non
  /// cambia quando la digitazione sposta gli indici delle parole successive.
  unit_key?: string;
  surface: string;
  start: number;
  end: number;
  lemma: string | null;
  pos: string;
  concept_id: string | null;
  concept_label: string | null;
  meaning: string | null;
  category: string | null;
  symbol_id: string | null;
  pack_id: string | null;
  caption: string;
  /// Etichetta originale del pittogramma (metadato, non riga visibile).
  symbol_label?: string | null;
  svg: string | null;
  /// PNG come data URL (ARASAAC e import). Alternativa a `svg`.
  image?: string | null;
  composition: SymbolPart[];
  strategy: string;
  confidence: number;
  approximate: boolean;
  locked: boolean;
  negated: boolean;
  key: boolean;
  is_punct: boolean;
  is_function: boolean;
  span: number;
  sentence_index: number;
  /// Pittogramma nascosto: il testo resta, il simbolo non compare nel foglio,
  /// nella stampa e nelle esportazioni visive.
  hidden: boolean;
  modifiers: UnitModifiers;
  alternatives: Alternative[];
}

export interface ResolvedSymbol {
  word: string;
  alternative: Alternative;
  stage: string;
}

export interface ParagraphResult {
  paragraph_id: string;
  tokens: CaaToken[];
  domains: string[];
  symbolized: number;
  approximate: number;
  missing: number;
  elapsed_ms: number;
}

export interface SearchResultPage {
  items: Alternative[];
  total: number;
  page: number;
  page_size: number;
}

export interface Preference {
  scope: "global" | "context" | "document" | string;
  lemma: string;
  context_key: string | null;
  symbol_id: string;
  concept_id: string | null;
  locked: boolean;
  created_at: string;
}

export interface PackInfo {
  id: string;
  name: string;
  version: string;
  license: string;
  license_url: string | null;
  source_url: string | null;
  author: string | null;
  commercial_ok: boolean;
  symbol_count: number;
  description: string | null;
}

export interface LibraryStats {
  symbols: number;
  concepts: number;
  lemmas: number;
  packs: number;
  expressions: number;
  packs_detail: PackInfo[];
}

export interface PackageInfo {
  id: string;
  kind: "library" | "symbols";
  name: string;
  description: string;
  count: number;
  installed: boolean;
  bundled: boolean;
  removable: boolean;
  license: string | null;
  source_url: string | null;
  version: string | null;
}

export interface PackageCatalog {
  library: PackageInfo[];
  symbols: PackageInfo[];
  library_version: string;
  library_generated_at: string;
  warnings: string[];
}

export interface PackageReport {
  id: string;
  downloaded: number;
  failed: number;
  message: string;
}

export interface LibraryPackageState {
  id: string;
  name: string;
  documents: number;
  installed_version: string | null;
  bundled_version: string;
  remote_version: string | null;
  status: "aggiornato" | "aggiornabile";
  action: "nessuna" | "inclusa" | "repository";
  updated_at: string | null;
  bytes: number;
}

export interface PackageOutlineDocument {
  id: string;
  title: string;
  subcategory: string;
  pages: number;
  elements: number;
  audience: string;
  objective: string;
  tags: string[];
}

export interface PackageOutline {
  id: string;
  name: string;
  description: string;
  version: string;
  documents: number;
  pages: number;
  elements: number;
  objectives: string[];
  audiences: string[];
  subcategories: [string, number][];
  documents_detail: PackageOutlineDocument[];
}

export interface LibraryPackagesStatus {
  rollback?: {revision: string; id: string; version: string} | null;
  packages: LibraryPackageState[];
  library_dir: string;
  outdated: number;
  checked_remote: boolean;
  warnings: string[];
}

export interface LibraryPackageUpdate {
  id: string;
  version: string;
  source: string;
  copied: number;
  bytes: number;
  updated: boolean;
  message: string;
}

export interface LibraryPackagesUpdateReport {
  source: string;
  packages: LibraryPackageUpdate[];
  updated: number;
  failed: number;
  warnings: string[];
}

export interface UpdateInfo {
  current_version: string;
  latest_version: string | null;
  software_available: boolean;
  release_url: string | null;
  published_at: string | null;
  release_notes: string | null;
  library_current: string;
  library_latest: string | null;
  library_available: boolean;
  warnings: string[];
}

export interface AttributionEntry {
  symbol_id: string;
  label: string;
  pack_id: string;
  pack_name: string;
  author: string | null;
  rights_holder: string | null;
  license: string;
  license_url: string | null;
  source_url: string | null;
  constraints: string | null;
  modifications: string | null;
}

export interface VoiceInfo {
  id: string;
  name: string;
  language: string;
}

/// Stato del motore vocale locale, da `voice_status` in Rust.
export interface InstalledVoice {
  name: string;
  license: string;
  model: string;
}

export interface VoiceStatus {
  installed: boolean;
  voice: string | null;
  license: string | null;
  engine: string | null;
  model: string | null;
  cache_files: number;
  backend: string;
  notes: string[];
  voices: InstalledVoice[];
}

export interface DownloadTask {
  id: string;
  label: string;
  done: number;
  total: number;
  percent: number;
  phase: string;
  error: string | null;
  finished: boolean;
}

export interface DownloadSnapshot {
  tasks: DownloadTask[];
  active: boolean;
  done: number;
  total: number;
  percent: number;
}

export interface AiConfig {
  enabled: boolean;
  binary_path: string;
  model_path: string;
  threads: number;
  context_size: number;
  timeout_ms: number;
  backend: string;
  extra_args: string[];
}

export interface AiStatus {
  enabled: boolean;
  binary_present: boolean;
  model_present: boolean;
  binary_path: string;
  model_path: string;
  backend: string;
  threads: number;
  context_size: number;
  timeout_ms: number;
  last_error: string | null;
  note: string;
  hardware: {
    os: string;
    arch: string;
    cpu_cores: number;
    total_ram_mb: number;
    available_ram_mb: number;
    accelerated: boolean;
    profile: string;
    max_context: number;
    max_threads: number;
    concurrent_requests: number;
    note: string;
  };
  metrics: {
    requests: number;
    completed: number;
    cache_hits: number;
    cancelled: number;
    failures: number;
    total_ms: number;
    last_ms: number;
    pending: number;
    queue_limit: number;
    executor: string;
  };
  server_running: boolean;
  active_model?: string;
  active_model_bundled?: boolean;
}

export type DecisionTask =
  | "pictogram_disambiguation"
  | "communication_intent"
  | "semantic_category"
  | "board_category"
  | "semantic_search_ranking"
  | "didactic_template_selection"
  | "learning_objective"
  | "exercise_type"
  | "social_story_topic"
  | "expressed_emotion"
  | "interactive_action"
  | "layout_template"
  | "caa_semantic_coherence"
  | "content_cataloguing"
  | "command_routing";

export interface DecisionModelStatus {
  model_id: string;
  repository: string;
  revision: string;
  license: string;
  runtime: string;
  runtime_version: string;
  parameters: number;
  quantized_bytes: number;
  model_dir: string;
  installed: boolean;
  missing: string[];
  invalid: string[];
}

export interface DecisionStatus {
  engine: string;
  method: string;
  neural: boolean;
  hypothesis_version: string;
  taxonomy_version: string;
  cache: { hits: number; misses: number };
  audit_entries: number;
  model: DecisionModelStatus;
  runtime_feature: boolean;
  piper_download?: boolean;
}

export interface DecisionCandidate {
  id: string;
  label: string;
  hypothesis?: string | null;
  locked?: boolean;
  blocked?: boolean;
  metadata?: Record<string, unknown>;
}

export interface DecisionRequest {
  request_id?: string;
  task: DecisionTask;
  language?: string;
  input: {
    text: string;
    target?: { text: string; start: number; end: number } | null;
  };
  candidates?: DecisionCandidate[];
  context?: {
    document_revision?: number;
    element_id?: string;
    cancel_key?: string;
  };
  options?: {
    mode?: "suggest" | "automatic";
    multi_label?: boolean;
    apply_threshold?: number;
    suggest_threshold?: number;
    timeout_ms?: number;
    priority?: "high" | "medium" | "low";
    taxonomy_version?: string;
  };
}

export interface DecisionRankedCandidate {
  id: string;
  label: string;
  score: number;
  rank: number;
  score_kind: string;
  locked: boolean;
}

export interface DecisionResponse {
  request_id: string;
  status:
    | "queued"
    | "running"
    | "completed"
    | "cancelled"
    | "timed_out"
    | "invalid"
    | "unavailable"
    | "failed";
  selected_candidate_id: string | null;
  ranked_candidates: DecisionRankedCandidate[];
  decision: {
    action: "apply" | "suggest" | "abstain";
    requires_confirmation: boolean;
    reason: string;
  };
  metadata: {
    model: string;
    model_revision: string;
    method: string;
    cached: boolean;
    latency_ms: number;
    hypothesis_version: string;
    taxonomy_version: string;
    truncated: boolean;
    candidates_considered: number;
  };
  message?: string | null;
}

export interface DecisionVerifyReport {
  ok: boolean;
  files: Array<{
    path: string;
    expected_sha256: string;
    actual_sha256: string | null;
    ok: boolean;
    bytes: number;
  }>;
}

export interface ProcessSample {
  pid: number;
  resident_mb: number;
  cpu_percent: number;
  running: boolean;
  note: string;
}

export interface RuntimeDiagnostics {
  version: string;
  platform: string;
  app_process: ProcessSample;
  model_process: ProcessSample | null;
  server_running: boolean;
  speech_active: boolean;
  ai: AiStatus["metrics"];
  symbols: {
    paragraphs: number;
    total_ms: number;
    last_ms: number;
    worst_ms: number;
    cache_hits: number;
    stale_results: number;
    neural_paragraphs: number;
    neural_ms: number;
  };
  active_model: string;
}

/** Misure raccolte nel WebView, dichiarate come tali nel pannello. */
export interface EditorMetrics {
  input_samples: number;
  input_p95_ms: number;
  input_worst_ms: number;
  update_p95_ms: number;
  analysis_runs: number;
  long_tasks: number;
  longest_task_ms: number;
  last_analysis_ms: number;
}

export type InstallPhase =
  | "idle"
  | "downloading"
  | "verifying"
  | "ready"
  | "cancelled"
  | "error";

export interface InstallStatus {
  model_id: string;
  phase: InstallPhase;
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
  message: string;
}

export interface ModelEntry {
  id: string;
  name: string;
  parameters: string;
  quantization: string;
  format: string;
  file_name: string;
  size_bytes: number;
  minimum_ram_mb: number;
  recommended_ram_mb: number;
  context_length: number;
  supported_backends: string[];
  languages: string[];
  capabilities: string[];
  license: string;
  download_url: string | null;
  sha256: string | null;
  verified: boolean;
  bundled: boolean;
  estimated_italian_quality: number | null;
  notes: string;
  installed?: boolean;
  local_path?: string | null;
}

export interface ToolOutcome {
  tool: string;
  result: unknown;
  source: string;
  notes: string[];
}

export interface BenchmarkResult {
  model: string;
  runs: number;
  failures: number;
  average_ms: number;
  tokens_per_second: number;
  note: string;
}

export interface AppInfo {
  version: string;
  schema_version: number;
  lexicon_concepts: number;
  lexicon_lemmas: number;
  data_dir: string;
  resources_dir: string;
  warnings: string[];
  platform: string;
}

export interface DocumentAsset {
  symbol_id: string;
  svg: string | null;
  png_base64: string | null;
}

export interface DocumentPreference {
  unit_key: string;
  symbol_id: string | null;
  concept_id: string | null;
  locked: boolean;
  hidden: boolean;
  modifiers: UnitModifiers;
}

export interface DocumentPayload {
  title: string;
  content: unknown;
  plain_text: string;
  settings: unknown;
  assets: DocumentAsset[];
  preferences: DocumentPreference[];
  layout?: LayoutSpecification | null;
  universal?: UniversalDocument | null;
}

export interface LoadedDocument {
  title: string;
  content: unknown;
  plain_text: string;
  settings: unknown;
  assets: DocumentAsset[];
  preferences: DocumentPreference[];
  format_version: number;
  warnings: string[];
  path: string;
  layout?: LayoutSpecification | null;
  universal?: UniversalDocument | null;
}

export interface ExportUnit {
  surface: string;
  caption: string;
  symbol_id: string | null;
  svg: string | null;
  image?: string | null;
  png_base64: string | null;
  approximate: boolean;
}

export interface ExportParagraph {
  plain_text: string;
  style: string;
  units: ExportUnit[];
}

export interface ExportDoc {
  title: string;
  paragraphs: ExportParagraph[];
  include_symbols: boolean;
  /// Didascalia del repertorio sotto il pittogramma (spenta per default).
  include_captions: boolean;
  mode: CaaMode;
  attributions: AttributionEntry[];
  metadata: unknown;
}

export interface ExportResult {
  path: string;
  warnings: string[];
}

export interface TemplateItem {
  label: string;
  concept?: string | null;
  note?: string | null;
}

export interface TemplateField {
  key: string;
  label: string;
  kind: string;
  default_value?: string | null;
}

export interface GridSpec {
  columns: number;
  rows: number;
  caption: boolean;
  symbol: boolean;
  border: boolean;
  color_coding: string;
}

export interface TemplateInfo {
  id: string;
  name: string;
  category: string;
  description: string;
  kind: string;
  version: string;
  license: string;
  grid: GridSpec | null;
  fields: TemplateField[];
  items: TemplateItem[];
  complexity?: string | null;
  pages?: number | null;
  orientation?: string | null;
  printable?: boolean | null;
  interactive?: boolean | null;
}

export interface PlannedItem {
  label: string;
  concept_id: string | null;
  strategy: string;
  symbol_id: string | null;
  svg: string | null;
  image?: string | null;
  approximate: boolean;
}

export interface ResourcePlan {
  template_id: string;
  title: string;
  kind: string;
  grid: GridSpec;
  items: PlannedItem[];
  notes: string[];
  source: string;
}

export interface DocumentSettings {
  mode: CaaMode;
  intensity: Intensity;
  commercial_only: boolean;
  pack_id: string | null;
  font_size: number;
  show_captions: boolean;
  /// `riga`: una striscia sopra il paragrafo. `parola`: ogni pittogramma sopra
  /// la parola a cui si riferisce.
  symbol_layout: "riga" | "parola";
  border_style: BorderStyle;
  animations: "full" | "reduced" | "off";
  online_search: "off" | "suggest" | "auto";
  /// Inserisce i pittogrammi ARASAAC per le parole fuori lessico mentre si scrive.
  online_auto_insert: boolean;
  typing_sound: boolean;
  speak_words: boolean;
  speak_sentences: boolean;
  /// Interruttore generale della sintesi vocale (default: disattivata).
  speech_enabled: boolean;
  touch_mode: boolean;
  /// Compatibilità con le preferenze salvate: il pannello Controlli è sempre
  /// visibile, quindi il valore non nasconde più nulla.
  smartboard_controls: boolean;
  theme: "chiaro" | "scuro" | "contrasto" | "caa" | "pastello" | "araword";
  page: "a4" | "a4-orizzontale" | "a3" | "a5";
  page_margin: "stretto" | "normale" | "ampio";
  page_color: string;
  symbol_size: number;
  symbol_gap: number;
  chip_border_color: string;
  chip_border_width: number;
  chip_border_style: "solid" | "dashed" | "dotted";
  chip_radius: number;
  chip_padding: number;
  chip_background: string;
  pictogram_align: "left" | "center" | "right";
  mono: boolean;
  color_coding: boolean;
  /// Simbolizzazione automatica durante la digitazione (predefinita: attiva).
  auto_caa: boolean;
  /// Reranking contestuale con il modello locale, se configurato.
  neural_context: boolean;
  predictive_suggestions: boolean;
  prediction_modifier: import("./editor/prediction").PredictionModifier;
  /// Visualizzazione in maiuscolo: cambia solo il testo mostrato, non quello
  /// analizzato dal motore né i pittogrammi associati.
  uppercase: boolean;
  /// Famiglia tipografica del documento; vuoto = carattere di sistema.
  font_family: string;
  /// Mostra i simboli applicati a mano (espliciti). Se disattivato restano
  /// salvati ma non vengono disegnati né stampati.
  show_explicit_symbols: boolean;
  /// Vero solo dopo una scelta esplicita dell'utente. Serve a migrare i
  /// documenti precedenti al nuovo default «contenuti espliciti nascosti».
  explicit_symbols_user_choice: boolean;
  /// Fonte online opzionale, indipendente dal filtro dei contenuti espliciti.
  global_symbols: boolean;
  /// Simbolizzazione delle singole categorie grammaticali.
  symbolize_articles: boolean;
  symbolize_prepositions: boolean;
  symbolize_conjunctions: boolean;
  /// Profilo prestazionale scelto (risparmio, bilanciato, elevate, custom).
  perf_profile: "risparmio" | "bilanciato" | "elevate" | "personalizzato";
  /// Attesa dopo l'ultimo tasto prima dell'analisi lessicale.
  analysis_debounce_ms: number;
  /// Attesa dopo l'ultimo tasto prima della rifinitura neurale.
  refine_debounce_ms: number;
}

export const defaultSettings: DocumentSettings = {
  mode: "sopra",
  intensity: "media",
  commercial_only: false,
  pack_id: null,
  font_size: 15,
  // La parola è già nel testo sotto la striscia: la didascalia del repertorio
  // sarebbe una terza riga. Chi la vuole può attivarla nelle impostazioni.
  show_captions: false,
  symbol_layout: "riga",
  // Bordo attorno a immagine e testo: è l'aspetto storico dei chip.
  border_style: "immagine_testo",
  animations: "full",
  online_search: "suggest",
  online_auto_insert: true,
  typing_sound: false,
  speak_words: false,
  speak_sentences: false,
  speech_enabled: false,
  touch_mode: true,
  smartboard_controls: true,
  theme: "chiaro",
  page: "a4",
  page_margin: "normale",
  page_color: "#ffffff",
  symbol_size: 56,
  symbol_gap: 6,
  chip_border_color: "",
  chip_border_width: 1,
  chip_border_style: "solid",
  chip_radius: 10,
  chip_padding: 4,
  chip_background: "",
  pictogram_align: "left",
  mono: false,
  color_coding: true,
  auto_caa: true,
  neural_context: true,
  uppercase: false,
  font_family: "",
  show_explicit_symbols: false,
  explicit_symbols_user_choice: false,
  global_symbols: false,
  predictive_suggestions: true,
  prediction_modifier: "ctrl",
  symbolize_articles: false,
  symbolize_prepositions: false,
  symbolize_conjunctions: false,
  perf_profile: "risparmio",
  analysis_debounce_ms: 160,
  refine_debounce_ms: 1200,
};

// ---------------------------------------------------------------------------
// Universal Layout Engine: la specifica arriva al backend, che restituisce la
// geometria in millimetri. Il frontend non inventa mai misure.
// ---------------------------------------------------------------------------

export interface LayoutPageSpec {
  size: "A4" | "A3" | "A5" | string;
  orientation: "portrait" | "landscape" | string;
  margin_mm: number;
}

export interface LayoutGridSpec {
  kind: string;
  columns: number;
  rows: number;
  gap_mm: number;
}

// ---------------------------------------------------------------- Universal Document Engine
export interface UniversalPageSettings {
  size: string;
  orientation: string;
  margin_mm: number;
  width_mm?: number | null;
  height_mm?: number | null;
  background: string;
}

export interface UniversalFlow { columns: number; gap_mm: number; padding_mm: number }
export interface UniversalGrid {
  columns: number; rows: number; gap_mm: number;
  origin_x_mm?: number | null; origin_y_mm?: number | null;
  content_width_mm?: number | null; content_height_mm?: number | null;
  align?: string; valign?: string; column_widths?: number[]; row_heights?: number[];
}

export interface UniversalStyle {
  font_family?: string;
  font_size?: number;
  color?: string;
  background?: string;
  border_color?: string;
  border_width?: number;
  border_style?: string;
  border_radius?: number;
  padding_mm?: number;
  align?: string;
  valign?: string;
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
}

export interface UniversalAccessibility {
  label?: string;
  large_text?: boolean;
  high_contrast?: boolean;
}

export interface UniversalAction {
  type: string;
  target_page?: string | null;
  target_document?: string | null;
  url?: string | null;
}

export interface UniversalGridCell {
  id: string;
  row?: number;
  column?: number;
  row_span?: number;
  column_span?: number;
  text: string;
  spoken_text: string;
  concept_id?: string | null;
  symbol_id?: string | null;
  lemma?: string | null;
  svg?: string | null;
  image_asset?: string | null;
  action?: UniversalAction | null;
  style?: UniversalStyle;
  hidden?: boolean;
  /// Testo CAA della cella: frase completa con token e pittogrammi.
  metadata?: unknown;
}

export interface UniversalGridData {
  columns: number;
  rows: number;
  gap_mm: number;
  column_widths?: number[];
  row_heights?: number[];
  cells: UniversalGridCell[];
}

export interface UniversalElement {
  absolute?: boolean;
  id: string;
  kind: string;
  text: string;
  spoken_text: string;
  concept_id?: string | null;
  symbol_id?: string | null;
  lemma?: string | null;
  svg?: string | null;
  image_asset?: string | null;
  audio_asset?: string | null;
  x_mm: number;
  y_mm: number;
  w_mm: number;
  h_mm: number;
  rotation: number;
  z: number;
  visible: boolean;
  locked: boolean;
  opacity: number;
  row: number;
  column: number;
  row_span: number;
  column_span: number;
  style: UniversalStyle;
  /// inline | block | wrap_left | wrap_right | front | behind | free
  disposition?: string;
  action?: UniversalAction | null;
  link_page?: string | null;
  group_id?: string | null;
  children: string[];
  grid?: UniversalGridData | null;
  accessibility?: UniversalAccessibility;
  metadata?: unknown;
}

export interface UniversalPage {
  id: string;
  title: string;
  layout: "flow" | "absolute" | "grid" | string;
  background: string;
  flow: UniversalFlow;
  grid: UniversalGrid;
  elements: UniversalElement[];
  is_home: boolean;
  notes: string;
}

export interface UniversalDocument {
  schema_version: number;
  id: string;
  title: string;
  description: string;
  kind: string;
  locale: string;
  metadata: Record<string, unknown>;
  page: UniversalPageSettings;
  pages: UniversalPage[];
  styles: Record<string, UniversalStyle>;
  accessibility: UniversalAccessibility;
  licenses: Array<Record<string, unknown>>;
  created_at: string;
  updated_at: string;
}

export interface RenderedElement {
  id: string;
  kind: string;
  text: string;
  spoken_text: string;
  concept_id: string | null;
  symbol_id: string | null;
  svg: string | null;
  image_asset: string | null;
  audio_asset: string | null;
  x_mm: number;
  y_mm: number;
  w_mm: number;
  h_mm: number;
  rotation: number;
  z: number;
  visible: boolean;
  locked: boolean;
  opacity: number;
  style: UniversalStyle;
  /// inline | block | wrap_left | wrap_right | front | behind | free
  disposition?: string;
  action: UniversalAction | null;
  link_page: string | null;
  group_id: string | null;
  cells: RenderedGridCell[];
  accessibility: UniversalAccessibility;
  metadata?: Record<string, unknown>;
}

export interface RenderedGridCell {
  id: string;
  row: number;
  column: number;
  row_span: number;
  column_span: number;
  text: string;
  spoken_text: string;
  symbol_id: string | null;
  concept_id: string | null;
  svg: string | null;
  image_asset: string | null;
  action: UniversalAction | null;
  hidden: boolean;
  missing_symbol?: boolean;
  x_mm: number;
  y_mm: number;
  w_mm: number;
  h_mm: number;
  style: UniversalStyle;
  metadata?: Record<string, unknown> | null;
}

export interface RenderedPage {
  id: string;
  title: string;
  index: number;
  layout: string;
  width_mm: number;
  height_mm: number;
  background: string;
  is_home: boolean;
  elements: RenderedElement[];
}

export interface RenderedDocument {
  id: string;
  title: string;
  kind: string;
  schema_version: number;
  pages: RenderedPage[];
  warnings: string[];
}

/** Elemento selezionato nell'editor universale, condiviso con il pannello laterale. */
export interface UniversalElementSelection {
  styleTargets: { id: string; label: string; reason: string }[];
  pageId: string;
  element: UniversalElement;
  rendered: RenderedElement;
  cell: UniversalGridCell | null;
  is_text_page: boolean;
  page_width_mm: number;
  page_height_mm: number;
}

export interface StyleReview {
  before_svg: string;
  svg: string;
  changes: { id: string }[];
  apply: () => Promise<void>;
}

export interface DocumentApplyResult {
  document: UniversalDocument;
  rendered: RenderedDocument;
  changed: number;
}

/// Configurazione del foglio di pregrafismo. Corrisponde a
/// `trace::TraceConfig` in Rust; le misure sono in millimetri.
export interface TraceConfig {
  text: string;
  title: string;
  font_family: string;
  width_mm: number;
  height_mm: number;
  font_size_mm: number;
  dot_radius_mm: number;
  dot_spacing_mm: number;
  outline_mm: number;
  dashed_outline: boolean;
  color: string;
  guides: boolean;
  uppercase: boolean;
  margin_mm: number;
}

export interface LibraryEntry {
  id: string;
  title: string;
  category: string;
  description: string;
  source_type: string;
  kind: string;
  pages: number;
  elements: number;
  interactive: boolean;
  missing_symbols?: number;
  path: string;
  preview?: string;
  category_id?: string;
  subcategory_id?: string;
  subcategory?: string;
  audience?: string;
  objective?: string;
  tags?: string[];
  complexity?: string;
  needs_symbols?: boolean;
  printable?: boolean;
  customizable?: boolean;
  featured?: boolean;
}

export interface CatalogClassification {
  category_id: string;
  category: string;
  subcategory_id: string;
  subcategory: string;
  audience: string;
  objective: string;
  tags: string[];
  complexity: string;
  needs_symbols: boolean;
  printable: boolean;
  interactive: boolean;
  formats: string[];
}

export interface CatalogItem extends LibraryEntry {
  activity?: { family_id: string | null; label: string; support: string | null;
    editorial: boolean; paths: string[]; related: string[] };
  classification: CatalogClassification;
  preview_svg?: string;
}

export interface CatalogSubcategory {
  id: string;
  name: string;
  description: string;
  count: number;
}

export interface CatalogCategory {
  id: string;
  name: string;
  description: string;
  count: number;
  subcategories: CatalogSubcategory[];
}

export interface CatalogOverview {
  total: number;
  categories: CatalogCategory[];
  audiences: Record<string, number>;
  interactive: number;
  printable: number;
  needs_symbols: number;
}

export interface CatalogQuery {
  family_id?: string;
  support?: string;
  query?: string;
  category?: string;
  subcategory?: string;
  audience?: string;
  interactive?: boolean;
  printable?: boolean;
  needs_symbols?: boolean;
  source_type?: string;
  sort?: string;
  offset?: number;
  limit?: number;
}

export interface CatalogPage {
  total: number;
  offset: number;
  limit: number;
  items: CatalogItem[];
}

export interface LibraryQualityIssue {
  package_id: string;
  page_id: string | null;
  element_id: string | null;
  cell_id: string | null;
  document_id: string;
  severity: "errore" | "avviso" | string;
  code: string;
  message: string;
}

export interface LibraryQualityReport {
  affected_pages: number;
  affected_positions: number;
  by_code: Record<string, number>;
  documents: number;
  valid: number;
  errors: number;
  warnings: number;
  by_category: Array<{ category: string; documents: number; errors: number; warnings: number }>;
  issues: LibraryQualityIssue[];
  issues_total?: number;
  generated_at: string;
}

export interface LibraryManifest {
  version: number;
  generated_at: string;
  entries: LibraryEntry[];
  report: Record<string, unknown>;
}

export interface OpenedUniversalDocument {
  document: UniversalDocument;
  path: string;
}

export interface DeveloperStatus {
  transactional: boolean;
  enabled: boolean;
  resources_dir: string;
  manifest_path: string;
}

export interface DeveloperDocument {
  id: string;
  title: string;
  path: string;
  source_type: string;
  kind: string;
  pages: number;
  elements: number;
  missing_symbols: number;
  category_id: string;
  subcategory_id: string;
  subcategory: string;
}

export interface DeveloperPackage {
  id: string;
  name: string;
  description: string;
  count: number;
  documents: DeveloperDocument[];
}

export interface DeveloperSaveResult {
  path: string;
  entry: LibraryEntry;
}

export interface DeveloperReview {
  revision: string;
  title: string;
  previous_title: string | null;
  pages: number;
  elements: number;
  warnings: unknown[];
  page_svgs: string[];
  path: string;
}

export type UniversalCommand = Record<string, unknown> & { op: string };

export interface FreeBoardCell {
  id: string;
  label: string;
  svg: string | null;
  image?: string | null;
  symbolId: string | null;
  conceptId: string | null;
  approximate: boolean;
}

/** Contenuto del foglio libero, salvato dentro una specifica di layout. */
export interface FreeBoardData {
  title: string;
  columns: number;
  cells: FreeBoardCell[];
}

export interface LayoutAction {
  type: "append" | "speak" | "navigate" | "back" | "home" | "clear" | string;
  target_page?: number | null;
}

export interface LayoutElementSpec {
  id: string;
  kind: "symbol" | "text" | "label" | "checkbox" | "box" | string;
  label: string;
  concept_id?: string | null;
  symbol_id?: string | null;
  svg?: string | null;
  image?: string | null;
  page?: number;
  row?: number;
  column?: number;
  row_span?: number;
  column_span?: number;
  hidden?: boolean;
  locked?: boolean;
  spoken_text?: string | null;
  action?: LayoutAction | null;
}

export interface LayoutAccessibility {
  large_symbols: boolean;
  high_contrast: boolean;
}

export interface LayoutSpecification {
  schema_version: number;
  document_type: string;
  title: string;
  page: LayoutPageSpec;
  layout: LayoutGridSpec;
  elements: LayoutElementSpec[];
  accessibility: LayoutAccessibility;
}

export interface PlacedElement {
  id: string;
  kind: string;
  label: string;
  concept_id: string | null;
  symbol_id: string | null;
  svg: string | null;
  image: string | null;
  hidden: boolean;
  locked: boolean;
  spoken_text: string | null;
  action: LayoutAction | null;
  x_mm: number;
  y_mm: number;
  w_mm: number;
  h_mm: number;
  font_mm: number;
}

export interface LayoutPage {
  index: number;
  width_mm: number;
  height_mm: number;
  elements: PlacedElement[];
}

export interface LayoutDocument {
  spec: LayoutSpecification;
  pages: LayoutPage[];
  notes: string[];
}

/// Operazioni validate: le stesse per il comando manuale e per la richiesta in
/// linguaggio naturale. Gli elementi bloccati vengono rifiutati dal backend.
export type LayoutOperation =
  | { type: "set_page_orientation"; value: string }
  | { type: "set_page_size"; value: string }
  | { type: "set_margin"; value_mm: number }
  | { type: "set_grid_columns"; value: number }
  | { type: "set_grid_rows"; value: number }
  | { type: "set_gap"; value_mm: number }
  | { type: "set_large_symbols"; value: boolean }
  | { type: "set_title"; value: string }
  | { type: "move_element"; id: string; row: number; column: number }
  | { type: "move_element_to_page"; id: string; page: number }
  | { type: "hide_element"; id: string; hidden: boolean }
  | { type: "lock_element"; id: string; locked: boolean }
  | { type: "distribute_pages"; pages: number };

export interface LayoutEditResult {
  spec: LayoutSpecification;
  pages: LayoutPage[];
  notes: string[];
  operations: string[];
}

/// Anteprima di un file selezionato per l'importazione.
export interface ImportPreviewEntry {
  path: string;
  relative_path: string;
  original_name: string;
  suggested_lemma: string;
  format: string;
  supported: boolean;
  reason: string | null;
  duplicate: boolean;
  width: number | null;
  height: number | null;
  checksum: string | null;
  preview: string | null;
}

export interface ImportPreview {
  suggested_collection: string;
  root: string | null;
  entries: ImportPreviewEntry[];
  total: number;
  supported: number;
  duplicates: number;
  truncated: boolean;
  warnings: string[];
}

export interface ImportItemInput {
  path: string;
  lemma: string;
  collection: string | null;
  category: string | null;
  synonyms: string[];
  relative_path: string | null;
  original_name: string | null;
}

export interface ImportLicense {
  name: string | null;
  url: string | null;
  author: string | null;
  source_url: string | null;
  commercial_ok: boolean;
}

export interface ImportOutcome {
  path: string;
  symbol_id: string | null;
  status: "imported" | "duplicate" | "failed";
  reason: string | null;
}

export interface ImportReport {
  imported: number;
  skipped: number;
  failed: number;
  items: ImportOutcome[];
  warnings: string[];
}

export interface CollectionInfo {
  id: string;
  name: string;
  description: string | null;
  symbols: number;
  updated_at: string;
}

export interface OnlineResult {
  explicit?: boolean;
  provider: string;
  id: string;
  title: string;
  thumbnail_url: string | null;
  image_url: string;
  page_url: string | null;
  mime: string;
  width: number | null;
  height: number | null;
  author: string | null;
  license: string;
  license_url: string | null;
  source: string;
  commercial_ok: boolean;
  kind: "pittogramma" | "fotografia";
}

export interface OnlineResponse {
  provider: string;
  query: string;
  results: OnlineResult[];
  cached: boolean;
  warnings: string[];
}

export interface OnlineCustomProvider {
  id: string;
  name: string;
  search_url: string;
  enabled: boolean;
  note: string;
}

export interface OnlineProviderInfo {
  id: string;
  name: string;
  enabled: boolean;
  note: string;
}

export type DocumentOperation =
  | { type: "set_uppercase"; value: boolean }
  | { type: "scale_font_size"; factor: number }
  | { type: "set_font_size"; value: number }
  | { type: "scale_symbol_size"; factor: number }
  | { type: "set_symbol_gap"; value: number }
  | { type: "set_chip_border_color"; value: string }
  | { type: "set_alignment"; value: "left" | "center" | "right" | "justify" }
  | { type: "insert_table"; rows: number; columns: number }
  | { type: "add_table_row" }
  | { type: "add_table_column" }
  | { type: "generate_board"; prompt: string };

export interface DocumentEditPlan {
  operations: DocumentOperation[];
  descriptions: string[];
  warnings: string[];
  source: string;
}

export interface CliRunResult {
  ok: boolean;
  stdout: string;
  stderr: string;
  json: unknown;
  binary: string;
}

export interface Profile {
  id: string;
  name: string;
  avatar: string;
  age_theme: string;
  editor_level: number;
  features: string[];
  voice: Record<string, unknown>;
  accessibility: Record<string, unknown>;
  navigation: Record<string, unknown>;
  created_at: string;
  updated_at: string;
}

export interface ProfileBoard {
  profileId: string;
  boardId: string;
  position: number;
  enabled: boolean;
  title: string;
  description: string;
  pages: number;
}

export interface BoardMeta {
  id: string;
  title: string;
  description: string;
  ageTheme: string;
  pages: number;
  cells: number;
}

export interface BoardAction {
  type: string;
  targetPageId?: string | null;
}

export interface BoardCell {
  id: string;
  label: string;
  symbolLabel: string;
  spokenText: string;
  action: BoardAction | null;
  symbolId?: string | null;
  svg?: string | null;
  image_asset?: string | null;
  approximate?: boolean;
}

export interface BoardPage {
  id: string;
  title: string;
  cells: BoardCell[];
}

export interface BoardSystem {
  id: string;
  title: string;
  description: string;
  ageTheme: string;
  rootPageId: string;
  pages: BoardPage[];
}

export interface AssetEvidence {
  author: string; holder: string; source: string; license: string;
  license_url: string; constraints: string; modifications: string;
}
export interface AssetReview {
  document_id: string; asset: string; sha256: string;
  note: string; evidence: AssetEvidence | null;
}
export interface RightsReport {
  catalog: number; missing: number; unique: number; stale: number;
  counts: Record<string,number>;
  documents: {id:string; package_id:string; count:number}[];
  items: (Pick<AssetReview,"document_id"|"asset"|"sha256"> & {
    kind:"ambiguous"|"exact"|"unmatched"; status:"pending"|"blocked"|"documented";
    record:AssetReview|null; names:string[]; candidates:number[]; core_hint:string|null;
  })[];
}
