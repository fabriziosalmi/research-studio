export interface ReviewDiffSummary {
  linesAdded: number;
  linesRemoved: number;
  numbersAdded: string[];
  numbersRemoved: string[];
  changedSample: Array<{ kind: "add" | "rem"; text: string }>;
}

function extractNumbers(text: string): Set<string> {
  const out = new Set<string>();
  const matches = text.match(/\b\d+(?:[.,]\d+)?%?\b/g) ?? [];
  for (const m of matches) {
    if (m.length >= 2) out.add(m);
  }
  return out;
}

export function diffReviews(older: string, newer: string): ReviewDiffSummary {
  const oldLines = older
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);
  const newLines = newer
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);

  const oldSet = new Set(oldLines);
  const newSet = new Set(newLines);

  const removed = oldLines.filter((l) => !newSet.has(l));
  const added = newLines.filter((l) => !oldSet.has(l));

  const oldNums = extractNumbers(older);
  const newNums = extractNumbers(newer);

  const numbersRemoved = [...oldNums].filter((n) => !newNums.has(n)).slice(0, 12);
  const numbersAdded = [...newNums].filter((n) => !oldNums.has(n)).slice(0, 12);

  const changedSample: Array<{ kind: "add" | "rem"; text: string }> = [];
  for (const line of removed.slice(0, 6)) {
    changedSample.push({ kind: "rem", text: line.slice(0, 140) });
  }
  for (const line of added.slice(0, 6)) {
    changedSample.push({ kind: "add", text: line.slice(0, 140) });
  }

  return {
    linesAdded: added.length,
    linesRemoved: removed.length,
    numbersAdded,
    numbersRemoved,
    changedSample,
  };
}
