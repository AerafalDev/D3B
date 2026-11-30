// The cap on open checklists per workstream and the size of the "now" pages (CLAUDE.md, The cap; ADR 0027). Usage:
// bun scripts/check-checklists.ts; in CI's pull-request job, PR_TITLE and PR_LABELS (comma-separated) name the PR, and
// a feature PR whose workstream is over the cap fails. Prints the counts, every problem, and exits 1 on a problem, 2
// when it cannot read the files.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  CAP,
  type Checklist,
  checklistProblems,
  type NowPages,
  type PullRequest,
  WORKSTREAMS,
} from "./checklists-text.ts";

const FOLDER = "docs/checklists";

let now: NowPages;
let checklists: Checklist[];
try {
  now = { index: readFileSync("docs/now.md", "utf8"), workstreams: {} };
  for (const workstream of WORKSTREAMS) {
    const path = `docs/now/${workstream}.md`;
    if (existsSync(path)) {
      now.workstreams[workstream] = readFileSync(path, "utf8");
    }
  }
  checklists = readdirSync(FOLDER)
    .filter((name) => name.endsWith(".md") && name !== "README.md")
    .sort()
    .map((name) => ({ name, text: readFileSync(join(FOLDER, name), "utf8") }));
} catch (error) {
  console.error(
    `cannot read docs/now.md, docs/now/ or ${FOLDER}: ${error instanceof Error ? error.message : String(error)}`,
  );
  process.exit(2);
}

const title = process.env["PR_TITLE"];
const pr: PullRequest | undefined =
  title === undefined
    ? undefined
    : { title, labels: (process.env["PR_LABELS"] ?? "").split(",").map((label) => label.trim()) };

const { open, problems } = checklistProblems({ now, checklists, ...(pr === undefined ? {} : { pr }) });
console.log(
  `checklists open (cap ${CAP} per workstream): ${WORKSTREAMS.map((workstream) => `${workstream} ${open[workstream]}`).join(", ")}`,
);
for (const problem of problems) {
  console.error(problem);
}
process.exit(problems.length > 0 ? 1 : 0);
