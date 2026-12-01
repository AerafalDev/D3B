// U5's rule: no synonym the glossary forbids, no « vous » in French, no short label under two keys rather than once in
// `common` (scripts/words/words-text.ts). Prints each one and exits 1, or exits 0; exits 2 when it cannot read the files.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  duplicatedLabels,
  flatWords,
  forbiddenSynonyms,
  isNotion,
  type Notion,
  type Refused,
  registerSlips,
  type Words,
} from "./words-text.ts";

const LOCALES = "src/i18n/locales";
const GLOSSARY = "src/i18n/glossary.json";

let glossary: Notion[];
const byLanguage: Record<string, [string, string][]> = {};
try {
  glossary = JSON.parse(readFileSync(GLOSSARY, "utf8")) as Notion[];
  const malformed = glossary.find((notion) => !isNotion(notion));
  if (malformed !== undefined) {
    throw new Error(
      `${GLOSSARY}: a notion needs a name, its words and its forbidden ones: ${JSON.stringify(malformed)}`,
    );
  }
  for (const language of readdirSync(LOCALES)) {
    byLanguage[language] = readdirSync(join(LOCALES, language))
      .filter((file) => file.endsWith(".json"))
      .flatMap((file) =>
        flatWords(JSON.parse(readFileSync(join(LOCALES, language, file), "utf8")) as Words, file.slice(0, -5)),
      );
  }
} catch (error) {
  console.error(`cannot read the locales: ${error instanceof Error ? error.message : String(error)}`);
  process.exit(2);
}

const refused: Refused[] = [
  ...Object.entries(byLanguage).flatMap(([language, words]) => forbiddenSynonyms(glossary, language, words)),
  ...Object.entries(byLanguage).flatMap(([language, words]) => registerSlips(language, words)),
];
for (const one of refused) {
  console.error(`${LOCALES}/${one.language}: ${one.key} = "${one.text}": ${one.reason}`);
}
const duplicated = duplicatedLabels(byLanguage);
for (const keys of duplicated) {
  console.error(`${keys.join(", ")}: one label under ${keys.length} keys: write it once in common.json`);
}
process.exit(refused.length + duplicated.length > 0 ? 1 : 0);
