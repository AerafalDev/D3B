import i18next from "i18next";
import { beforeAll, describe, expect, it } from "vitest";
import type { GraphNode } from "@/blueprint/node/node-sentence.ts";
import { initI18n } from "@/i18n/i18n.ts";
import { chosenNode, graphElements, UNPLACED_STEP, UNPLACED_X } from "./graph-elements.ts";

const pin = (id: string, side: "in" | "out", carries: string) =>
  ({ id, side, carries, default: null }) as GraphNode["pins"][number];

const node = (id: string, more: object): GraphNode =>
  ({
    id,
    does: "kind",
    kind: "go_to_zone",
    family: "action",
    fromStep: 4,
    pins: [],
    inputs: {},
    position: null,
    event: null,
    ...more,
  }) as GraphNode;

const graph = {
  id: "events",
  name: "Event graph",
  function: false,
  nodes: [
    node("go", { position: [240, 0], pins: [pin("run", "in", "exec"), pin("zone", "in", "zone")] }),
    node("zone", {
      does: "get",
      variable: "zone",
      family: "variable",
      fromStep: null,
      pins: [pin("value", "out", "zone")],
    }),
    node("start", { kind: "on_start", family: "event", fromStep: null, pins: [pin("then", "out", "exec")] }),
  ],
  wires: [
    { from: ["start", "then"], to: ["go", "run"] },
    { from: ["zone", "value"], to: ["go", "zone"] },
  ],
} as never;

describe("a graph's elements", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("fr");
  });

  it("puts each node where the file says, the others one under the other on the left", () => {
    const { nodes } = graphElements(graph, new Map([["zone", "Zone"]]));
    expect(nodes.map((one) => [one.id, one.position.x, one.position.y])).toEqual([
      ["go", 240, 0],
      ["zone", UNPLACED_X, 0],
      ["start", UNPLACED_X, UNPLACED_STEP],
    ]);
  });

  it("draws a get as a pill with its variable's name and type, the others as boxes", () => {
    const { nodes } = graphElements(graph, new Map([["zone", "Zone"]]));
    expect(nodes.map((one) => one.type)).toEqual(["box", "pill", "box"]);
    expect(nodes[1]?.data).toEqual({ name: "Zone", valueType: "zone", faulty: false });
  });

  it("draws a list or ranges read as a pill that says so", () => {
    const listed = (one: GraphNode): GraphNode =>
      one.does === "get" ? { ...one, pins: one.pins.map((it) => ({ ...it, list: true })) } : one;
    // The fixture is typed `never` to stand for a whole graph; its nodes are this file's.
    const drawn = graph as unknown as { nodes: GraphNode[] };
    const shown = { ...drawn, nodes: drawn.nodes.map(listed) } as never;
    const { nodes } = graphElements(shown, new Map([["zone", "Zone"]]));
    expect(nodes[1]?.data).toEqual({ name: "Zone", valueType: "zone", list: true, faulty: false });
  });

  it("joins each wire's ends by their pins, classed by what its source carries, drawn as the graph's wire", () => {
    const { edges } = graphElements(graph, new Map());
    expect(
      edges.map((edge) => [edge.source, edge.sourceHandle, edge.target, edge.targetHandle, edge.className, edge.type]),
    ).toEqual([
      ["start", "then", "go", "run", "blueprint-type-exec", "wire"],
      ["zone", "value", "go", "zone", "blueprint-type-zone", "wire"],
    ]);
  });

  it("marks the nodes a problem names, and draws the one chosen chosen", () => {
    const { nodes } = graphElements(graph, new Map(), new Set(["go", "zone"]), "start");
    expect(nodes.map((one) => [one.id, one.data.faulty, one.selected])).toEqual([
      ["go", true, false],
      ["zone", true, false],
      ["start", false, true],
    ]);
  });

  it("reads the node chosen from React Flow's changes, by a click or Enter, and none from others", () => {
    expect(
      chosenNode([
        { type: "select", id: "go", selected: false },
        { type: "select", id: "start", selected: true },
      ]),
    ).toBe("start");
    expect(chosenNode([{ type: "select", id: "go", selected: false }])).toBeNull();
    expect(chosenNode([{ type: "remove", id: "go" }])).toBeNull();
  });
  it("draws a value compact, knowing which of its inputs a wire feeds", () => {
    const valued = {
      id: "events",
      name: "Event graph",
      function: false,
      nodes: [
        node("lt", {
          kind: "less",
          family: "value",
          fromStep: null,
          pins: [pin("a", "in", "number"), pin("b", "in", "number"), pin("value", "out", "bool")],
        }),
        node("lvl", { kind: "level", family: "query", fromStep: null, pins: [pin("value", "out", "number")] }),
      ],
      wires: [{ from: ["lvl", "value"], to: ["lt", "a"] }],
    } as never;
    const { nodes } = graphElements(valued, new Map());
    const lt = nodes.find((one) => one.id === "lt");
    expect([lt?.type, lt?.type === "value" ? lt.data.wired : null]).toEqual(["value", ["a"]]);
    expect(lt?.ariaLabel, "its whole sentence names it when focused").toMatch(/\S/);
    expect(lt?.ariaLabel).not.toContain("[object");
    expect(nodes.find((one) => one.id === "lvl")?.type, "a query stays a box").toBe("box");
  });
});
