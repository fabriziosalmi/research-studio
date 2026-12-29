import { en, type TranslationDict } from "./en";
import { it } from "./it";

export type Locale = "en" | "it";

export const dictionaries: Record<Locale, TranslationDict> = { en, it };

export function detectSystemLocale(osLocale?: string | null): Locale {
  const candidates = [
    osLocale ?? "",
    typeof navigator !== "undefined" ? navigator.language : "",
    typeof navigator !== "undefined" && navigator.languages?.length
      ? navigator.languages[0]
      : "",
  ];
  for (const raw of candidates) {
    const norm = raw.trim().toLowerCase();
    if (!norm) continue;
    if (norm.startsWith("it")) return "it";
    if (norm.startsWith("en")) return "en";
  }
  return "en";
}

export function resolveLocale(
  savedLanguage?: string | null,
  osLocale?: string | null
): Locale {
  if (savedLanguage === "it" || savedLanguage === "en") {
    return savedLanguage;
  }
  return detectSystemLocale(osLocale);
}

export function fmt(
  template: string,
  vars: Record<string, string | number>
): string {
  return Object.entries(vars).reduce(
    (acc, [key, value]) => acc.split(`{${key}}`).join(String(value)),
    template
  );
}
