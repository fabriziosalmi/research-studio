export type LintSeverity = "error" | "warning" | "info";

export interface LintIssue {
  id: string;
  rule: "duplicate_word" | "typo" | "spacing" | "brackets" | "wordy" | "long_sentence";
  severity: LintSeverity;
  line: number;
  snippet: string;
  suggestion: string;
}

const COMMON_TYPOS: Record<string, string> = {
  teh: "the",
  recieve: "receive",
  seperate: "separate",
  occured: "occurred",
  occuring: "occurring",
  definately: "definitely",
  enviroment: "environment",
  independant: "independent",
  comparision: "comparison",
  existance: "existence",
  goverment: "government",
  implementaion: "implementation",
  perfomance: "performance",
  refrence: "reference",
  calcuation: "calculation",
  temperture: "temperature",
  nucler: "nuclear",
  radiaton: "radiation",
  analyis: "analysis",
  experiement: "experiment",
  measurment: "measurement",
  simmulation: "simulation",
  effeciency: "efficiency",
  stabillity: "stability",
  equilibirum: "equilibrium",
  coefficent: "coefficient",
  probablity: "probability",
  uncerainty: "uncertainty",
  consistant: "consistent",
  revelant: "relevant",
  accomodate: "accommodate",
  untill: "until",
  wich: "which",
  becuase: "because",
  thier: "their",
  abotu: "about",
};

const WORDY_PHRASES: Array<[RegExp, string]> = [
  [/\bin order to\b/gi, "to"],
  [/\bdue to the fact that\b/gi, "because"],
  [/\bat this point in time\b/gi, "now"],
  [/\ba large number of\b/gi, "many"],
  [/\bin the event that\b/gi, "if"],
];

export function lintEnglishText(text: string): LintIssue[] {
  if (!text.trim()) return [];
  const issues: LintIssue[] = [];
  const lines = text.split("\n");

  lines.forEach((rawLine, idx) => {
    const lineNum = idx + 1;
    const trimmed = rawLine.trim();
    if (!trimmed || trimmed.startsWith("```") || trimmed.startsWith("|")) {
      return;
    }

    // 1. Repeated adjacent words (case-insensitive)
    const dupRegex = /\b([a-zA-Z]{2,})\s+\1\b/gi;
    let m: RegExpExecArray | null;
    while ((m = dupRegex.exec(rawLine)) !== null) {
      issues.push({
        id: `dup-${lineNum}-${m.index}`,
        rule: "duplicate_word",
        severity: "error",
        line: lineNum,
        snippet: m[0],
        suggestion: `Remove repeated "${m[1]}"`,
      });
    }

    // 2. Common typos
    const wordRegex = /\b[a-zA-Z]{3,}\b/g;
    while ((m = wordRegex.exec(rawLine)) !== null) {
      const lower = m[0].toLowerCase();
      if (lower in COMMON_TYPOS) {
        issues.push({
          id: `typo-${lineNum}-${m.index}`,
          rule: "typo",
          severity: "error",
          line: lineNum,
          snippet: m[0],
          suggestion: `Replace with "${COMMON_TYPOS[lower]}"`,
        });
      }
    }

    // 3. Double spaces (ignoring indentation) or space before punctuation
    const contentOnly = rawLine.trimStart();
    if (/ {2,}/.test(contentOnly)) {
      issues.push({
        id: `sp-${lineNum}-dbl`,
        rule: "spacing",
        severity: "warning",
        line: lineNum,
        snippet: "multiple spaces",
        suggestion: "Collapse to a single space",
      });
    }
    if (/\s+[,.;:!?]/.test(contentOnly)) {
      issues.push({
        id: `sp-${lineNum}-punct`,
        rule: "spacing",
        severity: "warning",
        line: lineNum,
        snippet: "space before punctuation",
        suggestion: "Remove space before punctuation",
      });
    }

    // 4. Wordy academic filler
    for (const [pattern, replacement] of WORDY_PHRASES) {
      const found = rawLine.match(pattern);
      if (found) {
        issues.push({
          id: `wordy-${lineNum}-${replacement}`,
          rule: "wordy",
          severity: "info",
          line: lineNum,
          snippet: found[0],
          suggestion: `Consider "${replacement}"`,
        });
      }
    }

    // 5. Long sentences (> 42 words)
    const sentences = trimmed.split(/(?<=[.!?])\s+/);
    for (const sentence of sentences) {
      const words = sentence.split(/\s+/).filter(Boolean);
      if (words.length > 42) {
        issues.push({
          id: `long-${lineNum}-${words.length}`,
          rule: "long_sentence",
          severity: "info",
          line: lineNum,
          snippet: `${words.slice(0, 6).join(" ")}... (${words.length}w)`,
          suggestion: "Split sentence for readability",
        });
      }
    }
  });

  // 6. Unbalanced brackets/parentheses across document
  const pairs: Array<[string, string, string]> = [
    ["(", ")", "parentheses"],
    ["[", "]", "square brackets"],
    ["{", "}", "braces"],
  ];
  for (const [open, close, name] of pairs) {
    let balance = 0;
    for (const ch of text) {
      if (ch === open) balance += 1;
      else if (ch === close) balance -= 1;
    }
    if (balance !== 0) {
      issues.push({
        id: `br-${name}`,
        rule: "brackets",
        severity: "error",
        line: 0,
        snippet: name,
        suggestion: `Unbalanced ${name} (${balance > 0 ? `+${balance} unclosed` : `${balance} extra closing`})`,
      });
    }
  }

  return issues.slice(0, 40);
}

export function autoFixEnglishText(text: string): string {
  const fixedLines = text.split("\n").map((line) => {
    if (line.trimStart().startsWith("|") || line.trimStart().startsWith("```")) {
      return line;
    }
    const indentLen = line.length - line.trimStart().length;
    const indent = line.slice(0, indentLen);
    let body = line.slice(indentLen);

    // Collapse double spaces
    body = body.replace(/ {2,}/g, " ");
    // Remove space before punctuation
    body = body.replace(/\s+([,.;:!?])/g, "$1");
    // Remove adjacent repeated words
    body = body.replace(/\b([a-zA-Z]{2,})\s+\1\b/gi, "$1");
    // Fix common typos preserving leading uppercase
    body = body.replace(/\b[a-zA-Z]{3,}\b/g, (word) => {
      const lower = word.toLowerCase();
      if (!(lower in COMMON_TYPOS)) return word;
      const repl = COMMON_TYPOS[lower];
      if (word[0] === word[0].toUpperCase()) {
        return repl[0].toUpperCase() + repl.slice(1);
      }
      return repl;
    });

    return indent + body;
  });

  return fixedLines.join("\n");
}
