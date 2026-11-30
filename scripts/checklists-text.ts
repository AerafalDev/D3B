// The cap on open checklists per workstream and the size of the "now" pages (CLAUDE.md, The cap; ADR 0027): read from
// the texts alone, so that scripts/check-checklists.ts only reads the files and the environment.

/** The four workstreams that run in parallel, each with its own checklists and its page `docs/now/<name>.md`. */
export const WORKSTREAMS = ["game", "bot", "fight", "studio"] as const;
export type Workstream = (typeof WORKSTREAMS)[number];

/** At most this many checklists open in a workstream before it opens a new feature PR (ADR 0027). */
export const CAP = 2;
/** docs/now.md and each docs/now/<workstream>.md stay under a page (docs/lessons.md). */
export const NOW_LIMIT = 150;

/** Where a checklist stands (docs/checklists/README.md); only `open` counts toward the cap. */
export type Status = "open" | "waiting" | "measured";

/** A file of `docs/checklists/`, by its file name. */
export type Checklist = { name: string; text: string };

/** The pull request being checked, when CI names it. */
export type PullRequest = { title: string; labels: string[] };

/** The "now" pages: `docs/now.md`, and `docs/now/<workstream>.md` for those that exist. */
export type NowPages = { index: string; workstreams: Partial<Record<Workstream, string>> };

/** A checklist's status from its `Status: …` line, or `undefined` when it has none. */
export function statusOf(text: string): Status | undefined {
  const match = /^Status: (open|waiting|measured)\r?$/m.exec(text);
  // The pattern's group takes one of the three words alone.
  return match?.[1] as Status | undefined;
}

function isWorkstream(word: string | undefined): word is Workstream {
  return WORKSTREAMS.some((workstream) => workstream === word);
}

/**
 * A checklist's workstream: its file name's prefix (`game-relay.md`), or else its `Workstream: …` line, for a file
 * whose name generated pages link to.
 */
export function workstreamOf(checklist: Checklist): Workstream | undefined {
  const prefix = /^([a-z]+)-/.exec(checklist.name)?.[1];
  if (isWorkstream(prefix)) {
    return prefix;
  }
  const line = lineOf(checklist);
  return isWorkstream(line) ? line : undefined;
}

/** The word of a checklist's `Workstream: …` line, if it has one. */
function lineOf(checklist: Checklist): string | undefined {
  return /^Workstream: ([a-z]+)\r?$/m.exec(checklist.text)?.[1];
}

/** Whether a Conventional Commits title is a feature's. */
function isFeature(title: string): boolean {
  return /^feat(\([^)]*\))?!?:/.test(title);
}

function lineCount(text: string): number {
  return text.replace(/\r?\n$/, "").split(/\r?\n/).length;
}

/** What breaks the cap or the index, with the number of checklists open per workstream. */
export function checklistProblems(input: { now: NowPages; checklists: Checklist[]; pr?: PullRequest }): {
  open: Record<Workstream, number>;
  problems: string[];
} {
  const problems: string[] = [];
  const pages: [string, string][] = [["docs/now.md", input.now.index]];
  for (const workstream of WORKSTREAMS) {
    const page = input.now.workstreams[workstream];
    if (page !== undefined) {
      pages.push([`docs/now/${workstream}.md`, page]);
    }
  }
  for (const [path, text] of pages) {
    const lines = lineCount(text);
    if (lines > NOW_LIMIT) {
      problems.push(`${path}: ${lines} lines (limit ${NOW_LIMIT}): move what is not the state or the next items out`);
    }
  }

  const open: Record<Workstream, number> = { game: 0, bot: 0, fight: 0, studio: 0 };
  for (const checklist of input.checklists) {
    const status = statusOf(checklist.text);
    if (status === undefined) {
      problems.push(`docs/checklists/${checklist.name}: no \`Status: open\`, \`waiting\` or \`measured\` line`);
      continue;
    }
    const workstream = workstreamOf(checklist);
    const line = lineOf(checklist);
    if (line !== undefined && line !== workstream) {
      problems.push(
        `docs/checklists/${checklist.name}: its Workstream line says ${line}, its workstream is ${workstream ?? "none"}`,
      );
    }
    if (status === "open") {
      if (workstream === undefined) {
        problems.push(
          `docs/checklists/${checklist.name}: open with no workstream: name it ${WORKSTREAMS.map((w) => `${w}-…`).join(", ")}`,
        );
      } else {
        open[workstream] += 1;
      }
    }
    if (status === "measured") {
      continue;
    }
    // An index line reads `- [<title>](<path>/<name>): <status>, <what is left>.`, on its workstream's page, or on
    // docs/now.md for a waiting checklist of none.
    const page = workstream === undefined ? input.now.index : input.now.workstreams[workstream];
    const path = workstream === undefined ? "docs/now.md" : `docs/now/${workstream}.md`;
    const link = workstream === undefined ? "checklists" : "../checklists";
    if (page === undefined || !page.includes(`](${link}/${checklist.name}): ${status}`)) {
      problems.push(`${path}: no index line "[…](${link}/${checklist.name}): ${status}, …"`);
    }
  }

  const pr = input.pr;
  if (pr !== undefined && isFeature(pr.title)) {
    const named = pr.labels.filter(isWorkstream);
    const [workstream] = named;
    if (workstream === undefined || named.length > 1) {
      problems.push(`a feature PR carries one workstream's label: ${WORKSTREAMS.join(", ")}`);
    } else if (open[workstream] > CAP) {
      problems.push(
        `${open[workstream]} checklists of ${workstream} open (cap ${CAP}): its new feature waits for the owner's measures`,
      );
    }
  }
  return { open, problems };
}
