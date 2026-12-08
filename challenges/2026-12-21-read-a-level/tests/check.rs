use read_a_level::{Level, LevelError, Tile};

#[test]
fn a_small_level_reads_tile_by_tile() {
    let level: Level = "
        #####
        #@.*#
        #####
    "
    .parse()
    .unwrap();
    assert_eq!(level.width, 5);
    assert_eq!(level.height, 3);
    assert_eq!(level.start, (1, 1));
    assert_eq!(level.tile(0, 0), Some(Tile::Wall));
    assert_eq!(level.tile(1, 1), Some(Tile::Floor));
    assert_eq!(level.tile(2, 1), Some(Tile::Floor));
    assert_eq!(level.tile(3, 1), Some(Tile::Gem));
    assert_eq!(level.tile(5, 1), None);
}

#[test]
fn the_tiles_are_stored_row_after_row() {
    let level: Level = "
        #.
        *@
    "
    .parse()
    .unwrap();
    assert_eq!(
        level.tiles,
        [Tile::Wall, Tile::Floor, Tile::Gem, Tile::Floor]
    );
}

#[test]
fn every_gem_is_counted() {
    let level: Level = "
        #######
        #*.*..#
        #.@#*.#
        #######
    "
    .parse()
    .unwrap();
    assert_eq!(level.gems(), 3);
}

#[test]
fn a_level_can_have_no_gems() {
    let level: Level = "@.".parse().unwrap();
    assert_eq!(level.gems(), 0);
}

#[test]
fn text_with_no_rows_is_empty() {
    assert_eq!("".parse::<Level>(), Err(LevelError::Empty));
    assert_eq!("  \n\n  ".parse::<Level>(), Err(LevelError::Empty));
}

#[test]
fn every_row_must_be_as_long_as_the_first() {
    let result = "
        ####
        #@#
        ####
    "
    .parse::<Level>();
    assert_eq!(result, Err(LevelError::UnevenRow { row: 1 }));
}

#[test]
fn an_unknown_tile_says_what_and_where_it_is() {
    let result = "
        #####
        #@.?#
        #####
    "
    .parse::<Level>();
    let error = LevelError::UnknownTile {
        found: '?',
        x: 3,
        y: 1,
    };
    assert_eq!(result, Err(error));
}

#[test]
fn a_tile_is_a_character_not_a_byte() {
    let result = "
        ####
        #@é#
        ####
    "
    .parse::<Level>();
    let error = LevelError::UnknownTile {
        found: 'é',
        x: 2,
        y: 1,
    };
    assert_eq!(result, Err(error));
}

#[test]
fn a_level_needs_a_start() {
    let result = "
        ###
        #*#
        ###
    "
    .parse::<Level>();
    assert_eq!(result, Err(LevelError::NoStart));
}

#[test]
fn a_level_has_only_one_start() {
    let result = "
        #####
        #@.@#
        #.@.#
    "
    .parse::<Level>();
    assert_eq!(result, Err(LevelError::TwoStarts { second: (3, 1) }));
}
