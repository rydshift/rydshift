//! References handed to another crate's functions that read their places, and one such a function
//! gives back, compared with those of the places they were made of: built with the crate generated
//! in the build and against its published translation alike, of types that carry a constant from
//! a constant, one built of parts and a length computed of a const parameter. No address is
//! printed: only what must hold of them.

use std::ptr;

use fixtures_dependency_base::placed::{
    Corner, LEN, SIZE, Side, SmallTile, corner_of, pick, same_corner, same_padded_three, same_row,
    same_side, same_tile, side_address, tile_of,
};

pub fn main() {
    let left = Side::Left;
    let other = Side::Left;
    let right = Side::Right;
    println!(
        "same {} {} {}",
        same_side(&left, &left),
        same_side(&left, &other),
        left == other
    );
    println!(
        "address {} {}",
        side_address(&left) == ptr::from_ref(&left).addr(),
        side_address(&left) == side_address(&right)
    );
    let picked = pick(&left, &right, false);
    println!(
        "picked {} {} {picked:?}",
        ptr::eq(picked, &right),
        ptr::eq(picked, &left)
    );
    let near: Corner<{ SIZE + 1 }> = Corner::Near;
    let also_near: Corner<{ SIZE + 1 }> = Corner::Near;
    let far: Corner<{ SIZE + 1 }> = Corner::Far;
    let chosen = corner_of(&near, &far, false);
    println!(
        "corner {} {} {} {} {chosen:?}",
        same_corner(&near, &near),
        same_corner(&near, &also_near),
        near == also_near,
        ptr::eq(chosen, &far)
    );
    let row = [1_u8; LEN];
    let copied = row;
    println!(
        "row {} {} {}",
        same_row(&row, &row),
        same_row(&row, &copied),
        row == copied
    );
    let plain: SmallTile = SmallTile::Plain;
    let also_plain: SmallTile = SmallTile::Plain;
    let marked: SmallTile = SmallTile::Marked;
    let taken = tile_of(&plain, &marked, true);
    println!(
        "tile {} {} {} {} {taken:?}",
        same_tile(&plain, &plain),
        same_tile(&plain, &also_plain),
        plain == also_plain,
        ptr::eq(taken, &plain)
    );
    let padded = [2_u8; 4];
    let other_padded = padded;
    println!(
        "padded {} {} {}",
        same_padded_three(&padded, &padded),
        same_padded_three(&padded, &other_padded),
        padded == other_padded
    );
}
