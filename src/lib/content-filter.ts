// Filtro dei contenuti espliciti/adulti per l'uso in classe.
// Non è un filtro linguistico generale: interviene solo su termini sessuali,
// anatomici espliciti e materiali per adulti. L'utente può riattivarli dalle
// impostazioni quando il contesto è appropriato.

import restrictedIds from "./explicit-arasaac.json" with { type: "json" };
import onlineTerms from "./explicit-online.json" with { type: "json" };

function normalize(value: string): string {
  return value
    .toLocaleLowerCase("it")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-z0-9]+/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

const explicitPatterns = [...new Set(onlineTerms.map(normalize))];

export function isExplicitContent(...values: Array<string | null | undefined>): boolean {
  // Le parole composte sono delimitate come le singole parole; non si uniscono
  // frammenti di campi diversi. Le etichette alimentari non descrivono anatomia umana.
  return values.some((value) => {
    if (!value) return false;
    const text = ` ${normalize(value)
      .replace(/\b(chicken|turkey|duck) breasts?\b/g, "$1")
      .replace(/\b(petto|seno) (di )?(pollo|tacchino|anatra)\b/g, "$3")} `;
    return explicitPatterns.some((term) => text.includes(` ${term} `));
  });
}

export function filterExplicit<T>(
  items: T[],
  textOf: (item: T) => Array<string | null | undefined>,
  includeExplicit: boolean,
): T[] {
  if (includeExplicit) return items;
  return items.filter((item) => !isExplicitContent(...textOf(item)));
}

// ID ARASAAC verificati nel repertorio locale 2.0.1. Le copie rinominate
// possono aver perso la descrizione originale, anche dopo la riapertura.
const restricted = new Set(restrictedIds);
type SymbolMetadata = {
  symbol_id?: string | null;
  concept_id?: string | null;
  label?: string | null;
  text?: string | null;
  spoken_text?: string | null;
  meaning?: string | null;
  source_url?: string | null;
};

function restrictedId(id?: string | null): boolean {
  const match = /^(?:arasaac\.picto\.|picto_)(\d+)(?:\.(?:png|svg|b64))?$/i.exec(id ?? "");
  if (match) return restricted.has(Number(match[1]));
  return !!id?.startsWith("caa.pair.") && id.slice(9).split(".").some(n => restricted.has(Number(n)));
}

export function explicitSymbol(item: SymbolMetadata): boolean {
  const source = item.source_url?.match(/^https?:\/\/(?:static\.)?arasaac\.org\/pictograms\/(\d+)(?:[/?#]|$)/i);
  return restrictedId(item.symbol_id) || (!!source && restricted.has(Number(source[1]))) ||
    isExplicitContent(item.label, item.text, item.spoken_text, item.meaning, item.symbol_id, item.concept_id);
}

export function explicitToken(token: SymbolMetadata & {
  surface: string;
  lemma?: string | null;
  caption?: string | null;
  symbol_label?: string | null;
  concept_label?: string | null;
  composition?: readonly SymbolMetadata[] | null;
  alternatives?: readonly (SymbolMetadata & { neural?: boolean })[] | null;
}): boolean {
  return explicitSymbol(token) ||
    isExplicitContent(token.surface, token.lemma, token.caption, token.symbol_label, token.concept_label) ||
    !!token.composition?.some(explicitSymbol) ||
    (!!token.symbol_id && !!token.alternatives?.some(item =>
      item.symbol_id === token.symbol_id && explicitSymbol(item)));
}

export function explicitOnline(item: {
  id: string; provider: string; title: string; source: string;
  explicit?: boolean; page_url?: string | null;
}): boolean {
  return !!item.explicit || (item.provider === "arasaac" && restricted.has(Number(item.id))) ||
    isExplicitContent(item.title, item.source, item.page_url);
}
