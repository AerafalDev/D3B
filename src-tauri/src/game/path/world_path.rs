//! The journey from map to map over the client's world graph.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use super::criterion::{Answer, At, Criterion, Facts};
use crate::data::{Transition, WorldGraph};

/// Where a character stands in the world graph: a map, and the zone of its cell (its `linkedZone`'s high four bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Place {
    pub map: i64,
    pub zone: i32,
}

/// One map change of a journey: the way taken, from a place to the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hop {
    pub from: Place,
    /// Where the graph says the transition leads; a scroll with an action leads there, not to the map it asks for
    /// (verified on 3.7.13.17, study `map-change`: 924 of 924).
    pub to: Place,
    pub transition: Transition,
}

/// Why no journey was found, met in normal use: the kind reading it says so.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum WorldPathError {
    /// The character's map and zone have no vertex: a zone the graph leaves out, which has no way out (186 maps of
    /// 3.7.12.12 hold one, `main` client.md), or a map of another build. A vertex with no way out gives `OutOfReach`.
    #[error("map {} zone {} is not in the world graph", .0.map, .0.zone)]
    Unknown(Place),
    /// No way reaches them: `closed` counts the ways met on the search whose every transition a criterion closed,
    /// unmet or unknown, so that the "no path" says why (the owner, 2026-12-01).
    #[error("no journey from map {} zone {} reaches the maps asked ({closed} ways closed by their criteria)", from.map, from.zone)]
    OutOfReach { from: Place, closed: usize },
}

/// A way out of a vertex: the vertex it leads to, and its transitions, each with its criterion read once.
type Way = (usize, Vec<(Transition, Option<Criterion>)>);

/// The world graph, read once for its journeys: each vertex's ways out that a character may take.
#[derive(Debug, Clone)]
pub(crate) struct WorldPaths {
    places: Vec<Place>,
    index: HashMap<Place, usize>,
    /// For each vertex, the vertex each way leads to and its transitions, each with its criterion read once, in the
    /// graph's order.
    ways: Vec<Vec<Way>>,
}

/// What a map change costs: every one the same, the character walks across a map or the server moves it (inferred,
/// the C# version's `WorldPathfinder`, `main`).
const CHANGE: u32 = 1;

impl WorldPaths {
    /// The journeys of `graph`. A transition with a criterion is left out until criteria are answered (a later
    /// slice): the C# version followed one only when its criterion was met (`main` D71); D3B's first slice takes no
    /// risk on a door it may not open. An edge naming a vertex the graph lacks is left out too.
    pub(crate) fn new(graph: &WorldGraph) -> Self {
        let places: Vec<Place> = graph
            .vertices
            .iter()
            .map(|vertex| Place {
                map: vertex.map_id,
                zone: vertex.zone,
            })
            .collect();
        let index = places.iter().enumerate().map(|(at, place)| (*place, at)).collect();
        let by_uid: HashMap<u64, usize> = graph
            .vertices
            .iter()
            .enumerate()
            .map(|(at, vertex)| (vertex.uid, at))
            .collect();
        let mut ways = vec![Vec::new(); places.len()];
        for edge in &graph.edges {
            let (Some(&from), Some(&to)) = (by_uid.get(&edge.from), by_uid.get(&edge.to)) else {
                continue;
            };
            let transitions = edge
                .transitions
                .iter()
                .map(|transition| (transition.clone(), criterion_of(transition)))
                .collect();
            ways[from].push((to, transitions));
        }
        Self { places, index, ways }
    }

    /// The fewest map changes from `from` to any zone of the nearest of `maps`, each way by its first transition
    /// whose criterion `facts` meet on the map it leaves (strict, `main` D71: unmet and unknown close it): none when it
    /// stands on one already, and `OutOfReach` when `maps` is empty.
    pub(crate) fn journey(&self, from: Place, maps: &[i64], facts: &Facts) -> Result<Vec<Hop>, WorldPathError> {
        if maps.contains(&from.map) {
            return Ok(Vec::new());
        }
        let &start = self.index.get(&from).ok_or(WorldPathError::Unknown(from))?;
        let mut costs = vec![u32::MAX; self.places.len()];
        let mut previous: Vec<Option<(usize, usize, usize)>> = vec![None; self.places.len()];
        let mut closed = 0;
        let mut open = BinaryHeap::new();
        costs[start] = 0;
        open.push(Reverse((0, start)));
        while let Some(Reverse((spent, at))) = open.pop() {
            if spent > costs[at] {
                continue;
            }
            if maps.contains(&self.places[at].map) {
                return Ok(self.hops(&previous, at));
            }
            let here = At {
                map: Some(self.places[at].map),
                ..At::default()
            };
            for (way, (to, transitions)) in self.ways[at].iter().enumerate() {
                let open_by = transitions.iter().position(|(_, criterion)| {
                    criterion
                        .as_ref()
                        .is_none_or(|criterion| criterion.answer(facts, here) == Answer::Met)
                });
                let Some(transition) = open_by else {
                    closed += 1;
                    continue;
                };
                let reached = spent + CHANGE;
                if reached < costs[*to] {
                    costs[*to] = reached;
                    previous[*to] = Some((at, way, transition));
                    open.push(Reverse((reached, *to)));
                }
            }
        }
        Err(WorldPathError::OutOfReach { from, closed })
    }

    fn hops(&self, previous: &[Option<(usize, usize, usize)>], end: usize) -> Vec<Hop> {
        let mut hops = Vec::new();
        let mut at = end;
        while let Some((before, way, which)) = previous[at] {
            let (transition, _) = &self.ways[before][way].1[which];
            hops.push(Hop {
                from: self.places[before],
                to: self.places[at],
                transition: transition.clone(),
            });
            at = before;
        }
        hops.reverse();
        hops
    }
}

/// The criterion of `transition`, read once; none when it has none.
fn criterion_of(transition: &Transition) -> Option<Criterion> {
    transition
        .criterion
        .as_deref()
        .filter(|criterion| !criterion.trim().is_empty())
        .map(Criterion::read)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Edge, TransitionType, Vertex};

    // The extractor's own tests write these files byte for byte (tools/extractor/tests/Graph/GraphTablesTests.cs).
    const VERTICES: &str = include_str!("../../../../tools/extractor/tests/fixtures/world/world-graph-vertices.json");
    const EDGES: &str = include_str!("../../../../tools/extractor/tests/fixtures/world/world-graph-edges.json");

    fn graph(vertices: &str, edges: &str) -> WorldGraph {
        let vertices: Vec<Vertex> = serde_json::from_str(vertices).unwrap_or_else(|error| panic!("{error}"));
        let edges: Vec<Edge> = serde_json::from_str(edges).unwrap_or_else(|error| panic!("{error}"));
        WorldGraph { vertices, edges }
    }

    fn way(kind: &str, cell: i32, map: i64, criterion: &str) -> String {
        let criterion = if criterion.is_empty() {
            "null".to_owned()
        } else {
            format!("\"{criterion}\"")
        };
        let (skill, element) = if kind == "interactive" {
            ("184", "9")
        } else {
            ("null", "null")
        };
        format!(
            r#"{{"type":"{kind}","direction":255,"cellId":{cell},"skillId":{skill},"mapId":{map},"elementId":{element},"criterion":{criterion}}}"#
        )
    }

    /// Maps 1 to 6, zone 1, and map 1's zone 2, which no way leaves: 1 → 2 by a scroll (a door with a criterion
    /// first), 2 → 3 by a map action, 3 → 4 by a door, 1 → 5 by a scroll asking for map 7, 3 → 6 by a door with a
    /// criterion only, and an edge to a vertex the graph lacks.
    fn world() -> WorldPaths {
        let vertices = r#"[{"uid":0,"mapId":1,"zone":1},{"uid":1,"mapId":2,"zone":1},{"uid":2,"mapId":3,"zone":1},
            {"uid":3,"mapId":4,"zone":1},{"uid":4,"mapId":5,"zone":1},{"uid":5,"mapId":1,"zone":2},
            {"uid":6,"mapId":6,"zone":1}]"#;
        let edge = |from: u64, to: u64, ways: &[String]| {
            format!(r#"{{"from":{from},"to":{to},"transitions":[{}]}}"#, ways.join(","))
        };
        let edges = [
            edge(0, 1, &[way("interactive", 300, 2, "PZ=1"), way("scroll", 13, 2, "")]),
            edge(0, 4, &[way("scrollAction", 6, 7, "")]),
            edge(1, 2, &[way("mapAction", 300, 3, "")]),
            edge(2, 3, &[way("interactive", 301, 4, "")]),
            edge(2, 6, &[way("interactive", 302, 6, "PZ=1")]),
            edge(3, 42, &[way("scroll", 13, 9, "")]),
        ];
        WorldPaths::new(&graph(vertices, &format!("[{}]", edges.join(","))))
    }

    const HOME: Place = Place { map: 1, zone: 1 };

    fn kinds(hops: &[Hop]) -> Vec<(TransitionType, i64)> {
        hops.iter().map(|hop| (hop.transition.kind, hop.to.map)).collect()
    }

    #[test]
    fn goes_by_a_scroll_a_map_action_and_a_door() {
        let hops = world()
            .journey(HOME, &[4], &Facts::default())
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            kinds(&hops),
            [
                (TransitionType::Scroll, 2),
                (TransitionType::MapAction, 3),
                (TransitionType::Interactive, 4)
            ]
        );
        assert_eq!(hops[0].from, HOME);
        assert_eq!(hops[1].transition.cell_id, 300);
        assert!(hops.windows(2).all(|pair| pair[0].to == pair[1].from));
    }

    #[test]
    fn lands_where_a_scroll_with_an_action_leads() {
        let hops = world()
            .journey(HOME, &[5, 4], &Facts::default())
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            kinds(&hops),
            [(TransitionType::ScrollAction, 5)],
            "the nearest of the maps asked"
        );
        assert_eq!(hops[0].transition.map_id, 7, "the map the client asks for");
    }

    #[test]
    fn skips_a_transition_with_a_criterion() {
        let hops = world()
            .journey(HOME, &[2], &Facts::default())
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(kinds(&hops), [(TransitionType::Scroll, 2)]);
        assert_eq!(
            world().journey(HOME, &[6], &Facts::default()),
            Err(WorldPathError::OutOfReach { from: HOME, closed: 1 }),
            "its only way has a criterion"
        );
    }

    #[test]
    fn follows_a_transition_whose_criterion_the_character_meets() {
        let vertices = r#"[{"uid":0,"mapId":1,"zone":1},{"uid":1,"mapId":2,"zone":1}]"#;
        let edges = format!(
            r#"[{{"from":0,"to":1,"transitions":[{},{}]}}]"#,
            way("interactive", 300, 2, "PZ=1"),
            way("interactive", 301, 2, "PL>50")
        );
        let paths = WorldPaths::new(&graph(vertices, &edges));
        let strong = Facts {
            level: Some(60),
            ..Facts::default()
        };
        let hops = paths
            .journey(HOME, &[2], &strong)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            hops[0].transition.cell_id, 301,
            "the door whose criterion is met, the unknown one closed"
        );
        let weak = Facts {
            level: Some(20),
            ..Facts::default()
        };
        assert_eq!(
            paths.journey(HOME, &[2], &weak),
            Err(WorldPathError::OutOfReach { from: HOME, closed: 1 })
        );
    }

    #[test]
    fn has_no_map_change_on_a_map_asked() {
        assert_eq!(world().journey(HOME, &[3, 1], &Facts::default()), Ok(Vec::new()));
    }

    #[test]
    fn types_a_map_out_of_reach_and_a_place_the_graph_lacks() {
        let closed = Place { map: 1, zone: 2 };
        assert_eq!(
            world().journey(closed, &[2], &Facts::default()),
            Err(WorldPathError::OutOfReach {
                from: closed,
                closed: 0
            })
        );
        assert_eq!(
            world().journey(Place { map: 4, zone: 1 }, &[1], &Facts::default()),
            Err(WorldPathError::OutOfReach {
                from: Place { map: 4, zone: 1 },
                closed: 0
            })
        );
        assert_eq!(
            world().journey(HOME, &[9], &Facts::default()),
            Err(WorldPathError::OutOfReach { from: HOME, closed: 1 }),
            "an edge to no vertex is left out, not followed; the door to map 6 closed by its criterion"
        );
        let nowhere = Place { map: 99, zone: 1 };
        assert_eq!(
            world().journey(nowhere, &[1], &Facts::default()),
            Err(WorldPathError::Unknown(nowhere))
        );
    }

    #[test]
    fn crosses_the_extractors_graph_by_its_scroll() {
        let paths = WorldPaths::new(&graph(VERTICES, EDGES));
        let from = Place {
            map: 54_164_787,
            zone: 1,
        };
        let hops = paths
            .journey(from, &[54_164_788], &Facts::default())
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(kinds(&hops), [(TransitionType::Scroll, 54_164_788)]);
        assert_eq!((hops[0].transition.direction, hops[0].transition.cell_id), (6, 6));
        let back = Place {
            map: 54_164_788,
            zone: 1,
        };
        assert_eq!(
            paths.journey(back, &[54_164_787], &Facts::default()),
            Err(WorldPathError::OutOfReach { from: back, closed: 0 })
        );
    }
}
