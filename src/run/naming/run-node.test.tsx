import { renderHook } from "@testing-library/react";
import i18next from "i18next";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import type { GraphNode } from "@/blueprint/node/node-sentence.ts";
import { initI18n } from "@/i18n/i18n.ts";

const backEnd = vi.hoisted(() => ({ graphs: vi.fn() }));
vi.mock("@/bindings.ts", () => ({ commands: { blueprintGraphs: backEnd.graphs }, events: {} }));

const { useNodeSentence } = await import("./run-node.ts");
const { useGraphs } = await import("@/blueprint/graph-store.ts");
const { useLibrary } = await import("@/blueprint/blueprints-store.ts");

const finish = {
  id: "end",
  does: "kind",
  kind: "finish",
  family: "flow",
  pins: [],
  inputs: {},
  position: [0, 0],
  event: null,
} as unknown as GraphNode;

const graphs = {
  id: "mine",
  graphs: [
    { id: "events", name: "Events", function: false, inputs: [], outputs: [], nodes: [finish], wires: [], choices: [] },
  ],
  problems: [],
};

const AT = { blueprint: "mine", graph: "events", node: "end" };

describe("the sentence of the node a run works on", () => {
  beforeAll(async () => {
    initI18n();
    await i18next.changeLanguage("en");
  });
  beforeEach(() => {
    backEnd.graphs.mockReset().mockResolvedValue(graphs);
    useGraphs.setState({ read: {} });
    useLibrary.setState({ blueprints: [] });
  });

  it("reads the blueprint's graphs once, then says the node as the editor does", async () => {
    const { result, rerender } = renderHook(() => useNodeSentence(AT));
    expect(result.current).toBeNull();
    await vi.waitFor(() => expect(useGraphs.getState().read["mine"]?.state).toBe("read"));
    rerender();
    expect(result.current).toBe("Finish");
    expect(backEnd.graphs).toHaveBeenCalledTimes(1);
  });

  it("says nothing for no node, or a node its graph does not hold", async () => {
    expect(renderHook(() => useNodeSentence(null)).result.current).toBeNull();
    useGraphs.setState({ read: { mine: { state: "read", graphs } } as never });
    expect(renderHook(() => useNodeSentence({ ...AT, node: "gone" })).result.current).toBeNull();
    expect(renderHook(() => useNodeSentence({ ...AT, graph: "gone" })).result.current).toBeNull();
  });
});
