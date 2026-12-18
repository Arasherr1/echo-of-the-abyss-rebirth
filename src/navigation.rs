//! Stateless enemy pursuit for the single rectangular wall in each realm.
use crate::config::{ARENA_NORTH_LIMIT, ARENA_SOUTH_LIMIT, ARENA_X_LIMIT};
use crate::simulation::Realm;
use crate::world::{realm_index, Region, Wall};

type Point = (f32, f32);

fn in_arena((x, z): Point) -> bool {
    x.abs() <= ARENA_X_LIMIT && (ARENA_NORTH_LIMIT..=ARENA_SOUTH_LIMIT).contains(&z)
}

fn distance(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

// Each route around a single rectangle needs at most two corners. A small
// offset keeps rounding at a corner outside the open collision rectangle.
fn detour(wall: &Wall, from: Point, target: Point) -> Option<Point> {
    const CLEARANCE: f32 = 0.01;
    let (half_x, half_z) = wall.collision_half_extents();
    let left = wall.x - (half_x + CLEARANCE);
    let right = wall.x + (half_x + CLEARANCE);
    let north = wall.z - (half_z + CLEARANCE);
    let south = wall.z + (half_z + CLEARANCE);
    let corners = [(left, north), (right, north), (left, south), (right, south)];
    let mut shortest = f32::INFINITY;
    let mut next = None;

    for first in corners {
        if first == from || !in_arena(first) || wall.blocks_segment(from, first) {
            continue;
        }
        for last in corners {
            // first == last represents a one-corner route.
            if !in_arena(last)
                || wall.blocks_segment(first, last)
                || wall.blocks_segment(last, target)
            {
                continue;
            }
            let length = distance(from, first) + distance(first, last) + distance(last, target);
            // Stable corner order breaks ties without needing a random source.
            if length < shortest {
                shortest = length;
                next = Some(first);
            }
        }
    }
    next
}

/// Return the next XZ position for an approaching foe. The caller owns speed,
/// the gameplay clock, and whether the foe may move or attack this step.
pub fn pursuit_step(
    region: &Region,
    realm: Realm,
    from: Point,
    target: Point,
    max_distance: f32,
) -> Point {
    if !max_distance.is_finite()
        || max_distance <= 0.
        || !in_arena(from)
        || !in_arena(target)
        || from == target
    {
        return from;
    }
    let wall = &region.walls[realm_index(realm)];
    if wall.blocks(from.0, from.1) || wall.blocks(target.0, target.1) {
        return from;
    }
    let waypoint = if wall.blocks_segment(from, target) {
        let Some(corner) = detour(wall, from, target) else {
            return from;
        };
        corner
    } else {
        target
    };

    // Stop at a turn. A straight segment across two legs could cut the wall.
    let length = distance(from, waypoint);
    if length <= max_distance {
        return waypoint;
    }
    let fraction = max_distance / length;
    let next = (
        from.0 + (waypoint.0 - from.0) * fraction,
        from.1 + (waypoint.1 - from.1) * fraction,
    );
    if !in_arena(next) || wall.blocks(next.0, next.1) || wall.blocks_segment(from, next) {
        return from;
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::REGIONS;

    fn follow(region: &Region, realm: Realm, start: Point, target: Point, budget: f32) {
        let mut from = start;
        for _ in 0..800 {
            let next = pursuit_step(region, realm, from, target, budget);
            assert!(in_arena(next));
            assert!(!region.blocked(realm, next.0, next.1));
            assert!(region.clear_between(realm, from, next));
            assert!(distance(from, next) <= budget + 1e-5);
            assert_ne!(from, next, "{} {realm:?} stuck at {from:?}", region.name);
            if next == target {
                return;
            }
            from = next;
        }
        panic!("{} {realm:?} failed to reach {target:?}", region.name);
    }

    #[test]
    fn aligned_pursuit_clears_both_sides_of_every_realm_wall() {
        for region in &REGIONS {
            for realm in [Realm::Living, Realm::Hollow] {
                let wall = region.walls[realm_index(realm)];
                let (x, z) = (wall.x, wall.z);
                let (hx, hz) = wall.collision_half_extents();
                let (a, b) = if wall.depth > wall.width {
                    ((x - hx - 0.25, z), (x + hx + 0.25, z))
                } else {
                    ((x, z - hz - 0.25), (x, z + hz + 0.25))
                };
                assert!(!region.clear_between(realm, a, b));
                for budget in [1.65 / 120., 2.55 * 0.05] {
                    follow(region, realm, a, b, budget);
                    follow(region, realm, b, a, budget);
                }
            }
        }
    }

    #[test]
    fn open_paths_keep_speed_and_stop_at_the_target() {
        let region = &REGIONS[0];
        let from = (-5., 0.);
        let to = (-1., 0.);
        assert_eq!(
            pursuit_step(region, Realm::Hollow, from, to, 0.25),
            (-4.75, 0.)
        );
        assert_eq!(pursuit_step(region, Realm::Hollow, from, to, 10.), to);
        assert_eq!(pursuit_step(region, Realm::Living, from, from, 1.), from);
    }

    #[test]
    fn detours_choose_the_nearer_end_and_react_to_a_moving_target() {
        let region = &REGIONS[0];
        let from = (-4., 0.);
        let step = |target| pursuit_step(region, Realm::Living, from, target, 0.1);
        assert!(step((-2., -2.)).1 < 0.);
        assert!(step((-2., 2.)).1 > 0.);
        assert!(step((-2., 0.)).1 < 0.);
        assert_eq!(step((-5., 0.)), (-4.1, 0.));
    }

    #[test]
    fn a_large_step_stops_at_the_corner_instead_of_crossing_the_wall() {
        let region = &REGIONS[0];
        let from = (-4., 1.);
        let to = (-2., 3.);
        assert!(!region.clear_between(Realm::Living, from, to));
        let turn = pursuit_step(region, Realm::Living, from, to, 20.);
        assert_ne!(turn, to);
        assert!(region.clear_between(Realm::Living, from, turn));
        assert_eq!(pursuit_step(region, Realm::Living, turn, to, 20.), to);
    }

    #[test]
    fn blocked_destinations_and_unreachable_routes_do_not_move() {
        let mut region = REGIONS[0];
        let from = (-4., 0.);
        let to = (-2., 0.);
        for budget in [0., -0.1, f32::NAN, f32::INFINITY] {
            assert_eq!(pursuit_step(&region, Realm::Living, from, to, budget), from);
        }
        for invalid in [(-3., 0.), (8., 0.), (0., -6.), (f32::NAN, 0.)] {
            assert_eq!(
                pursuit_step(&region, Realm::Living, from, invalid, 0.1),
                from
            );
        }
        region.walls[0].depth = 30.;
        assert_eq!(pursuit_step(&region, Realm::Living, from, to, 0.1), from);
    }
}
