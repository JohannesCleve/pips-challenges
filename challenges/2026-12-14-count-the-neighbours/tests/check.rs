use count_the_neighbours::Grid;

#[test]
fn a_cell_in_the_middle_has_eight_neighbours() {
    let full = Grid::from_text(
        "
        ###
        ###
        ###
        ",
    );
    assert_eq!(full.live_neighbours(1, 1), 8);
}

#[test]
fn a_cell_on_an_edge_has_five_neighbours() {
    let full = Grid::from_text(
        "
        ###
        ###
        ###
        ",
    );
    assert_eq!(full.live_neighbours(1, 0), 5);
    assert_eq!(full.live_neighbours(0, 1), 5);
    assert_eq!(full.live_neighbours(2, 1), 5);
    assert_eq!(full.live_neighbours(1, 2), 5);
}

#[test]
fn a_cell_in_a_corner_has_three_neighbours() {
    let full = Grid::from_text(
        "
        ###
        ###
        ###
        ",
    );
    assert_eq!(full.live_neighbours(0, 0), 3);
    assert_eq!(full.live_neighbours(2, 0), 3);
    assert_eq!(full.live_neighbours(0, 2), 3);
    assert_eq!(full.live_neighbours(2, 2), 3);
}

#[test]
fn a_cell_is_not_its_own_neighbour() {
    let one = Grid::from_text(
        "
        ...
        .#.
        ...
        ",
    );
    assert_eq!(one.live_neighbours(1, 1), 0);
    assert_eq!(one.live_neighbours(0, 0), 1);
}

#[test]
fn a_lonely_cell_dies() {
    let one = Grid::from_text(
        "
        ...
        .#.
        ...
        ",
    );
    let none = Grid::from_text(
        "
        ...
        ...
        ...
        ",
    );
    assert_eq!(one.step(), none);
}

#[test]
fn a_block_stays_as_it_is() {
    let block = Grid::from_text(
        "
        ....
        .##.
        .##.
        ....
        ",
    );
    assert_eq!(block.step(), block);
}

#[test]
fn a_blinker_lies_down_and_stands_up_again() {
    let standing = Grid::from_text(
        "
        .....
        ..#..
        ..#..
        ..#..
        .....
        ",
    );
    let lying = Grid::from_text(
        "
        .....
        .....
        .###.
        .....
        .....
        ",
    );
    assert_eq!(standing.step(), lying);
    assert_eq!(lying.step(), standing);
}

#[test]
fn cells_on_the_edge_follow_the_rules_too() {
    let top = Grid::from_text(
        "
        ###
        ...
        ...
        ",
    );
    let next = Grid::from_text(
        "
        .#.
        .#.
        ...
        ",
    );
    assert_eq!(top.step(), next);
}

#[test]
fn a_glider_moves_one_cell_down_and_right_in_four_steps() {
    let glider = Grid::from_text(
        "
        .#....
        ..#...
        ###...
        ......
        ......
        ",
    );
    let moved = Grid::from_text(
        "
        ......
        ..#...
        ...#..
        .###..
        ......
        ",
    );
    assert_eq!(glider.step().step().step().step(), moved);
}
