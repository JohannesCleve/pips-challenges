use std::time::Duration;

use bevy::prelude::*;
use ready_set_go::{Countdown, CountdownPlugin, Sign};

/// An app with the countdown and one blank sign, before its first frame.
fn race() -> App {
    let mut app = App::new();
    app.init_resource::<Time>();
    app.add_plugins(CountdownPlugin);
    app.world_mut().spawn(Sign::default());
    app
}

/// Moves the clock on by `millis` milliseconds, then runs one frame.
fn wait(app: &mut App, millis: u64) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(millis));
    app.update();
}

/// What every sign shows.
fn signs(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query::<&Sign>();
    query.iter(app.world()).map(|sign| sign.0.clone()).collect()
}

#[test]
fn the_plugin_adds_a_three_second_countdown() {
    let app = race();
    let countdown = app.world().resource::<Countdown>();
    assert_eq!(countdown.0.duration(), Duration::from_secs(3));
    assert_eq!(countdown.0.mode(), TimerMode::Once);
}

#[test]
fn the_sign_shows_3_at_the_start() {
    let mut app = race();
    wait(&mut app, 0);
    assert_eq!(signs(&mut app), ["3"]);
}

#[test]
fn the_sign_counts_down_a_second_at_a_time() {
    let mut app = race();
    wait(&mut app, 500);
    assert_eq!(signs(&mut app), ["3"]);
    wait(&mut app, 700);
    assert_eq!(signs(&mut app), ["2"]);
    wait(&mut app, 1000);
    assert_eq!(signs(&mut app), ["1"]);
}

#[test]
fn the_sign_shows_go_after_three_seconds() {
    let mut app = race();
    wait(&mut app, 1000);
    wait(&mut app, 1000);
    wait(&mut app, 1000);
    assert_eq!(signs(&mut app), ["Go!"]);
}

#[test]
fn the_sign_changes_in_the_same_frame_as_the_countdown() {
    let mut app = race();
    wait(&mut app, 3000);
    assert_eq!(signs(&mut app), ["Go!"]);
}

#[test]
fn the_countdown_stays_at_go() {
    let mut app = race();
    wait(&mut app, 3000);
    wait(&mut app, 2500);
    assert_eq!(signs(&mut app), ["Go!"]);
}

#[test]
fn every_sign_shows_the_countdown() {
    let mut app = race();
    app.world_mut().spawn(Sign::default());
    app.world_mut().spawn(Sign("Welcome!".to_string()));
    wait(&mut app, 1500);
    assert_eq!(signs(&mut app), ["2", "2", "2"]);
}
