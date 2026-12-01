import type {
  BlueprintGraphs_Serialize,
  BlueprintSummary_Serialize,
  CopyTexts,
  GraphEdit_Deserialize,
  GraphView_Serialize,
  NodeDoes,
  NodeView_Serialize,
} from "@/bindings.ts";
import type { FakeState } from "./fake-state.ts";
import given from "./given-blueprints.json";

/** D3B's own blueprints as the back end lists and draws them, written by `cargo test` (`ipc::studio::fake_host`). */
const GIVEN = given as unknown as {
  list: { blueprints: BlueprintSummary_Serialize[] };
  graphs: BlueprintGraphs_Serialize[];
};

/** One of my blueprints on the fake host: as the Library lists it, and as the editor draws it. */
export interface FakeBlueprint {
  summary: BlueprintSummary_Serialize;
  graphs: BlueprintGraphs_Serialize;
  undo: BlueprintGraphs_Serialize[];
  redo: BlueprintGraphs_Serialize[];
}

function slug(state: FakeState, name: string): string {
  const base =
    name
      .normalize("NFD")
      .replace(/\p{Diacritic}/gu, "")
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "") || "blueprint";
  const taken = (id: string) => GIVEN.list.blueprints.some((one) => one.id === id) || state.blueprints.has(id);
  let id = base;
  for (let n = 2; taken(id); n += 1) {
    id = `${base}-${n}`;
  }
  return id;
}

function mine(state: FakeState, id: string): FakeBlueprint {
  const blueprint = state.blueprints.get(id);
  if (blueprint === undefined) {
    throw { kind: GIVEN.graphs.some((one) => one.id === id) ? "locked" : "noSuchBlueprint" };
  }
  return blueprint;
}

/** The node a choice of `graph`'s picker adds, under a free id, at `position`. */
function added(graph: GraphView_Serialize, does: NodeDoes, position: [number, number]): NodeView_Serialize {
  const choice = graph.choices.find((one) => JSON.stringify({ ...one, ...does }) === JSON.stringify(one));
  if (choice === undefined) {
    throw { kind: "notAChoice" };
  }
  let n = graph.nodes.length + 1;
  while (graph.nodes.some((node) => node.id === `n${n}`)) {
    n += 1;
  }
  return { ...choice, id: `n${n}`, inputs: {}, position, event: null };
}

/**
 * `edit` made on `graphs`' graph `graph`, as the back end makes it but simpler: the fake host moves, adds, wires,
 * deletes and sets values and texts, and leaves the problems as they were; any other edit it refuses.
 */
function edited(blueprint: FakeBlueprint, graph: string, edit: GraphEdit_Deserialize): BlueprintGraphs_Serialize {
  const graphs = structuredClone(blueprint.graphs);
  const shown = graphs.graphs.find((one) => one.id === graph);
  if (shown === undefined) {
    throw { kind: "noSuchGraph" };
  }
  const node = (id: string) => {
    const found = shown.nodes.find((one) => one.id === id);
    if (found === undefined) {
      throw { kind: "noSuchNode" };
    }
    return found;
  };
  switch (edit.edit) {
    case "move":
      for (const moved of edit.nodes) {
        node(moved.node).position = moved.position;
      }
      break;
    case "add": {
      const made = added(shown, edit.node, edit.position);
      shown.nodes.push(made);
      const pin = edit.wiredTo;
      const other = made.pins.find((one) => pin !== undefined && pin !== null && one.side !== pin.side);
      if (pin !== undefined && pin !== null && other !== undefined) {
        const ends: [[string, string], [string, string]] = [
          [pin.node, pin.pin],
          [made.id, other.id],
        ];
        const [from, to] = pin.side === "out" ? ends : [ends[1], ends[0]];
        shown.wires.push({ from, to });
      }
      break;
    }
    case "wire":
      node(edit.from[0]);
      node(edit.to[0]);
      // An input takes one wire: the new one replaces the one it had.
      shown.wires = [
        ...shown.wires.filter((wire) => wire.to.join() !== edit.to.join()),
        { from: edit.from, to: edit.to },
      ];
      break;
    case "delete": {
      const gone = new Set(edit.nodes);
      const cut = new Set(edit.wires.map((wire) => `${wire.from.join()}>${wire.to.join()}`));
      shown.nodes = shown.nodes.filter((one) => !gone.has(one.id));
      shown.wires = shown.wires.filter(
        (wire) => !gone.has(wire.from[0]) && !gone.has(wire.to[0]) && !cut.has(`${wire.from.join()}>${wire.to.join()}`),
      );
      break;
    }
    case "value": {
      const { [edit.pin]: _, ...others } = node(edit.node).inputs;
      node(edit.node).inputs =
        edit.value === undefined || edit.value === null ? others : { ...others, [edit.pin]: edit.value };
      break;
    }
    case "text":
      node(edit.node).options = { ...node(edit.node).options, text: edit.text };
      break;
    case "about":
      blueprint.summary = { ...blueprint.summary, name: edit.name, description: edit.description };
      break;
    default:
      throw { kind: "notSaved", reason: `The fake host does not make the edit "${edit.edit}".` };
  }
  return graphs;
}

/** A step of my blueprint `id`'s undo or redo: its graphs as they were, the ones now kept to step back. */
function step(state: FakeState, id: string, from: "undo" | "redo"): BlueprintGraphs_Serialize {
  const blueprint = mine(state, id);
  const back = blueprint[from].pop();
  if (back !== undefined) {
    blueprint[from === "undo" ? "redo" : "undo"].push(blueprint.graphs);
    blueprint.graphs = back;
  }
  return blueprint.graphs;
}

/** The blueprints' commands of the fake host, by name: D3B's read only, mine in memory. */
export const blueprintCommands = {
  blueprints: (state: FakeState) => ({
    blueprints: [...GIVEN.list.blueprints, ...[...state.blueprints.values()].map((one) => one.summary)],
    kept: [],
  }),
  blueprint_graphs: (state: FakeState, args: { id: string }) => {
    const graphs = GIVEN.graphs.find((one) => one.id === args.id) ?? state.blueprints.get(args.id)?.graphs;
    if (graphs === undefined) {
      throw { kind: "noSuchBlueprint" };
    }
    return graphs;
  },
  duplicate_blueprint: (state: FakeState, args: { id: string; texts: CopyTexts }) => {
    const summary = GIVEN.list.blueprints.find((one) => one.id === args.id) ?? state.blueprints.get(args.id)?.summary;
    const graphs = GIVEN.graphs.find((one) => one.id === args.id) ?? state.blueprints.get(args.id)?.graphs;
    if (summary === undefined || graphs === undefined) {
      throw { kind: "noSuchBlueprint" };
    }
    const id = slug(state, args.texts.name);
    const variables = summary.variables.map((variable) => ({ ...variable, ...args.texts.variables[variable.id] }));
    state.blueprints.set(id, {
      summary: {
        ...summary,
        id,
        name: args.texts.name,
        description: args.texts.description,
        given: false,
        basedOn: summary.given ? { id: summary.id, version: summary.version, newer: null } : summary.basedOn,
        variables,
      },
      graphs: { ...structuredClone(graphs), id },
      undo: [],
      redo: [],
    });
    return id;
  },
  delete_blueprint: (state: FakeState, args: { id: string }) => {
    mine(state, args.id);
    state.blueprints.delete(args.id);
    return null;
  },
  edit_blueprint: (state: FakeState, args: { id: string; graph: string; edit: GraphEdit_Deserialize }) => {
    const blueprint = mine(state, args.id);
    const graphs = edited(blueprint, args.graph, args.edit);
    blueprint.undo.push(blueprint.graphs);
    blueprint.redo = [];
    blueprint.graphs = graphs;
    return graphs;
  },
  undo_blueprint: (state: FakeState, args: { id: string }) => step(state, args.id, "undo"),
  redo_blueprint: (state: FakeState, args: { id: string }) => step(state, args.id, "redo"),
  // The fake host has no files: the system's dialogs are cancelled, and a dropped file is no blueprint.
  export_blueprint: () => null,
  pick_shared: () => null,
};
