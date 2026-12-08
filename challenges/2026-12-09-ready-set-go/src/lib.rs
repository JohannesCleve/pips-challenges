//! Ready, set, go! Pip's challenge for 9 December 2026.
//! The rules and hints: https://johannescleve.com/challenges/2026-12-09-ready-set-go/

use bevy::prelude::*;

/// The countdown before a race: a timer that runs for three seconds, once.
#[derive(Resource)]
pub struct Countdown(pub Timer);

/// A sign by the track. Its text is what it shows, such as "3" or "Go!".
#[derive(Component, Default)]
pub struct Sign(pub String);

/// Adds the countdown and the systems that run it.
pub struct CountdownPlugin;

impl Plugin for CountdownPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}

/// Moves the countdown on by the time that passed since the last frame.
pub fn tick_countdown(time: Res<Time>, mut countdown: ResMut<Countdown>) {
    todo!()
}

/// Makes every sign show the whole seconds left, rounded up, or "Go!" once
/// the countdown has finished.
pub fn show_countdown(countdown: Res<Countdown>, mut signs: Query<&mut Sign>) {
    todo!()
}
