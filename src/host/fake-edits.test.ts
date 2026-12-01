import { describe, expect, it } from "vitest";

import type { ChoiceView_Serialize, GraphEdit_Deserialize, NodeView_Serialize, PinView_Serialize } from "@/bindings.ts";
import { edited, type FakeVersion } from "./fake-edits.ts";

const pin = (id: string, side: "in" | "out", carries: PinView_Serialize["carries"]): PinView_Serialize => ({
  id,
  side,
  carries,
  default: null,
});

const node = (id: string, pins: PinView_Serialize[], inputs: Record<string, string> = {}): NodeView_Serialize => ({
  id,
  does: "kind",
  kind: id,
  family: "action",
  fromStep: null,
  pins,
  inputs,
  position: [0, 0],
  event: null,
});

const NOTIFY: ChoiceView_Serialize = {
  does: "kind",
  kind: "notify",
  family: "action",
  fromStep: null,
  pins: [pin("run", "in", "exec"), pin("then", "out", "exec"), pin("text", "in", "text")],
};

/** A hand-made graph: two flows out, a node taking a flow and a text, a text out. */
function version(): FakeVersion {
  const nodes = [
    node("a", [pin("then", "out", "exec"), pin("failed", "out", "exec")]),
    node("b", [pin("run", "in", "exec"), pin("text", "in", "text")], { text: "typed" }),
    node("c", [pin("run", "in", "exec")]),
    node("d", [pin("value", "out", "text"), pin("zone", "out", "zone")]),
  ];
  const graph = { id: "g", name: "G", function: false, inputs: [], outputs: [], nodes, choices: [NOTIFY], wires: [] };
  return {
    summary: {
      id: "mine",
      name: "Mine",
      description: "",
      given: false,
      version: 1,
      basedOn: null,
      problems: 0,
      variables: [],
    },
    graphs: { id: "mine", graphs: [{ ...graph, wires: [{ from: ["a", "then"], to: ["b", "run"] }] }], problems: [] },
  };
}

const NO_EXTRAS = () => ({});
const make = (from: FakeVersion, edit: GraphEdit_Deserialize) => edited(from, "g", edit, NO_EXTRAS);
const wires = (from: FakeVersion) => from.graphs.graphs[0]?.wires;

describe("the fake host's edits", () => {
  it("renames the blueprint whichever graph shows, none named", () => {
    expect(make(version(), { edit: "about", name: "Autre", description: "D" }).summary).toMatchObject({
      name: "Autre",
      description: "D",
    });
    expect(edited(version(), "", { edit: "about", name: "Autre", description: "" }, NO_EXTRAS).summary.name).toBe(
      "Autre",
    );
  });

  it("moves a flow output's wire to the new input, and lets two flows meet at one", () => {
    const moved = make(version(), { edit: "wire", from: ["a", "then"], to: ["c", "run"] });
    expect(wires(moved)).toEqual([{ from: ["a", "then"], to: ["c", "run"] }]);
    const met = make(moved, { edit: "wire", from: ["a", "failed"], to: ["c", "run"] });
    expect(wires(met)).toEqual([
      { from: ["a", "then"], to: ["c", "run"] },
      { from: ["a", "failed"], to: ["c", "run"] },
    ]);
  });

  it("feeds a value input by one wire, dropping the value typed there, and refuses another type", () => {
    const fed = make(version(), { edit: "wire", from: ["d", "value"], to: ["b", "text"] });
    expect(fed.graphs.graphs[0]?.nodes[1]?.inputs).toEqual({});
    expect(() => make(version(), { edit: "wire", from: ["d", "zone"], to: ["b", "run"] })).toThrow();
    expect(() => make(version(), { edit: "wire", from: ["a", "then"], to: ["b", "nowhere"] })).toThrow();
  });

  it("adds a choice under an id read from what it does, wired by its first pin that fits, or refuses it", () => {
    const first = make(version(), {
      edit: "add",
      node: { does: "kind", kind: "notify" },
      position: [1, 2],
      wiredTo: { node: "d", pin: "value", side: "out" },
    });
    expect(first.graphs.graphs[0]?.nodes.at(-1)).toMatchObject({ id: "notify", position: [1, 2], inputs: {} });
    expect(wires(first)?.at(-1)).toEqual({ from: ["d", "value"], to: ["notify", "text"] });
    const second = make(first, { edit: "add", node: { does: "kind", kind: "notify" }, position: [0, 0] });
    expect(second.graphs.graphs[0]?.nodes.at(-1)?.id).toBe("notify_2");
    const refused = {
      edit: "add" as const,
      node: { does: "kind" as const, kind: "notify" },
      position: [0, 0] as [number, number],
    };
    expect(() => make(version(), { ...refused, wiredTo: { node: "d", pin: "zone", side: "out" } })).toThrow();
    expect(() => make(version(), { ...refused, node: { does: "kind", kind: "wait" } })).toThrow();
  });

  it("sets a value on an input it has, and refuses an edit it does not make", () => {
    expect(
      make(version(), { edit: "value", node: "b", pin: "text", value: "hi" }).graphs.graphs[0]?.nodes[1]?.inputs,
    ).toEqual({ text: "hi" });
    expect(() => make(version(), { edit: "value", node: "b", pin: "x", value: "hi" })).toThrow();
    expect(() => make(version(), { edit: "newVariable", name: "x" })).toThrow();
  });
});
