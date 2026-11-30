import { describe, expect, it } from "vitest";
import { changedPaths } from "./changed-paths.ts";

describe("changedPaths", () => {
  it("gives modified, added and untracked files", () => {
    expect(changedPaths(" M src/a.ts\0A  src/b.ts\0?? docs/c.md\0")).toEqual(["src/a.ts", "src/b.ts", "docs/c.md"]);
  });

  it("gives a renamed file's new path, never its old one", () => {
    expect(changedPaths("R  src/new.ts\0src/old.ts\0 M src/d.ts\0")).toEqual(["src/new.ts", "src/d.ts"]);
  });

  it("leaves deleted files out, staged or not", () => {
    expect(
      changedPaths("D  src/gone.ts\0 D src/removed.ts\0AD src/added-then-removed.ts\0MD src/m.ts\0DD src/both.ts\0"),
    ).toEqual([]);
  });

  it("keeps a renamed and modified file's new path, and a copy's", () => {
    expect(changedPaths("RM src/new.ts\0src/old.ts\0C  src/copy.ts\0src/source.ts\0")).toEqual([
      "src/new.ts",
      "src/copy.ts",
    ]);
  });

  it("leaves a renamed file out when its new path is deleted too", () => {
    expect(changedPaths("RD src/new.ts\0src/old.ts\0")).toEqual([]);
  });

  it("keeps conflicted files, which are on disk with their markers", () => {
    expect(changedPaths("UU src/a.ts\0UD src/b.ts\0DU src/c.ts\0AA src/d.ts\0")).toEqual([
      "src/a.ts",
      "src/b.ts",
      "src/c.ts",
      "src/d.ts",
    ]);
  });

  it("keeps paths with spaces whole", () => {
    expect(changedPaths("?? docs/a file.md\0")).toEqual(["docs/a file.md"]);
  });

  it("gives nothing for a clean tree", () => {
    expect(changedPaths("")).toEqual([]);
  });
});
