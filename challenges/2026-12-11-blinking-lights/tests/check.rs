use std::time::Duration;

use bevy::prelude::*;
use blinking_lights::{Lamp, LampsOn, LampsPlugin};

/// An app with the lamps' plugin and no lamps yet, before its first frame.
fn street() -> App {
    let mut app = App::new();
    app.init_resource::<Time>();
    app.add_plugins(LampsPlugin);
    app
}

/// Moves the clock on by `millis` milliseconds, then runs one frame.
fn wait(app: &mut App, millis: u64) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(millis));
    app.update();
}

/// Whether the lamp `lamp` is lit.
fn is_on(app: &App, lamp: Entity) -> bool {
    app.world().get::<Lamp>(lamp).unwrap().on
}

/// How many lamps the count says are lit.
fn lamps_on(app: &App) -> usize {
    app.world().resource::<LampsOn>().0
}

#[test]
fn a_new_lamp_is_off_and_its_timer_repeats() {
    let lamp = Lamp::new(1.5);
    assert!(!lamp.on);
    assert_eq!(lamp.timer.duration(), Duration::from_millis(1500));
    assert_eq!(lamp.timer.mode(), TimerMode::Repeating);
}

#[test]
fn a_lamp_switches_on_when_its_timer_finishes() {
    let mut app = street();
    let lamp = app.world_mut().spawn(Lamp::new(1.0)).id();
    wait(&mut app, 600);
    assert!(!is_on(&app, lamp));
    wait(&mut app, 400);
    assert!(is_on(&app, lamp));
}

#[test]
fn a_lamp_keeps_blinking() {
    let mut app = street();
    let lamp = app.world_mut().spawn(Lamp::new(1.0)).id();
    wait(&mut app, 1000);
    assert!(is_on(&app, lamp));
    wait(&mut app, 1000);
    assert!(!is_on(&app, lamp));
    wait(&mut app, 1000);
    assert!(is_on(&app, lamp));
}

#[test]
fn each_lamp_keeps_its_own_time() {
    let mut app = street();
    let fast = app.world_mut().spawn(Lamp::new(1.0)).id();
    let slow = app.world_mut().spawn(Lamp::new(2.0)).id();
    wait(&mut app, 1000);
    assert!(is_on(&app, fast));
    assert!(!is_on(&app, slow));
    wait(&mut app, 1000);
    assert!(!is_on(&app, fast));
    assert!(is_on(&app, slow));
}

#[test]
fn a_long_frame_can_switch_a_lamp_twice() {
    let mut app = street();
    let lamp = app.world_mut().spawn(Lamp::new(1.0)).id();
    wait(&mut app, 2500);
    assert!(!is_on(&app, lamp));
    wait(&mut app, 500);
    assert!(is_on(&app, lamp));
}

#[test]
fn the_count_starts_at_zero() {
    let app = street();
    assert_eq!(lamps_on(&app), 0);
}

#[test]
fn the_count_includes_a_lamp_that_starts_on() {
    let mut app = street();
    app.world_mut().spawn(Lamp {
        on: true,
        timer: Timer::from_seconds(5.0, TimerMode::Repeating),
    });
    app.world_mut().spawn(Lamp::new(5.0));
    wait(&mut app, 0);
    assert_eq!(lamps_on(&app), 1);
}

#[test]
fn the_count_changes_in_the_same_frame_as_the_lamps() {
    let mut app = street();
    app.world_mut().spawn(Lamp::new(1.0));
    app.world_mut().spawn(Lamp::new(1.0));
    app.world_mut().spawn(Lamp::new(2.0));
    wait(&mut app, 1000);
    assert_eq!(lamps_on(&app), 2);
    wait(&mut app, 1000);
    assert_eq!(lamps_on(&app), 1);
}
