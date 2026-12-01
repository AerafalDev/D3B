import { describe, expect, it } from "vitest";

import { CONTRIBUTED, type Contributions, collect } from "./contributions.ts";

const View = () => null;

function side(id: string, order: number): NonNullable<Contributions["sideViews"]>[number] {
  return { id, order, icon: "user", title: "library.title", component: View };
}

describe("the shell's contributions", () => {
  it("orders the views by their order and keeps the first of a name two areas give", () => {
    const collected = collect({
      "../world/contributes.ts": { sideViews: [side("world", 30)], editors: { world: { component: View } } },
      "../characters/contributes.ts": { sideViews: [side("characters", 10)], editors: { world: { component: View } } },
      "../library/contributes.ts": {
        sideViews: [side("library", 20), side("characters", 5)],
        mounted: [{ id: "dialog", component: View }],
      },
    });
    expect(collected.sideViews.map((view) => view.id)).toEqual(["characters", "library", "world"]);
    expect(Object.keys(collected.editors)).toEqual(["world"]);
    expect(collected.mounted.map((one) => one.id)).toEqual(["dialog"]);
    expect(collected.duplicates).toEqual(["side:characters", "editor:world"]);
  });

  it("finds every area's file, with no name given twice", () => {
    expect(CONTRIBUTED.duplicates).toEqual([]);
    expect(Object.keys(CONTRIBUTED.editors).sort()).toEqual(["blueprint", "character", "played", "world"]);
    expect(CONTRIBUTED.sideViews.map((view) => view.id)).toEqual(["characters", "library", "world"]);
    expect(CONTRIBUTED.panelViews.map((view) => view.id)).toEqual(["protocol", "history"]);
    expect(CONTRIBUTED.statusItems.map((item) => `${item.side}:${item.id}`)).toEqual([
      "left:fakeHost",
      "left:relay",
      "right:update",
    ]);
    expect(CONTRIBUTED.mounted.map((one) => one.id).sort()).toEqual(["import-preview", "panel-opening", "run-follow"]);
    expect(CONTRIBUTED.welcome.map((one) => one.id)).toEqual(["firstSteps"]);
  });
});
