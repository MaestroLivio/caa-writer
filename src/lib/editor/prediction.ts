import lexicon from "../../../resources/dictionaries/it-core.json";

export const predictionModifiers = [
  { id: "ctrl", label: "Ctrl" },
  { id: "alt", label: "Alt" },
  { id: "ctrl-shift", label: "Ctrl+Maiusc" },
  { id: "alt-shift", label: "Alt+Maiusc" },
] as const;

export type PredictionModifier = (typeof predictionModifiers)[number]["id"];

export function predictionShortcut(event: KeyboardEvent, modifier: PredictionModifier): number {
  const digit = /^(?:Digit|Numpad)([1-3])$/.exec(event.code);
  if (
    !digit || event.metaKey || event.isComposing || event.getModifierState("AltGraph") ||
    event.ctrlKey !== modifier.startsWith("ctrl") ||
    event.altKey !== modifier.startsWith("alt") ||
    event.shiftKey !== modifier.endsWith("shift")
  ) return -1;
  return Number(digit[1]) - 1;
}

export const wordKey = (word: string) => word.normalize("NFC").toLocaleLowerCase("it");
const words = (text: string) => text.match(/[\p{L}\p{M}]+(?:['’\-][\p{L}\p{M}]+)*/gu) ?? [];
const dictionary = [
  ...lexicon.lemmas.map(({ lemma }) => lemma),
  ...Object.keys(lexicon.irregular),
  ...Object.values(lexicon.domains).flat(),
];

export function predictionWords(prefix: string, context: string, labels: string[] = []): string[] {
  const key = wordKey(prefix);
  return [...new Set([...words(context).reverse(), ...labels, ...dictionary].map(wordKey))]
    .filter((word) => word.length > key.length && word.startsWith(key) && words(word)[0] === word)
    .slice(0, 5);
}
