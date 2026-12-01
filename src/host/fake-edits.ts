import type {
  BlueprintGraphs_Serialize,
  BlueprintSummary_Serialize,
  GraphEdit_Deserialize,
  GraphView_Serialize,
  NodeDoes,
  NodeView_Serialize,
  PinCarries,
  PinSide,
} from "@/bindings.ts";

/** A blueprint of mine as the fake host keeps it at one step: as the Library lists it, and as the editor draws it. */
export interface FakeVersion {
  summary: BlueprintSummary_Serialize;
  graphs: BlueprintGraphs_Serialize;
}

/** What a node of a kind takes beyond its pins, as the back end writes it (`ipc::studio::fake_host`). */
type KindExtras = Pick<NodeView_Serialize, "adds" | "takesCases" | "takesText">;

/** An input of `carries` fed by an output of `from`, as `bot::edit`'s `fits` says but simpler: alike, or any. */
function fits(from: PinCarries, carries: PinCarries): boolean {
  if (from === "exec" || carries === "exec") {
    return from === carries;
  }
  return from === carries || [from, carries].some((one) => one === "wildcard" || one === "any");
}

/** An id no node of `graph` holds, from what the node does, as the back end's `free_id`: `notify`, `notify_2`. */
function freeId(graph: GraphView_Serialize, does: NodeDoes): string {
  const base =
    does.does === "kind" ? does.kind : does.does === "call" ? `call_${does.function}` : `${does.does}_${does.variable}`;
  const taken = (id: string) =>
    graph.nodes.some((node) => node.id === id) || graph.wires.some((wire) => wire.from[0] === id || wire.to[0] === id);
  let id = base;
  for (let n = 2; taken(id); n += 1) {
    id = `${base}_${n}`;
  }
  return id;
}

/** `wire` added in place of the one that fed its input, with the value typed there, or that left its flow output. */
function join(graph: GraphView_Serialize, wire: { from: [string, string]; to: [string, string] }, flow: boolean) {
  if (flow) {
    graph.wires = graph.wires.filter((one) => one.from.join() !== wire.from.join());
  } else {
    graph.wires = graph.wires.filter((one) => one.to.join() !== wire.to.join());
    const fed = graph.nodes.find((node) => node.id === wire.to[0]);
    if (fed !== undefined) {
      const { [wire.to[1]]: _, ...others } = fed.inputs;
      fed.inputs = others;
    }
  }
  graph.wires.push(wire);
}

/**
 * `edit` made on `version`'s graph `graph`, as `bot::edit` makes it but simpler: the fake host renames, moves, adds,
 * wires, deletes and sets values and texts, leaves the problems as they were, and refuses the other edits.
 */
export function edited(
  version: FakeVersion,
  graph: string,
  edit: GraphEdit_Deserialize,
  extras: (kind: string) => KindExtras,
): FakeVersion {
  // A blueprint's name is its own, whichever graph shows, as a variable is.
  if (edit.edit === "about") {
    return { ...version, summary: { ...version.summary, name: edit.name, description: edit.description } };
  }
  const graphs = structuredClone(version.graphs);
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
  const pin = (id: string, pinId: string, side: PinSide) => {
    const found = node(id).pins.find((one) => one.id === pinId && one.side === side);
    if (found === undefined) {
      throw { kind: "noSuchPin" };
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
      const choice = shown.choices.find((one) => JSON.stringify({ ...one, ...edit.node }) === JSON.stringify(one));
      if (choice === undefined) {
        throw { kind: "notAChoice" };
      }
      const made: NodeView_Serialize = {
        ...choice,
        ...(choice.does === "kind" ? extras(choice.kind) : {}),
        id: freeId(shown, edit.node),
        inputs: {},
        position: edit.position,
        event: null,
      };
      const dragged = edit.wiredTo;
      if (dragged !== undefined && dragged !== null) {
        const carries = pin(dragged.node, dragged.pin, dragged.side).carries;
        const out = dragged.side === "out";
        // The new node's first pin that fits the one dragged, as the back end's `to_new`, or the wire is refused.
        const theirs = made.pins.find(
          (one) => one.side !== dragged.side && (out ? fits(carries, one.carries) : fits(one.carries, carries)),
        );
        if (theirs === undefined) {
          throw { kind: "otherType" };
        }
        shown.nodes.push(made);
        const ends: [string, string][] = [
          [dragged.node, dragged.pin],
          [made.id, theirs.id],
        ];
        const [from, to] = out ? ends : [ends[1], ends[0]];
        if (from !== undefined && to !== undefined) {
          join(shown, { from, to }, (out ? carries : theirs.carries) === "exec");
        }
      } else {
        shown.nodes.push(made);
      }
      break;
    }
    case "wire": {
      const from = pin(edit.from[0], edit.from[1], "out").carries;
      const to = pin(edit.to[0], edit.to[1], "in").carries;
      if (!fits(from, to)) {
        throw { kind: "otherType" };
      }
      join(shown, { from: edit.from, to: edit.to }, from === "exec");
      break;
    }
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
      pin(edit.node, edit.pin, "in");
      const { [edit.pin]: _, ...others } = node(edit.node).inputs;
      node(edit.node).inputs =
        edit.value === undefined || edit.value === null ? others : { ...others, [edit.pin]: edit.value };
      break;
    }
    case "text":
      node(edit.node).options = { ...node(edit.node).options, text: edit.text };
      break;
    default:
      throw { kind: "notSaved", reason: `The fake host does not make the edit "${edit.edit}".` };
  }
  return { ...version, graphs };
}
