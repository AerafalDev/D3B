import type {
  BlueprintGraphs_Serialize,
  BlueprintSummary_Serialize,
  CopyTexts,
  GraphEdit_Deserialize,
  NodeView_Serialize,
} from "@/bindings.ts";
import { edited, type FakeVersion } from "./fake-edits.ts";
import type { FakeState } from "./fake-state.ts";
import given from "./given-blueprints.json";

/** D3B's own blueprints as the back end lists and draws them, written by `cargo test` (`ipc::studio::fake_host`). */
const GIVEN = given as unknown as {
  list: { blueprints: BlueprintSummary_Serialize[] };
  graphs: BlueprintGraphs_Serialize[];
  kinds: Record<string, Pick<NodeView_Serialize, "adds" | "takesCases" | "takesText">>;
};

/** One of my blueprints on the fake host: as it is now, and its steps to undo and redo. */
export interface FakeBlueprint {
  now: FakeVersion;
  undo: FakeVersion[];
  redo: FakeVersion[];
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

/** What a node of `kind` takes beyond its pins, as the back end wrote it for each kind the pickers offer. */
function extras(kind: string) {
  return GIVEN.kinds[kind] ?? {};
}

/** A step of my blueprint `id`'s undo or redo: it as it was, the version now kept to step back. */
function step(state: FakeState, id: string, from: "undo" | "redo"): BlueprintGraphs_Serialize {
  const blueprint = mine(state, id);
  const back = blueprint[from].pop();
  if (back !== undefined) {
    blueprint[from === "undo" ? "redo" : "undo"].push(blueprint.now);
    blueprint.now = back;
  }
  return blueprint.now.graphs;
}

/** The blueprints' commands of the fake host, by name: D3B's read only, mine in memory. */
export const blueprintCommands = {
  blueprints: (state: FakeState) => ({
    blueprints: [...GIVEN.list.blueprints, ...[...state.blueprints.values()].map((one) => one.now.summary)],
    kept: [],
  }),
  blueprint_graphs: (state: FakeState, args: { id: string }) => {
    const graphs = GIVEN.graphs.find((one) => one.id === args.id) ?? state.blueprints.get(args.id)?.now.graphs;
    if (graphs === undefined) {
      throw { kind: "noSuchBlueprint" };
    }
    return graphs;
  },
  duplicate_blueprint: (state: FakeState, args: { id: string; texts: CopyTexts }) => {
    const summary =
      GIVEN.list.blueprints.find((one) => one.id === args.id) ?? state.blueprints.get(args.id)?.now.summary;
    const graphs = GIVEN.graphs.find((one) => one.id === args.id) ?? state.blueprints.get(args.id)?.now.graphs;
    if (summary === undefined || graphs === undefined) {
      throw { kind: "noSuchBlueprint" };
    }
    const id = slug(state, args.texts.name);
    const variables = summary.variables.map((variable) => ({ ...variable, ...args.texts.variables[variable.id] }));
    state.blueprints.set(id, {
      now: {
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
      },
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
    const now = edited(blueprint.now, args.graph, args.edit, extras);
    // An edit that changes nothing is no step, as the back end's store keeps none.
    if (JSON.stringify(now) !== JSON.stringify(blueprint.now)) {
      blueprint.undo.push(blueprint.now);
      blueprint.redo = [];
      blueprint.now = now;
    }
    return blueprint.now.graphs;
  },
  undo_blueprint: (state: FakeState, args: { id: string }) => step(state, args.id, "undo"),
  redo_blueprint: (state: FakeState, args: { id: string }) => step(state, args.id, "redo"),
  // The fake host has no files: the system's dialogs are cancelled, and a dropped file is no blueprint.
  export_blueprint: () => null,
  pick_shared: () => null,
};
