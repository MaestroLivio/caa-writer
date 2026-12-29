import type { RenderedDocument, RenderedElement, RenderedGridCell } from "../types";

type Item = RenderedElement | RenderedGridCell;
export type PlayState = {
  index: number;
  history: number[];
  toggled: string[];
  marks?: Record<number, string[]>;
  feedback: { ok: boolean; text: string } | null;
  message: { id: string; text: string; svg: string | null }[];
};

// Le celle e i pittogrammi senza azione esplicita compongono la frase.
// Titoli, righe e segnaposti da stampare restano leggibili ma non attivabili.
export function playable(item: Item): boolean {
  if ("cells" in item && item.cells?.length) return false;
  if (item.action?.type) return true;
  if ("kind" in item && !["symbol","button","card"].includes(item.kind)) return false;
  return Boolean(item.text?.trim() || item.spoken_text?.trim() || item.symbol_id || item.svg || item.image_asset);
}

export function playLabel(item: Item): string {
  return item.text?.trim() || item.spoken_text?.trim() ||
    ("accessibility" in item && item.accessibility?.label?.trim()) || "";
}

export function readingSequence(elements: RenderedElement[]) {
  const rank = (e: RenderedElement) => Number(e.metadata?.reading_order) || Infinity;
  return [...elements].sort((a,b) => rank(a) - rank(b));
}

// Solo stato locale. L'eventuale richiesta vocale è gestita dal chiamante.
export function play(doc: RenderedDocument, state: PlayState, item: Item, key: string) {
  const next = { ...state, speech: "", notice: "" };
  if (!playable(item)) return next;
  const action = item.action;
  const text = item.spoken_text || item.text || ("accessibility" in item && item.accessibility?.label) || "";
  const type = action?.type || "append";
  if (action?.url || action?.target_document || type === "open_document") {
    next.notice = "Azione esterna disattivata in prova.";
    return next;
  }
  switch (type) {
    case "home":
    case "navigate":
    case "back": {
      const index = type === "back" ? state.history[state.history.length - 1] :
        doc.pages.findIndex(p => type === "home" ? p.is_home : p.id === action?.target_page);
      if (index === undefined || !doc.pages[index]) {
        next.notice = "Pagina di destinazione assente.";
        break;
      }
      next.index = index;
      next.history = type === "back" ? state.history.slice(0,-1) : [...state.history,state.index];
      next.feedback = null;
      next.toggled = state.marks?.[index] ?? [];
      break;
    }
    case "toggle": {
      const group = item.metadata?.group;
      const remove = new Set([key]);
      if (group) for (const e of doc.pages[state.index].elements) {
        if (e.metadata?.group === group) remove.add(e.id);
        for (const c of e.cells ?? []) if (c.metadata?.group === group) remove.add(e.id + "/" + c.id);
      }
      const remaining = state.toggled.filter(id => !remove.has(id));
      const uncheck = item.metadata?.checklist === true && state.toggled.includes(key);
      next.toggled = uncheck ? remaining : [...remaining, key];
      next.marks = {...state.marks, [state.index]: next.toggled};
      const ok = item.metadata?.correct;
      const feedback = String(item.metadata?.feedback || text);
      next.feedback = typeof ok === "boolean" ? {ok,text:(ok ? "Corretto · " : "Riprova · ") + feedback} : null;
      next.speech = uncheck ? "Spunta rimossa. " + text : item.spoken_text || "";
      break;
    }
    case "speak": next.speech = text; break;
    case "append": next.message = [...state.message,{id: String(Number(state.message[state.message.length-1]?.id ?? -1)+1),text,svg:item.svg ?? null}]; break;
    case "clear": next.message = []; break;
    default: next.notice = "Azione non disponibile.";
  }
  return next;
}
