use bevy::prelude::*;
use hits_and_hearts::{Defeated, Hearts, HeartsPlugin, Hit, Score};

/// An app with the hearts plugin, before its first frame.
fn game() -> App {
    let mut app = App::new();
    app.add_plugins(HeartsPlugin);
    app
}

/// Hits `entity` for `damage`, then runs a frame.
fn hit(app: &mut App, entity: Entity, damage: u32) {
    app.world_mut().trigger(Hit { entity, damage });
    app.update();
}

/// How many hearts `entity` has, or `None` once it's gone.
fn hearts(app: &App, entity: Entity) -> Option<u32> {
    let entity = app.world().get_entity(entity).ok()?;
    entity.get::<Hearts>().map(|hearts| hearts.0)
}

fn score(app: &App) -> u32 {
    app.world().resource::<Score>().0
}

#[test]
fn the_score_starts_at_zero() {
    let app = game();
    assert_eq!(score(&app), 0);
}

#[test]
fn a_hit_takes_hearts_away() {
    let mut app = game();
    let knight = app.world_mut().spawn(Hearts(3)).id();
    hit(&mut app, knight, 1);
    assert_eq!(hearts(&app, knight), Some(2));
}

#[test]
fn hits_add_up() {
    let mut app = game();
    let knight = app.world_mut().spawn(Hearts(5)).id();
    hit(&mut app, knight, 1);
    hit(&mut app, knight, 2);
    assert_eq!(hearts(&app, knight), Some(2));
    assert_eq!(score(&app), 0);
}

#[test]
fn a_hit_only_hurts_the_entity_it_is_for() {
    let mut app = game();
    let knight = app.world_mut().spawn(Hearts(3)).id();
    let dragon = app.world_mut().spawn(Hearts(9)).id();
    hit(&mut app, dragon, 4);
    assert_eq!(hearts(&app, knight), Some(3));
    assert_eq!(hearts(&app, dragon), Some(5));
}

#[test]
fn the_last_heart_defeats_the_entity() {
    let mut app = game();
    let slime = app.world_mut().spawn(Hearts(2)).id();
    hit(&mut app, slime, 2);
    assert_eq!(hearts(&app, slime), None);
    assert_eq!(score(&app), 1);
}

#[test]
fn a_big_hit_does_not_go_below_zero() {
    let mut app = game();
    let slime = app.world_mut().spawn(Hearts(2)).id();
    hit(&mut app, slime, 50);
    assert_eq!(hearts(&app, slime), None);
    assert_eq!(score(&app), 1);
}

#[test]
fn every_defeat_counts() {
    let mut app = game();
    for _ in 0..3 {
        let slime = app.world_mut().spawn(Hearts(1)).id();
        hit(&mut app, slime, 1);
    }
    assert_eq!(score(&app), 3);
}

#[test]
fn an_entity_without_hearts_takes_no_notice() {
    let mut app = game();
    let rock = app.world_mut().spawn_empty().id();
    hit(&mut app, rock, 3);
    assert!(app.world().get_entity(rock).is_ok());
    assert_eq!(score(&app), 0);
}

#[test]
fn defeated_names_the_entity_while_it_still_exists() {
    #[derive(Resource, Default)]
    struct Seen(Vec<(Entity, bool)>);

    let mut app = game();
    app.init_resource::<Seen>();
    app.add_observer(
        |defeated: On<Defeated>, hearts: Query<&Hearts>, mut seen: ResMut<Seen>| {
            let still_there = hearts.contains(defeated.entity);
            seen.0.push((defeated.entity, still_there));
        },
    );
    let slime = app.world_mut().spawn(Hearts(1)).id();
    hit(&mut app, slime, 1);
    assert_eq!(app.world().resource::<Seen>().0, [(slime, true)]);
}
