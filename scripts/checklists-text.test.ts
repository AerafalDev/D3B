import { describe, expect, it } from "vitest";
import {
  CAP,
  type Checklist,
  checklistProblems,
  NOW_LIMIT,
  type NowPages,
  statusOf,
  type Workstream,
  workstreamOf,
} from "./checklists-text.ts";

const file = (name: string, status: string, extra = ""): Checklist => ({
  name,
  text: `# ${name}\n\nStatus: ${status}\n${extra}\n1. an item;\n`,
});
const lines = (count: number) => Array.from({ length: count }, (_, i) => `line ${i}`).join("\n");
const entry = (link: string, checklist: Checklist) =>
  `- [x](${link}/${checklist.name}): ${statusOf(checklist.text)}, left.`;
/** The "now" pages that list every checklist where it belongs. */
const pagesOf = (checklists: Checklist[]): NowPages => {
  const workstreams: Partial<Record<Workstream, string>> = {};
  let index = "# Now\n";
  for (const checklist of checklists) {
    const workstream = workstreamOf(checklist);
    if (workstream === undefined) {
      index += `${entry("checklists", checklist)}\n`;
    } else {
      workstreams[workstream] = `${workstreams[workstream] ?? "# Now\n"}${entry("../checklists", checklist)}\n`;
    }
  }
  return { index, workstreams };
};
const opened = (workstream: Workstream, count: number) =>
  Array.from({ length: count }, (_, i) => file(`${workstream}-${i}.md`, "open"));
const none = { game: 0, bot: 0, fight: 0, studio: 0 };

describe("statusOf", () => {
  it("reads the status line under the title", () => {
    expect(statusOf("# A\n\nStatus: open\n")).toBe("open");
    expect(statusOf("# A\n\nStatus: waiting\n")).toBe("waiting");
    expect(statusOf("# A\r\n\r\nStatus: measured\r\n")).toBe("measured");
  });

  it("refuses a file without one, or with another word", () => {
    expect(statusOf("# A\n\n1. an item;\n")).toBeUndefined();
    expect(statusOf("# A\n\nStatus: done\n")).toBeUndefined();
    expect(statusOf("# A\n\nThe status: open, it says\n")).toBeUndefined();
  });
});

describe("workstreamOf", () => {
  it("reads the file name's prefix", () => {
    expect(workstreamOf(file("game-relay.md", "open"))).toBe("game");
    expect(workstreamOf(file("studio-files.md", "open"))).toBe("studio");
  });

  it("reads a Workstream line when the name has no prefix", () => {
    expect(workstreamOf(file("protocol.md", "open", "Workstream: game\n"))).toBe("game");
  });

  it("gives none for another prefix or line", () => {
    expect(workstreamOf(file("step4-walks.md", "open"))).toBeUndefined();
    expect(workstreamOf(file("platforms.md", "waiting", "Workstream: ui\n"))).toBeUndefined();
  });
});

describe("checklistProblems", () => {
  it("counts only the open checklists, per workstream", () => {
    const checklists = [
      file("game-a.md", "open"),
      file("game-b.md", "waiting"),
      file("studio-c.md", "open"),
      file("d.md", "measured"),
      file("platforms.md", "waiting"),
    ];
    expect(checklistProblems({ now: pagesOf(checklists), checklists })).toEqual({
      open: { ...none, game: 1, studio: 1 },
      problems: [],
    });
  });

  it("refuses a now page over its limit", () => {
    const at = { index: lines(NOW_LIMIT), workstreams: { bot: lines(NOW_LIMIT) } };
    expect(checklistProblems({ now: at, checklists: [] }).problems).toEqual([]);
    const over = { index: `${lines(NOW_LIMIT + 1)}\n`, workstreams: { bot: lines(NOW_LIMIT + 1) } };
    expect(checklistProblems({ now: over, checklists: [] }).problems).toEqual([
      `docs/now.md: ${NOW_LIMIT + 1} lines (limit ${NOW_LIMIT}): move what is not the state or the next items out`,
      `docs/now/bot.md: ${NOW_LIMIT + 1} lines (limit ${NOW_LIMIT}): move what is not the state or the next items out`,
    ]);
  });

  it("refuses a checklist without a status", () => {
    const checklists = [{ name: "game-a.md", text: "# A\n\n1. an item;\n" }];
    expect(checklistProblems({ now: pagesOf(checklists), checklists }).problems).toEqual([
      "docs/checklists/game-a.md: no `Status: open`, `waiting` or `measured` line",
    ]);
  });

  it("refuses a Workstream line that disagrees with the name, or names no workstream", () => {
    const checklists = [
      file("game-a.md", "open", "Workstream: studio\n"),
      file("platforms.md", "waiting", "Workstream: ui\n"),
    ];
    expect(checklistProblems({ now: pagesOf(checklists), checklists }).problems).toEqual([
      "docs/checklists/game-a.md: its Workstream line says studio, its workstream is game",
      "docs/checklists/platforms.md: its Workstream line says ui, its workstream is none",
    ]);
  });

  it("refuses an open checklist of no workstream", () => {
    const checklists = [file("a.md", "open")];
    expect(checklistProblems({ now: pagesOf(checklists), checklists }).problems).toEqual([
      "docs/checklists/a.md: open with no workstream: name it game-…, bot-…, fight-…, studio-…",
    ]);
  });

  it("refuses an open or waiting checklist that its page does not list", () => {
    const checklists = [file("game-a.md", "open"), file("b.md", "waiting"), file("c.md", "measured")];
    expect(checklistProblems({ now: { index: "# Now\n", workstreams: {} }, checklists }).problems).toEqual([
      'docs/now/game.md: no index line "[…](../checklists/game-a.md): open, …"',
      'docs/now.md: no index line "[…](checklists/b.md): waiting, …"',
    ]);
  });

  it("refuses an index line that names another status, or sits on another page", () => {
    const checklists = [file("game-a.md", "open"), file("game-b.md", "open")];
    const now = {
      index: "- [b](checklists/game-b.md): open, left.\n",
      workstreams: { game: "- [a](../checklists/game-a.md): waiting, left.\n" },
    };
    expect(checklistProblems({ now, checklists }).problems).toEqual([
      'docs/now/game.md: no index line "[…](../checklists/game-a.md): open, …"',
      'docs/now/game.md: no index line "[…](../checklists/game-b.md): open, …"',
    ]);
  });

  it("lets a pull request that is not a feature through over the cap", () => {
    const checklists = opened("game", CAP + 1);
    for (const title of ["fix(bot): a bug", "docs: a page", "ci: a job", "featherweight: no type"]) {
      const result = checklistProblems({ now: pagesOf(checklists), checklists, pr: { title, labels: [] } });
      expect(result.problems).toEqual([]);
    }
  });

  it("holds a feature back when its workstream is over the cap, not another's", () => {
    const checklists = [...opened("game", CAP + 1), ...opened("bot", CAP)];
    const now = pagesOf(checklists);
    const problem = `${CAP + 1} checklists of game open (cap ${CAP}): its new feature waits for the owner's measures`;
    for (const title of ["feat(protocol): a family", "feat: a family", "feat(relay)!: a family"]) {
      expect(checklistProblems({ now, checklists, pr: { title, labels: ["game"] } }).problems).toEqual([problem]);
    }
    for (const workstream of ["bot", "fight", "studio"]) {
      const pr = { title: "feat(bot): a node", labels: ["size-exception", workstream] };
      expect(checklistProblems({ now, checklists, pr }).problems).toEqual([]);
    }
  });

  it("asks a feature for exactly one workstream's label", () => {
    const problem = "a feature PR carries one workstream's label: game, bot, fight, studio";
    const now = pagesOf([]);
    for (const labels of [[], ["step-finish"], ["game", "bot"]]) {
      expect(checklistProblems({ now, checklists: [], pr: { title: "feat: x", labels } }).problems).toEqual([problem]);
    }
  });
});
