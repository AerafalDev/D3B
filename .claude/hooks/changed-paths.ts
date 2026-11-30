// The files a turn left changed, read from `git status --porcelain=v1 -z`, so that the end-of-turn hook checks only
// files that exist: a rename gives its new path alone, and a deleted file is left out.

/** The existing changed files, from the NUL-separated output of `git status --porcelain=v1 -z`. */
export function changedPaths(status: string): string[] {
  const entries = status.split("\0");
  const paths: string[] = [];
  for (let index = 0; index < entries.length; index += 1) {
    const entry = entries[index] ?? "";
    if (entry.length < 4) {
      continue;
    }
    const code = entry.slice(0, 2);
    // A rename or a copy is followed by its source's path, which is not a file of the tree any more.
    if (code.includes("R") || code.includes("C")) {
      index += 1;
    }
    if (!code.includes("D")) {
      paths.push(entry.slice(3));
    }
  }
  return paths;
}
