//! Pack the backpack, Pip's challenge for 28 December 2026.
//! The rules and hints: https://johannescleve.com/challenges/2026-12-28-pack-the-backpack/

use std::collections::HashMap;

/// Something an adventurer can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Apple,
    Gem,
    Rope,
    Lantern,
}

impl Item {
    /// How heavy one of this item is.
    pub fn weight(self) -> u32 {
        match self {
            Item::Apple | Item::Gem => 1,
            Item::Rope => 3,
            Item::Lantern => 5,
        }
    }
}

/// Why a backpack refused to add or take something.
#[derive(Debug, PartialEq, Eq)]
pub enum BackpackError {
    /// Adding would make the backpack too heavy. This much weight was free.
    TooHeavy { free: u32 },
    /// The backpack holds fewer of the item than asked for. This many.
    NotEnough { have: u32 },
}

/// A backpack that holds items up to a total weight.
pub struct Backpack {
    capacity: u32,
    items: HashMap<Item, u32>,
}

impl Backpack {
    /// An empty backpack that can carry up to `capacity` in weight.
    pub fn new(capacity: u32) -> Backpack {
        Backpack {
            capacity,
            items: HashMap::new(),
        }
    }

    /// How many different kinds of item the backpack holds.
    pub fn kinds(&self) -> usize {
        self.items.len()
    }

    /// How many of `item` the backpack holds.
    pub fn count(&self, item: Item) -> u32 {
        todo!()
    }

    /// How heavy everything in the backpack is together.
    pub fn weight(&self) -> u32 {
        todo!()
    }

    /// Puts `count` of `item` in the backpack, unless that would make it
    /// heavier than its capacity. Then it changes nothing.
    pub fn add(&mut self, item: Item, count: u32) -> Result<(), BackpackError> {
        todo!()
    }

    /// Takes `count` of `item` out of the backpack, unless it holds fewer.
    /// Then it changes nothing.
    pub fn take(&mut self, item: Item, count: u32) -> Result<(), BackpackError> {
        todo!()
    }
}
