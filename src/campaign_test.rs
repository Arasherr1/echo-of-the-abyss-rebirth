//! Full campaign regression using the real gameplay schedule and semantic inputs.
//! No rendering, hardware adapter or filesystem access in this test.
use super::*;
use crate::game_state::GameState;
use bevy::state::app::StatesPlugin;
use echo_rebirth::{
    combat::{Kind, Phase},
    navigation::pursuit_step,
    world::realm_index,
};
use features::{Frame, FramePlugin, GameplayStep, Step};
use std::time::Duration;

struct Session {
    app: App,
    hero: Entity,
}

impl Session {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_resource::<Time>()
            .init_resource::<Controls>()
            .init_resource::<Run>()
            .init_resource::<WorldState>()
            .init_resource::<Encounter>()
            .init_resource::<HudStatus>()
            .init_resource::<front::Front>()
            .init_resource::<immersion::Immersion>()
            .add_plugins((GameStatePlugin, FramePlugin))
            .add_systems(GameplayStep, expedition::flow.in_set(Step::Flow))
            .add_systems(GameplayStep, encounter::reset.in_set(Step::Reset))
            .add_systems(GameplayStep, expedition::layout.in_set(Step::Layout))
            .add_systems(
                GameplayStep,
                (movement, shift, encounter::update)
                    .chain()
                    .in_set(Step::Act),
            )
            .add_systems(
                GameplayStep,
                (seals, expedition::interact).chain().in_set(Step::Interact),
            )
            .add_systems(OnExit(GameState::Playing), encounter::clear_buffer)
            .add_systems(
                Update,
                (|mut front: ResMut<front::Front>,
                  world: Res<WorldState>,
                  screen: Res<State<GameState>>| {
                    front::sync_checkpoint(&mut front, &world, *screen.get());
                })
                .in_set(Frame::Persistence),
            );
        let hero = app
            .world_mut()
            .spawn((Wanderer, Transform::from_xyz(0., 0., 4.)))
            .id();
        for i in 0..3 {
            app.world_mut()
                .spawn((encounter::Enemy(i), Transform::default()));
        }
        app.update();
        let mut s = Self { app, hero };
        s.step(Vec2::ZERO, &[Input::New]);
        assert_eq!(s.screen(), GameState::Intro);
        assert!(s
            .app
            .world()
            .resource::<front::Front>()
            .profile
            .checkpoint
            .is_none());
        s.step(Vec2::ZERO, &[Input::Back]);
        assert_eq!(s.screen(), GameState::Playing);
        s
    }
    fn screen(&self) -> GameState {
        *self.app.world().resource::<State<GameState>>().get()
    }
    fn point(&self) -> Vec2 {
        let p = self
            .app
            .world()
            .get::<Transform>(self.hero)
            .unwrap()
            .translation;
        Vec2::new(p.x, p.z)
    }
    fn step(&mut self, axis: Vec2, commands: &[Input]) {
        let mut controls = self.app.world_mut().resource_mut::<Controls>();
        controls.clear();
        controls.movement = axis;
        for c in commands {
            controls.edge(*c);
        }
        self.app
            .world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_nanos(16_666_667));
        self.app.update();
    }
    // The test driver reads positions and geometry but acts only through Controls.
    // In particular it never edits HP, seals, region, transforms or screen state.
    fn play(&mut self, tick: usize) {
        let w = self.app.world();
        let route = &w.resource::<WorldState>().route;
        let run = &w.resource::<Run>().0;
        let b = &w.resource::<Encounter>();
        let region = route.region();
        let realm = run.realm;
        let pos = self.point();
        let mut edges = Vec::new();
        let mut destination = None;
        let mut travel_realm = realm;
        let mut speed = 1.;
        if let Some((foe, target)) = b
            .foes
            .iter()
            .zip(b.positions)
            .filter_map(|(f, p)| (f.alive() && f.realm == realm).then_some((f, Vec2::from(p?))))
            .min_by(|a, b| {
                a.1.distance_squared(pos)
                    .total_cmp(&b.1.distance_squared(pos))
            })
        {
            let distance = target.distance(pos);
            destination = Some(target);
            if distance < 0.65 {
                speed = 0.02;
            }
            if tick.is_multiple_of(6) && distance <= 1.7 {
                if matches!(foe.phase,Phase::Tell(t) if t<=0.19) && b.fighter.recovery <= 0.05 {
                    edges.push(Input::Parry);
                } else if !matches!(foe.phase,Phase::Tell(t) if t<=0.32) {
                    edges.push(Input::Light);
                }
            }
        } else if !b.cleared() {
            travel_realm = if realm == Realm::Living {
                Realm::Hollow
            } else {
                Realm::Living
            };
        } else if !route.shrines[route.current] {
            destination = Some(Vec2::from(region.shrine));
            if destination.unwrap().distance(pos) < 0.8 {
                edges.push(Input::Interact);
            }
        } else if !route.secrets[route.current] {
            travel_realm = Realm::Hollow;
            destination = Some(Vec2::from(region.secret));
            if travel_realm == realm && destination.unwrap().distance(pos) < 0.8 {
                edges.push(Input::Interact);
            }
        } else if run.seals != [true, true] {
            travel_realm = if !run.seals[realm_index(realm)] && route.seal_allowed(run, realm) {
                realm
            } else if realm == Realm::Living {
                Realm::Hollow
            } else {
                Realm::Living
            };
            destination = Some(Vec2::from(region.seals[realm_index(travel_realm)]));
        } else {
            destination = Some(Vec2::new(0., -6.2));
        }
        if travel_realm != realm {
            if region.blocked(travel_realm, pos.x, pos.y) {
                destination = Some(Vec2::new(0., 4.));
            } else {
                destination = None;
                if tick.is_multiple_of(4) {
                    edges.push(Input::ShiftRealm);
                }
            }
        }
        let axis = destination.map_or(Vec2::ZERO, |dest| {
            // Gate extends beyond pursuit's combat arena. The central path from
            // its north edge is clear in all authored arenas.
            let waypoint = if dest.y < -5.4 && pos.y < -5.25 && pos.x.abs() < 0.35 {
                dest
            } else {
                Vec2::from(pursuit_step(
                    region,
                    realm,
                    pos.into(),
                    (dest.x, dest.y.max(-5.35)),
                    0.06,
                ))
            };
            (waypoint - pos).normalize_or_zero() * speed
        });
        self.step(axis, &edges);
    }
}

#[test]
fn campaign_from_title_to_victory_through_real_commands() {
    let mut s = Session::new();
    let mut stages = [false; 3];
    let mut regions = [false; 3];
    for tick in 0..18_000 {
        if s.screen() != GameState::Playing {
            break;
        }
        let w = s.app.world();
        let route = &w.resource::<WorldState>().route;
        regions[route.current] = true;
        let checkpoint = w
            .resource::<front::Front>()
            .profile
            .checkpoint
            .as_ref()
            .unwrap();
        assert_eq!(
            checkpoint, route,
            "in-memory checkpoint follows entry and discoveries"
        );
        for f in &w.resource::<Encounter>().foes {
            if f.kind == Kind::HollowKing && f.alive() {
                // A realm change can occur on the next substep at a phase boundary.
                if f.realm == f.desired_realm() {
                    stages[usize::from(f.stage() - 1)] = true;
                }
            }
        }
        s.play(tick);
    }
    let w = s.app.world();
    let r = &w.resource::<WorldState>().route;
    let run = &w.resource::<Run>().0;
    assert_eq!(
        s.screen(),
        GameState::Victory,
        "route={r:?}, run={run:?}, position={:?}, foes={:?}",
        s.point(),
        w.resource::<Encounter>().foes
    );
    assert_eq!(regions, [true; 3]);
    assert_eq!(stages, [true; 3]);
    assert_eq!(r.completed, [true; 3]);
    assert_eq!(r.secrets, [true; 3]);
    assert_eq!(r.shrines, [true; 3]);
    assert!(w.resource::<front::Front>().profile.checkpoint.is_none());
    s.step(Vec2::ZERO, &[Input::Back]);
    assert_eq!(s.screen(), GameState::Title);
    s.step(Vec2::ZERO, &[Input::Continue]);
    assert_eq!(s.screen(), GameState::Title);
}

#[test]
fn defeat_without_input_and_retry_restore_region_entry() {
    let mut s = Session::new();
    for _ in 0..3000 {
        if s.screen() != GameState::Playing {
            break;
        }
        s.step(Vec2::ZERO, &[]);
    }
    assert_eq!(s.screen(), GameState::Defeat);
    s.step(Vec2::ZERO, &[Input::Retry]);
    assert_eq!(s.screen(), GameState::Playing);
    assert_eq!(s.point(), Vec2::new(0., 4.));
    let w = s.app.world();
    assert_eq!(w.resource::<Run>().0.health, 100.);
    assert_eq!(w.resource::<Encounter>().remaining(), 3);
    assert_eq!(w.resource::<WorldState>().route.current, 0);
    assert_eq!(
        w.resource::<front::Front>()
            .profile
            .checkpoint
            .as_ref()
            .unwrap()
            .current,
        0
    );
}
