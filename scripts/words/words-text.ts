// U5's rule (the owner, 2026-12-01; `docs/lessons.md`, "All workstreams"): every visible word goes through the glossary
// and the `common` namespace for shared labels, and the French says « tu » (ADR 0031). `main` said Route, Trajet and
// Parcours for one thing and mixed « tu » and « vous », and `next` had begun to: `bun run rules` refuses a synonym the
// glossary forbids, a « vous » in French, and a short label written under two keys rather than once in `common`.

/** A locale file's words: nested objects of strings, as `src/i18n/locales/<language>/<area>.json` holds them. */
export type Words = { [key: string]: string | Words };

/** One notion of the glossary: the word each language says for it, and the words it never says. */
export interface Notion {
  notion: string;
  /** Why the word was chosen, when someone could hesitate. */
  why?: string;
  words: Record<string, string>;
  forbidden: Record<string, string[]>;
}

/** A word refused: where, what, and the rule it breaks. */
export interface Refused {
  language: string;
  /** The key, `<area>.<path>`. */
  key: string;
  text: string;
  reason: string;
}

// The areas whose words are data rather than labels: the nodes' sentences, the bundled blueprints' and the blocks' settings, read
// by keys built at run time, which `common` cannot serve.
const DATA_AREAS = new Set(["nodes", "given", "blocks"]);

// A short label, the kind written once in `common`: three words at most and no interpolation; a sentence stays its
// context's, where the same text may later change on its own.
const SHORT_WORDS = 3;

// A value that only nests another key (`$t(common.zone)`), as a key read at run time points at `common`.
const NESTED = /^\$t\([\w.-]+\)$/;

// The words French says to « vous » the player, and the « -ez » of its imperatives (« Lancez », « mettez »); the words
// ending so that are not a verb are listed.
const VOUS = /(?<![\p{L}\p{N}_])(?:vous|votre|vos|veuillez)(?![\p{L}\p{N}_])/iu;
// The other languages' formal address, which the interface never uses (the owner, 2026-12-01: « du », « tú » and
// « você », as the French « tu »): German's capitalised « Sie » and its forms, Spanish's « usted », Portuguese's « o
// senhor ». German's are told by their capital, a « sie » for « they » being lower case inside a sentence; one that
// opens a sentence (« Sie wurde gelöscht. ») is capitalised too and refused alike, so the German says it otherwise.
const FORMAL: Record<string, { pattern: RegExp; informal: string }> = {
  de: { pattern: /(?<![\p{L}\p{N}_])(?:Sie|Ihnen|Ihr|Ihre|Ihren|Ihrem|Ihrer|Ihres)(?![\p{L}\p{N}_])/u, informal: "du" },
  es: { pattern: /(?<![\p{L}\p{N}_])(?:usted|ustedes)(?![\p{L}\p{N}_])/iu, informal: "tú" },
  pt: {
    pattern: /(?<![\p{L}\p{N}_])(?:o senhor|a senhora|os senhores|as senhoras|vós)(?![\p{L}\p{N}_])/iu,
    informal: "você",
  },
};
const EZ = /(?<![\p{L}\p{N}_])\p{L}+ez(?![\p{L}\p{N}_])/giu;
const NOT_A_VERB = new Set(["chez", "assez", "nez", "rez"]);

/** Whether a glossary's entry has the shape of a notion: its name, and words and forbidden words by language. */
export function isNotion(value: unknown): value is Notion {
  const byLanguage = (field: unknown, each: (one: unknown) => boolean) =>
    typeof field === "object" && field !== null && Object.values(field).every(each);
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const notion = value as Record<string, unknown>;
  return (
    typeof notion["notion"] === "string" &&
    byLanguage(notion["words"], (word) => typeof word === "string") &&
    byLanguage(notion["forbidden"], (words) => Array.isArray(words) && words.every((word) => typeof word === "string"))
  );
}

/** Every string of `words`, by its dotted key under `prefix`. */
export function flatWords(words: Words, prefix: string): [string, string][] {
  return Object.entries(words).flatMap(([key, value]): [string, string][] =>
    typeof value === "string" ? [[`${prefix}.${key}`, value]] : flatWords(value, `${prefix}.${key}`),
  );
}

/** A text as the player reads it: its interpolations (`{{count}}`) and nested keys left out. */
function read(text: string): string {
  return text.replace(/\{\{[^}]*\}\}/g, " ").replace(/\$t\([^)]*\)/g, " ");
}

function escaped(word: string): string {
  return word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** The synonyms the glossary forbids, found in `language`'s words, a plural in « s » or « x » counting. */
export function forbiddenSynonyms(glossary: Notion[], language: string, words: [string, string][]): Refused[] {
  const refused: Refused[] = [];
  for (const notion of glossary) {
    for (const forbidden of notion.forbidden[language] ?? []) {
      const pattern = new RegExp(`(?<![\\p{L}\\p{N}_-])${escaped(forbidden)}[sx]?(?![\\p{L}\\p{N}_-])`, "iu");
      for (const [key, text] of words) {
        if (pattern.test(read(text))) {
          const said = notion.words[language] ?? notion.notion;
          refused.push({ language, key, text, reason: `« ${forbidden} » for ${notion.notion}: say « ${said} »` });
        }
      }
    }
  }
  return refused;
}

/**
 * The words of `language` that address the player formally: French's « vous » and its imperatives in « -ez » (ADR
 * 0031), German's « Sie », Spanish's « usted », Portuguese's « o senhor »; English has no register to check.
 */
export function registerSlips(language: string, words: [string, string][]): Refused[] {
  const formal = FORMAL[language];
  if (language !== "fr" && formal === undefined) {
    return [];
  }
  return words.flatMap(([key, text]) => {
    const shown = read(text);
    const slip =
      language === "fr"
        ? (VOUS.exec(shown)?.[0] ??
          [...shown.matchAll(EZ)].map((match) => match[0]).find((word) => !NOT_A_VERB.has(word.toLowerCase())))
        : formal?.pattern.exec(shown)?.[0];
    const informal = language === "fr" ? "tu" : (formal?.informal ?? "");
    return slip === undefined
      ? []
      : [{ language, key, text, reason: `« ${slip} » is formal: the interface says « ${informal} » (ADR 0031)` }];
  });
}

/**
 * The short labels written under two keys or more with the same text in every language, which belong once in
 * `common`: by English's text, each group's keys. A label alike in English only, such as « Open » for « Ouvrir » and
 * « Ouvert », is two words, not one.
 */
export function duplicatedLabels(byLanguage: Record<string, [string, string][]>): string[][] {
  const languages = Object.keys(byLanguage).sort();
  const texts = new Map<string, Map<string, string>>();
  for (const language of languages) {
    for (const [key, text] of byLanguage[language] ?? []) {
      if (!texts.has(key)) {
        texts.set(key, new Map());
      }
      texts.get(key)?.set(language, text);
    }
  }
  const groups = new Map<string, string[]>();
  for (const [key, byText] of texts) {
    const english = byText.get("en");
    const area = key.split(".")[0] ?? "";
    if (
      english === undefined ||
      DATA_AREAS.has(area) ||
      NESTED.test(english) ||
      english.includes("{{") ||
      english.trim().split(/\s+/).length > SHORT_WORDS
    ) {
      continue;
    }
    const same = JSON.stringify(languages.map((language) => byText.get(language) ?? null));
    groups.set(same, [...(groups.get(same) ?? []), key]);
  }
  return [...groups.values()].filter((keys) => keys.length > 1).map((keys) => keys.sort());
}
