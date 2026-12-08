use pack_the_backpack::{Backpack, BackpackError, Item};

#[test]
fn a_new_backpack_is_empty() {
    let backpack = Backpack::new(10);
    assert_eq!(backpack.count(Item::Apple), 0);
    assert_eq!(backpack.weight(), 0);
    assert_eq!(backpack.kinds(), 0);
}

#[test]
fn added_items_are_counted() {
    let mut backpack = Backpack::new(10);
    assert_eq!(backpack.add(Item::Apple, 2), Ok(()));
    assert_eq!(backpack.add(Item::Rope, 1), Ok(()));
    assert_eq!(backpack.count(Item::Apple), 2);
    assert_eq!(backpack.count(Item::Rope), 1);
    assert_eq!(backpack.count(Item::Gem), 0);
    assert_eq!(backpack.kinds(), 2);
}

#[test]
fn more_of_the_same_item_goes_on_the_pile() {
    let mut backpack = Backpack::new(10);
    backpack.add(Item::Gem, 2).unwrap();
    backpack.add(Item::Gem, 3).unwrap();
    assert_eq!(backpack.count(Item::Gem), 5);
    assert_eq!(backpack.kinds(), 1);
}

#[test]
fn the_weight_adds_up_every_item() {
    let mut backpack = Backpack::new(20);
    backpack.add(Item::Apple, 3).unwrap();
    backpack.add(Item::Lantern, 2).unwrap();
    assert_eq!(backpack.weight(), 13);
}

#[test]
fn a_backpack_can_be_filled_to_the_top() {
    let mut backpack = Backpack::new(8);
    backpack.add(Item::Lantern, 1).unwrap();
    assert_eq!(backpack.add(Item::Rope, 1), Ok(()));
    assert_eq!(backpack.weight(), 8);
}

#[test]
fn a_backpack_refuses_what_is_too_heavy() {
    let mut backpack = Backpack::new(8);
    backpack.add(Item::Rope, 2).unwrap();
    let error = BackpackError::TooHeavy { free: 2 };
    assert_eq!(backpack.add(Item::Apple, 3), Err(error));
    assert_eq!(backpack.count(Item::Apple), 0);
    assert_eq!(backpack.weight(), 6);
}

#[test]
fn taking_items_leaves_the_rest() {
    let mut backpack = Backpack::new(10);
    backpack.add(Item::Apple, 5).unwrap();
    assert_eq!(backpack.take(Item::Apple, 2), Ok(()));
    assert_eq!(backpack.count(Item::Apple), 3);
    assert_eq!(backpack.weight(), 3);
}

#[test]
fn you_cannot_take_more_than_there_is() {
    let mut backpack = Backpack::new(10);
    backpack.add(Item::Gem, 2).unwrap();
    let error = BackpackError::NotEnough { have: 2 };
    assert_eq!(backpack.take(Item::Gem, 3), Err(error));
    assert_eq!(backpack.count(Item::Gem), 2);
    let none = BackpackError::NotEnough { have: 0 };
    assert_eq!(backpack.take(Item::Rope, 1), Err(none));
}

#[test]
fn taking_the_last_one_forgets_the_item() {
    let mut backpack = Backpack::new(10);
    backpack.add(Item::Apple, 1).unwrap();
    backpack.add(Item::Rope, 1).unwrap();
    backpack.take(Item::Apple, 1).unwrap();
    assert_eq!(backpack.count(Item::Apple), 0);
    assert_eq!(backpack.kinds(), 1);
}

#[test]
fn room_comes_back_when_items_are_taken() {
    let mut backpack = Backpack::new(5);
    backpack.add(Item::Lantern, 1).unwrap();
    assert!(backpack.add(Item::Apple, 1).is_err());
    backpack.take(Item::Lantern, 1).unwrap();
    assert_eq!(backpack.add(Item::Apple, 5), Ok(()));
}
