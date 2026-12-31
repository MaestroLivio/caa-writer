import { api } from "./api";
import { explicitOnline, explicitSymbol, isExplicitContent } from "./content-filter";
import { classify, decisionUsable } from "./decision/client";
import { isNeuralMethod, rankMap, reorderByScores } from "./decision/ranking";
import type { Alternative, DocumentSettings } from "./types";

type SearchSettings = Pick<DocumentSettings, "pack_id" | "commercial_only" | "global_symbols" | "show_explicit_symbols" | "neural_context">;

export async function searchPanelPictograms(
  query: string,
  settings: SearchSettings,
  collection?: string | null,
  onLocal?: (items: Alternative[]) => void,
) {
  if (!settings.show_explicit_symbols && isExplicitContent(query)) {
    onLocal?.([]);
    return { local: [], remote: [] };
  }
  const searchLocal = api.searchSymbols(query, 60, 0, settings.pack_id, settings.commercial_only, collection)
    .then(({ items }) => {
      const local = items.filter((item) =>
        (settings.global_symbols || item.pack_id !== "globalsymbols") &&
        (settings.show_explicit_symbols || !explicitSymbol(item))
      );
      onLocal?.(local);
      return local;
    });
  const [local, remote] = await Promise.all([
    searchLocal,
    collection ? null : api.searchOnlinePictograms([query]).catch(() => null),
  ]);
  return {
    local,
    remote: (remote?.results ?? []).filter((item) =>
      item.kind === "pittogramma" &&
      (settings.global_symbols || item.provider !== "global-symbols") &&
      (!settings.commercial_only || item.commercial_ok) &&
      (settings.show_explicit_symbols || !explicitOnline(item))
    ),
  };
}

export async function rankPanelPictograms(
  query: string, items: Alternative[], horizon: boolean, cancelKey: string,
): Promise<Alternative[]> {
  if (!horizon || query.length < 3 || items.length < 2 || !(await decisionUsable())) return items;
  const response = await classify({
    task: "semantic_search_ranking",
    input: { text: query },
    candidates: items.slice(0, 24).map((item) => ({ id: item.symbol_id, label: item.meaning || item.label })),
    context: { cancel_key: cancelKey },
    options: { mode: "suggest", multi_label: false, priority: "low" },
  });
  return response?.status === "completed" && isNeuralMethod(response.metadata.method)
    ? reorderByScores(items, rankMap(response), null)
    : items;
}

export async function preparePanelPictogram(alternative: Alternative): Promise<Alternative> {
  if (alternative.image || alternative.svg) return alternative;
  const media = (await api.hydrateSymbols([alternative.symbol_id]))[alternative.symbol_id];
  if (!media) return alternative;
  return media.startsWith("data:") ? { ...alternative, image: media } : { ...alternative, svg: media };
}
