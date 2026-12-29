import type { KbItem } from "./types";

const STOPWORDS = new Set([
  "the", "and", "for", "with", "that", "this", "from", "are", "was", "were",
  "have", "has", "not", "but", "into", "about", "using", "based", "analysis",
  "del", "della", "dei", "degli", "nel", "nella", "con", "per", "una", "uno",
  "che", "non", "sono", "alla", "sul", "sulla", "tra", "fra", "come", "dalla",
]);

function tokenize(text: string): Set<string> {
  const words = text
    .toLowerCase()
    .replace(/[^a-z0-9àèéìòù]+/gi, " ")
    .split(" ")
    .filter((w) => w.length >= 4 && !STOPWORDS.has(w));
  return new Set(words);
}

export function suggestRelevantKbIds(
  contextQuery: string,
  items: KbItem[],
  topK = 5
): string[] {
  const qTokens = tokenize(contextQuery);
  if (qTokens.size === 0 || items.length === 0) return [];

  const scored = items
    .map((item) => {
      const hay = `${item.title} ${item.venue ?? ""} ${item.abstract_text ?? ""} ${item.authors.join(" ")}`;
      const tokens = tokenize(hay);
      let score = 0;
      for (const tok of qTokens) {
        if (tokens.has(tok)) score += 1;
      }
      return { id: item.id, score, year: item.year ?? 0 };
    })
    .filter((entry) => entry.score > 0)
    .sort((a, b) => b.score - a.score || b.year - a.year);

  return scored.slice(0, topK).map((s) => s.id);
}
