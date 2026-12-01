//! The cells a map is left from by a scroll (inferred, `main` D73, measured on 3.7.12.12 and the C# version's
//! `ExitCells`): the walkable cells of the character's zone on the edge in the scroll's direction that the client marks
//! as leaving the map that way, or along a diagonal next to it but only on a corner, and the transition's own cell,
//! which lies on that edge. The client left from such cells; the server took one edge cell marked nowhere, and
//! ignored a request from a corner marked for the other edge and from a cell off the edge.

use crate::data::{CELL_COUNT, MapData};

use super::grid;
use super::ground::Ground;

/// The zone of `cell` on `map`: its `linkedZone`'s high four bits, the world graph's.
pub(crate) fn zone_of(map: &MapData, cell: u16) -> Option<i32> {
    map.linked_zone.get(usize::from(cell)).map(|zone| i32::from(zone >> 4))
}

/// The cells of `map`, walkable on `ground`, a scroll in `direction` (0 east, clockwise to 7) leaves the zone `zone`
/// from, `own` the transition's cell, in order of cell.
pub(crate) fn exits(map: &MapData, ground: &Ground, zone: i32, direction: u8, own: Option<u16>) -> Vec<u16> {
    let turn = |by: u8| (direction + by) % grid::DIRECTIONS;
    let marked = |cell: u16, direction: u8| {
        map.map_change
            .get(&cell)
            .is_some_and(|change| change & (1 << direction) != 0)
    };
    let on_edge = |cell: u16, direction: u8| grid::neighbour(cell, direction).is_none();
    let corner = |cell: u16| on_edge(cell, turn(2)) || on_edge(cell, turn(6));
    (0..u16::try_from(CELL_COUNT).unwrap_or(u16::MAX))
        .filter(|&cell| {
            let leaves = Some(cell) == own
                || (on_edge(cell, direction)
                    && (marked(cell, direction) || (corner(cell) && (marked(cell, turn(1)) || marked(cell, turn(7))))));
            leaves && ground.walkable(cell) && zone_of(map, cell) == Some(zone)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::path::ground::tests::open_map;

    const EAST: u8 = 0;

    /// An open map whose east edge cells (column 13) of rows 10 to 12 are marked east, and its zones all 1.
    fn marked_east() -> MapData {
        let mut map = open_map();
        for cell in [153, 167, 181] {
            map.map_change.insert(cell, 1 << EAST);
        }
        map
    }

    #[test]
    fn a_scroll_leaves_from_the_marked_cells_of_its_edge() {
        let map = marked_east();
        assert_eq!(exits(&map, &Ground::of(&map), 1, EAST, None), [153, 167, 181]);
    }

    #[test]
    fn a_cell_marked_for_the_edge_but_off_it_is_no_exit() {
        let mut map = marked_east();
        map.map_change.insert(152, 1 << EAST);
        assert_eq!(exits(&map, &Ground::of(&map), 1, EAST, None), [153, 167, 181]);
    }

    #[test]
    fn a_cell_of_another_zone_or_not_walkable_is_no_exit() {
        let mut map = marked_east();
        map.linked_zone[153] = 2 << 4;
        map.flags[167] = 0;
        assert_eq!(exits(&map, &Ground::of(&map), 1, EAST, None), [181]);
        assert_eq!(exits(&map, &Ground::of(&map), 2, EAST, None), [153]);
    }

    #[test]
    fn a_diagonals_mark_counts_on_a_corner_only() {
        let mut map = open_map();
        // South-east (1): the corner 559 (row 39, column 13) and 41 (row 2, column 13) off any corner.
        map.map_change.insert(559, 1 << 1);
        map.map_change.insert(41, 1 << 1);
        assert_eq!(exits(&map, &Ground::of(&map), 1, EAST, None), [559]);
    }

    #[test]
    fn the_south_edge_is_two_rows_deep_and_its_corners_take_a_diagonal() {
        const SOUTH: u8 = 2;
        let mut map = open_map();
        // Rows 38 and 39 (cells 532 to 559) are on the south edge; row 37 is not.
        for cell in [520, 535, 549] {
            map.map_change.insert(cell, 1 << SOUTH);
        }
        // South-east (1) on the corner 559, and on 545 (row 38, column 13), the corner of the east edge too.
        map.map_change.insert(559, 1 << 1);
        map.map_change.insert(545, 1 << 1);
        // South-west (3) on 540 (row 38, column 8), no corner.
        map.map_change.insert(540, 1 << 3);
        assert_eq!(exits(&map, &Ground::of(&map), 1, SOUTH, None), [535, 545, 549, 559]);
    }

    #[test]
    fn the_transitions_own_cell_is_an_exit_marked_or_not() {
        let map = marked_east();
        assert_eq!(exits(&map, &Ground::of(&map), 1, EAST, Some(195)), [153, 167, 181, 195]);
    }

    #[test]
    fn a_cells_zone_is_its_linked_zones_high_bits() {
        let mut map = open_map();
        map.linked_zone[7] = (3 << 4) | 5;
        assert_eq!(zone_of(&map, 7), Some(3));
        assert_eq!(zone_of(&map, 560), None);
    }
}
