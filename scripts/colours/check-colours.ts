// U2's rule: no colour written outside `src/index.css` (scripts/colours/colours-text.ts). Prints each one and exits 1,
// or exits 0; exits 2 when it cannot read the files.
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { type Colour, coloursIn, isChecked, PALETTE } from "./colours-text.ts";

function files(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    return entry.isDirectory() ? files(path) : [relative(".", path).replaceAll("\\", "/")];
  });
}

let found: Colour[];
try {
  found = files("src")
    .filter(isChecked)
    .flatMap((file) => coloursIn(file, readFileSync(file, "utf8")));
} catch (error) {
  console.error(`cannot read src/: ${error instanceof Error ? error.message : String(error)}`);
  process.exit(2);
}
for (const colour of found) {
  console.error(`${colour.file}:${colour.line}: ${colour.text} is a colour outside ${PALETTE}: use one of its tokens`);
}
process.exit(found.length > 0 ? 1 : 0);
