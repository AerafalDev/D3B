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
    const rename = { edit: "about", name: "x", description: "" };
    expect(refused("delete_blueprint", { id: "hunt" })).toEqual({ kind: "locked" });
    expect(refused("edit_blueprint", { id: "hunt", graph: "", edit: rename })).toEqual({ kind: "locked" });
    expect(refused("edit_blueprint", { id: "none", graph: "", edit: rename })).toEqual({ kind: "noSuchBlueprint" });
  });

  it("renames mine as the Library sends it, with no graph, and undoes the name with the graphs", () => {
    const { state, id } = copied();
    answer(state, "edit_blueprint", { id, graph: "", edit: { edit: "about", name: "Autre", description: "" } });
    const named = () => (answer(state, "blueprints", {}) as { blueprints: { name: string }[] }).blueprints.at(-1)?.name;
    expect(named()).toBe("Autre");
    answer(state, "undo_blueprint", { id });
    expect(named()).toBe("Ma récolte");
    answer(state, "redo_blueprint", { id });
    expect(named()).toBe("Autre");
  });

  it("deletes a node with its wires, undoes and redoes it, and keeps no step for an edit that changes nothing", () => {
    const { state, id, graph, edit } = copied();
    const first = graph.nodes[0];
    if (first === undefined) {
      throw new Error("the graph has nodes");
    }
    edit({ edit: "move", nodes: [] });
    const deleted = edit({ edit: "delete", nodes: [first.id], wires: [] });
    const left = deleted.graphs[0];
    expect(left?.nodes.some((node) => node.id === first.id)).toBe(false);
    expect(left?.wires.some((wire) => wire.from[0] === first.id || wire.to[0] === first.id)).toBe(false);
    const undone = answer(state, "undo_blueprint", { id }) as BlueprintGraphs_Serialize;
    expect(undone.graphs[0]?.nodes[0]?.id).toBe(first.id);
    expect(state.blueprints.get(id)?.undo).toEqual([]);
    const redone = answer(state, "redo_blueprint", { id }) as BlueprintGraphs_Serialize;
    expect(redone.graphs[0]?.nodes.some((node) => node.id === first.id)).toBe(false);
  });

  it("gives an added node what its kind takes, as the back end wrote it for each kind", () => {
    const { graph, edit } = copied();
    const sequence = graph.choices.find((one) => one.does === "kind" && one.kind === "sequence");
    if (sequence === undefined) {
      throw new Error("D3B's automatic harvest offers a Sequence");
    }
    const added = edit({ edit: "add", node: { does: "kind", kind: "sequence" }, position: [0, 0] });
    expect(added.graphs[0]?.nodes.at(-1)?.adds).toEqual({ pin: "then", side: "out", least: 2 });
  });
});
