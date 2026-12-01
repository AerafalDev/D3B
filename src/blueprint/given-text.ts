import i18next from "i18next";

/**
 * A text of one of D3B's blueprints in the player's language (`given.<id>.<path>` in the locales, `bot::given`), or
 * `fallback`, the file's English, when the translations lack it. A block's setting (ADR 0060), whose words are written
 * once for every blueprint, reads them under `blocks.settings.<variable>`.
 */
export function givenText(id: string, path: string, fallback: string): string {
  const key = `given.${id}.${path}`;
  const setting = /^variables\.([^.]+)\.(name|help)$/.exec(path);
  const block = setting === null ? null : `blocks.settings.${setting[1]}.${setting[2]}`;
  // The given blueprints' ids are data, so their keys are checked at run time rather than typed.
  if (i18next.exists(key)) {
    return String(i18next.t(key as never));
  }
  return block !== null && i18next.exists(block) ? String(i18next.t(block as never)) : fallback;
}
