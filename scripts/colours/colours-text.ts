// U2's rule (the owner, 2026-12-01): every colour of the interface is a token of `src/index.css`. A colour written
// anywhere else, a hexadecimal value, a CSS colour function or Tailwind's arbitrary colour, is refused by `bun run
// rules`, so that the palette cannot drift again, as the C# version's did over four passes of cleaning (D547 to D560).

/** The one file that holds the palette. */
export const PALETTE = "src/index.css";

// A hexadecimal colour of 3, 4, 6 or 8 digits, alone, as a class's `[#...]` or a CSS value write it.
const HEX = /#(?:[0-9a-f]{8}|[0-9a-f]{6}|[0-9a-f]{3,4})(?![0-9a-z_-])/gi;
// A CSS colour function, as a style's value or Tailwind's arbitrary shadow (`_rgb(0_0_0/45%)`, after an underscore)
// write it; not `color-mix(`, which mixes tokens.
const FUNCTION = /(?<![a-z-])(?:rgba?|hsla?|oklch|oklab|lab|lch|hwb)\(/gi;

/** A colour written outside the palette: where, and what. */
export type Colour = { file: string; line: number; text: string };

/** The colours written in `text`, the content of `file`. */
export function coloursIn(file: string, text: string): Colour[] {
  const found: Colour[] = [];
  text.split("\n").forEach((line, index) => {
    for (const pattern of [HEX, FUNCTION]) {
      for (const match of line.matchAll(pattern)) {
        found.push({ file, line: index + 1, text: match[0] });
      }
    }
  });
  return found;
}

/** Whether the rule reads `file`: the front end's code and styles, but the palette and the tests. */
export function isChecked(file: string): boolean {
  const path = file.replaceAll("\\", "/");
  return (
    path.startsWith("src/") &&
    /\.(ts|tsx|css)$/.test(path) &&
    path !== PALETTE &&
    path !== "src/bindings.ts" &&
    !/\.test\.tsx?$/.test(path)
  );
}
