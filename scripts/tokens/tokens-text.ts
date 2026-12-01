// U2's rule (the owner, 2026-12-01): the interface's colours, type sizes and radii are the tokens of `src/index.css`,
// and its sizes Tailwind's spacing scale, so that they cannot drift again, as the C# version's did over four passes of
// cleaning (D547 to D560). `bun run rules` refuses a colour written anywhere else (a hexadecimal value, a CSS colour
// function, a shade of Tailwind's default palette) and a Tailwind arbitrary value of one length (`h-[26px]`,
// `rounded-[5px]`, `text-[11px]`, `tracking-[.04em]`); `calc()`, `clamp()`, `min()`, percentages and grid templates,
// which no token writes, stay allowed.

/** The one file that holds the palette and the scales. */
export const PALETTE = "src/index.css";

// The shadcn registry's components, updated by its CLI rather than by hand: their own lengths stay theirs.
const REGISTRY = "src/components/ui/";

// A hexadecimal colour of 3, 4, 6 or 8 digits, alone, as a class's `[#...]` or a CSS value write it.
const HEX = /#(?:[0-9a-f]{8}|[0-9a-f]{6}|[0-9a-f]{3,4})(?![0-9a-z_-])/gi;
// A CSS colour function, as a style's value or Tailwind's arbitrary shadow (`_rgb(0_0_0/45%)`, after an underscore)
// write it; not `color-mix(`, which mixes tokens.
const FUNCTION = /(?<![a-z-])(?:rgba?|hsla?|oklch|oklab|lab|lch|hwb)\(/gi;
// A colour of Tailwind's default palette, such as `text-teal-400`: an easy slip beside the tokens `teal`, `amber` and
// `violet`, and a colour of no token. Black and white, which hold no shade, stay allowed.
const DEFAULT_PALETTE =
  /(?<![\w-])[a-z-]*-(?:red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose|slate|gray|zinc|neutral|stone)-(?:50|[1-9]00|950)(?![\w-])/g;
// A Tailwind arbitrary value of one length, such as `h-[26px]`, `ml-[-0.3rem]` or `-mt-[3px]`: a size of the spacing
// scale (`h-6.5`), a radius (`rounded-md`) or a type size (`text-small`) says it.
const LENGTH = /(?<![\w-])-?[a-z][a-z-]*-\[-?(?:\d+\.?\d*|\.\d+)(?:px|rem|em)\]/g;

/** A value written outside the tokens: where, what, and whether a colour or a length. */
export type Written = { file: string; line: number; text: string; kind: "colour" | "length" };

/** The colours and the lengths written in `text`, the content of `file`; a registry component's lengths are its own. */
export function writtenIn(file: string, text: string): Written[] {
  const lengths = !file.replaceAll("\\", "/").startsWith(REGISTRY);
  const patterns: [RegExp, Written["kind"]][] = [
    [HEX, "colour"],
    [FUNCTION, "colour"],
    [DEFAULT_PALETTE, "colour"],
    ...(lengths ? ([[LENGTH, "length"]] as [RegExp, Written["kind"]][]) : []),
  ];
  const found: Written[] = [];
  text.split("\n").forEach((line, index) => {
    // A comment's line paints nothing, and names issues as `#468`, which a colour would be; not a line that a closed
    // comment opens before code, nor CSS's universal selector `* {`.
    if (/^\s*(?:\/\/|\/\*(?!.*\*\/\s*\S)|\*(?:\s|$)(?!.*\{))/.test(line)) {
      return;
    }
    for (const [pattern, kind] of patterns) {
      for (const match of line.matchAll(pattern)) {
        found.push({ file, line: index + 1, text: match[0], kind });
      }
    }
  });
  return found;
}

/** Whether the rule reads `file`: the front end's code and styles, but the palette, the bindings and the tests. */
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
