//! Blinking lights, Pip's challenge for 11 December 2026.
//! The rules and hints: https://johannescleve.com/challenges/2026-12-11-blinking-lights/

use bevy::prelude::*;

/// A lamp that switches itself on and off. Each time its timer finishes, the
/// lamp switches.
#[derive(Component)]
pub struct Lamp {
    /// Whether the lamp is lit.
    pub on: bool,
    /// How long the lamp waits before it switches again.
    pub timer: Timer,
}

impl Lamp {
    /// A lamp that starts off and switches every `seconds` seconds.
    pub fn new(seconds: f32) -> Self {
        todo!()
    }
}

/// How many lamps are lit.
#[derive(Resource, Default)]
pub struct LampsOn(pub usize);

/// Adds the count of lit lamps and the systems that run the lamps.
pub struct LampsPlugin;

impl Plugin for LampsPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}

/// Moves every lamp's timer on by the time that passed since the last frame,
/// and switches the lamp each time its timer finished.
pub fn blink(time: Res<Time>, mut lamps: Query<&mut Lamp>) {
    todo!()
}

/// Counts the lamps that are lit.
pub fn count_lamps(lamps: Query<&Lamp>, mut lamps_on: ResMut<LampsOn>) {
    todo!()
}
