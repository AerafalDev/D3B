import { describe, expect, it } from "vitest";

import type { BlueprintGraphs_Serialize, GraphEdit_Deserialize } from "@/bindings.ts";
import { answer } from "./fake-host.ts";
import { freshState } from "./fake-state.ts";

const TEXTS = { name: "Ma récolte", description: "La mienne", variables: { zone: { name: "Où", help: "Là" } } };

/** A fresh state with my copy of D3B's automatic harvest, its id, and its one graph's id. */
function copied() {
  const state = freshState();
  const id = answer(state, "duplicate_blueprint", { id: "automatic-harvest", texts: TEXTS }) as string;
  const graphs = answer(state, "blueprint_graphs", { id }) as BlueprintGraphs_Serialize;
  const graph = graphs.graphs[0];
  if (graph === undefined) {
    throw new Error("D3B's automatic harvest has a graph");
  }
  const edit = (change: GraphEdit_Deserialize) =>
    answer(state, "edit_blueprint", { id, graph: graph.id, edit: change }) as BlueprintGraphs_Serialize;
  return { state, id, graph, edit };
}

describe("the fake host's blueprints", () => {
  it("lists D3B's blueprints as the back end wrote them, and draws their graphs", () => {
    const state = freshState();
    const list = answer(state, "blueprints", {}) as { blueprints: { id: string; given: boolean }[] };
    expect(list.blueprints.map((one) => [one.id, one.given])).toEqual([
      ["automatic-harvest", true],
      ["job-harvest", true],
      ["hunt", true],
    ]);
    const graphs = answer(state, "blueprint_graphs", { id: "hunt" }) as BlueprintGraphs_Serialize;
    expect(graphs.graphs[0]?.nodes.length).toBeGreaterThan(0);
    expect(() => answer(state, "blueprint_graphs", { id: "none" })).toThrow();
  });

  it("duplicates one among mine, named and worded by the texts, based on D3B's, and unique by name", () => {
    const { state, id } = copied();
    expect(id).toBe("ma-recolte");
    const list = answer(state, "blueprints", {}) as { blueprints: { id: string; name: string; basedOn: unknown }[] };
    expect(list.blueprints.at(-1)).toMatchObject({ id, name: "Ma récolte", basedOn: { id: "automatic-harvest" } });
    expect(answer(state, "duplicate_blueprint", { id, texts: TEXTS })).toBe("ma-recolte-2");
  });

  it("refuses to edit or delete D3B's own, and an unknown one", () => {
    const state = freshState();
    const refused = (command: string, args: object) => {
      try {
        answer(state, command, args);
      } catch (error) {
        return error;
      }
      return "answered";
    };
    expect(refused("delete_blueprint", { id: "hunt" })).toEqual({ kind: "locked" });
    expect(refused("edit_blueprint", { id: "none", graph: "g", edit: { edit: "text", node: "n", text: "" } })).toEqual({
      kind: "noSuchBlueprint",
    });
  });

  it("moves, sets a value, deletes a node with its wires, and undoes and redoes each step", () => {
    const { state, id, graph, edit } = copied();
    const first = graph.nodes[0];
    if (first === undefined) {
      throw new Error("the graph has nodes");
    }
    const moved = edit({ edit: "move", nodes: [{ node: first.id, position: [7, 9] }] });
    expect(moved.graphs[0]?.nodes[0]?.position).toEqual([7, 9]);
    const valued = edit({ edit: "value", node: first.id, pin: "x", value: "3" });
    expect(valued.graphs[0]?.nodes[0]?.inputs["x"]).toBe("3");
    const deleted = edit({ edit: "delete", nodes: [first.id], wires: [] });
    const left = deleted.graphs[0];
    expect(left?.nodes.some((node) => node.id === first.id)).toBe(false);
    expect(left?.wires.some((wire) => wire.from[0] === first.id || wire.to[0] === first.id)).toBe(false);
    const undone = answer(state, "undo_blueprint", { id }) as BlueprintGraphs_Serialize;
    expect(undone.graphs[0]?.nodes[0]?.id).toBe(first.id);
    const redone = answer(state, "redo_blueprint", { id }) as BlueprintGraphs_Serialize;
    expect(redone.graphs[0]?.nodes.some((node) => node.id === first.id)).toBe(false);
  });

  it("adds a choice of the picker under a free id, wired to the pin it was dragged from, and refuses another", () => {
    const { graph, edit } = copied();
    const choice = graph.choices.find((one) => one.does === "kind" && one.kind === "notify");
    const from = graph.nodes.find((node) => node.pins.some((pin) => pin.side === "out" && pin.carries === "exec"));
    const pin = from?.pins.find((one) => one.side === "out" && one.carries === "exec");
    if (choice === undefined || from === undefined || pin === undefined) {
      throw new Error("the graph has a Notify to add and an exec output");
    }
    const added = edit({
      edit: "add",
      node: { does: "kind", kind: "notify" },
      position: [1, 2],
      wiredTo: { node: from.id, pin: pin.id, side: "out" },
    });
    const made = added.graphs[0]?.nodes.at(-1);
    expect(made).toMatchObject({ does: "kind", kind: "notify", position: [1, 2], inputs: {} });
    expect(graph.nodes.some((node) => node.id === made?.id)).toBe(false);
    expect(added.graphs[0]?.wires.at(-1)).toEqual({ from: [from.id, pin.id], to: [made?.id, "run"] });
    expect(() => edit({ edit: "add", node: { does: "kind", kind: "no_such_kind" }, position: [0, 0] })).toThrow();
    expect(() => edit({ edit: "newVariable", name: "x" })).toThrow();
  });
});
