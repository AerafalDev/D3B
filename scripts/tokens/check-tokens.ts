// U2's rule: no colour, type size, radius or size written outside the tokens of `src/index.css` and Tailwind's scales
// (scripts/tokens/tokens-text.ts). Prints each one and exits 1, or exits 0; exits 2 when it cannot read the files.
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { isChecked, PALETTE, type Written, writtenIn } from "./tokens-text.ts";

function files(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    return entry.isDirectory() ? files(path) : [relative(".", path).replaceAll("\\", "/")];
  });
}

let found: Written[];
try {
  found = files("src")
    .filter(isChecked)
    .flatMap((file) => writtenIn(file, readFileSync(file, "utf8")));
} catch (error) {
  console.error(`cannot read src/: ${error instanceof Error ? error.message : String(error)}`);
  process.exit(2);
}
for (const written of found) {
  const instead =
    written.kind === "colour"
      ? `a colour outside ${PALETTE}: use one of its tokens`
      : "a length of its own: use Tailwind's spacing (h-6.5), a radius (rounded-md) or a type size (text-small)";
  console.error(`${written.file}:${written.line}: ${written.text} is ${instead}`);
}
process.exit(found.length > 0 ? 1 : 0);
