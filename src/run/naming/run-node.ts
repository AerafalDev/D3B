import { useEffect, useMemo } from "react";
import { useTranslation } from "react-i18next";

import { useLibrary } from "@/blueprint/blueprints-store.ts";
import { givenText } from "@/blueprint/given-text.ts";
import { useGraphs } from "@/blueprint/graph-store.ts";
import { graphSentences } from "@/blueprint/node/node-sentence.ts";

/** The node a run works on: its blueprint's id, its graph's and its own. */
export interface RunNode {
  blueprint: string;
  graph: string;
  node: string;
}

/**
 * The sentence of the node a run works on, as its blueprint's graph says it (B9, the owner's mock-up of 2026-12-01):
 * the blueprint's graphs read once when not read yet, its variables and functions named as the editor names them;
 * `null` until they are read, or for a node they do not hold.
 */
export function useNodeSentence(at: RunNode | null): string | null {
  const blueprint = useLibrary((store) => store.blueprints.find((one) => one.id === at?.blueprint));
  const read = useGraphs((store) => (at === null ? undefined : store.read[at.blueprint]));
  const load = useGraphs((store) => store.load);
  useEffect(() => {
    if (at !== null && read === undefined) {
      void load(at.blueprint);
    }
  }, [at, read, load]);
  const { i18n } = useTranslation();
  const blueprintId = at?.blueprint;
  const graphId = at?.graph;
  const nodeId = at?.node;
  // Computed again only when the graphs, the blueprint or the language change: the line renders each second.
  // biome-ignore lint/correctness/useExhaustiveDependencies: the language changes every sentence, read through i18next
  return useMemo(() => {
    if (blueprintId === undefined || read?.state !== "read") {
      return null;
    }
    const graph = read.graphs.graphs.find((one) => one.id === graphId);
    if (graph === undefined || nodeId === undefined) {
      return null;
    }
    const word = (path: string, fallback: string) =>
      blueprint?.given === true ? givenText(blueprint.id, path, fallback) : fallback;
    const names = new Map<string, string>([
      ...(blueprint?.variables ?? []).map(
        (variable) => [variable.id, word(`variables.${variable.id}.name`, variable.name)] as const,
      ),
      ...read.graphs.graphs
        .filter((one) => one.function)
        .map((one) => [one.id, word(`graphs.${one.id}`, one.name)] as const),
    ]);
    const parts = graphSentences(graph, names).get(nodeId);
    return parts === undefined ? null : parts.map((part) => ("text" in part ? part.text : part.chip)).join("");
  }, [blueprintId, graphId, nodeId, read, blueprint, i18n.language]);
}
