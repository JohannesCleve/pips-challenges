//! Hits and hearts, Pip's challenge for 23 December 2026.
//! The rules and hints: https://johannescleve.com/challenges/2026-12-23-hits-and-hearts/

use bevy::prelude::*;

/// How many hearts an entity has left.
#[derive(Component, Debug, PartialEq, Eq)]
pub struct Hearts(pub u32);

/// A hit on one entity, which takes `damage` of its hearts away.
#[derive(EntityEvent)]
pub struct Hit {
    pub entity: Entity,
    pub damage: u32,
}

/// Triggered when a hit takes an entity's last heart, before the entity goes.
#[derive(EntityEvent)]
pub struct Defeated {
    pub entity: Entity,
}

/// How many entities have been defeated so far.
#[derive(Resource, Default)]
pub struct Score(pub u32);

/// Adds the score and the observers that handle hits.
pub struct HeartsPlugin;

impl Plugin for HeartsPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}

/// Takes a hit's damage away from the entity's hearts, but never below zero.
/// When no hearts are left, triggers `Defeated` for the entity and despawns
/// it. An entity without `Hearts` takes no notice of hits.
pub fn take_hit(hit: On<Hit>, mut hearts: Query<&mut Hearts>, mut commands: Commands) {
    todo!()
}

/// Adds one to the score for every entity that's defeated.
pub fn count_defeat(defeated: On<Defeated>, mut score: ResMut<Score>) {
    todo!()
}
