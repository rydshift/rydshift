//! Covers: fixtures_dependent::placed_across, fixtures_dependency_base::placed.
//! References handed to a dependency's functions that read their places, and those they give
//! back, each the place it was made of: of a name alone, of types that carry a constant from a
//! constant and one built of parts, and of a row whose length is computed of a const parameter.

use std::ptr;

use fixtures_dependency_base::placed::{
    Corner, LEN, SIZE, Side, SmallTile, corner_of, pick, same_corner, same_padded_three, same_row,
    same_side, same_tile, side_address, tile_of,
};

pub fn main() {
    let left = Side::Left;
    let other = Side::Left;
    let right = Side::Right;
    let picked = pick(&left, &right, false);
    println!(
        "side {} {} {} {} {}",
        same_side(&left, &left),
        same_side(&left, &other),
        side_address(&left) == ptr::from_ref(&left).addr(),
        ptr::eq(picked, &right),
        ptr::eq(picked, &left)
    );
    let near: Corner<{ SIZE + 1 }> = Corner::Near;
    let also_near: Corner<{ SIZE + 1 }> = Corner::Near;
    let far: Corner<{ SIZE + 1 }> = Corner::Far;
    println!(
        "corner {} {} {} {:?}",
        same_corner(&near, &near),
        same_corner(&near, &also_near),
        ptr::eq(corner_of(&near, &far, false), &far),
        corner_of(&near, &far, true)
    );
    let row = [1_u8; LEN];
    let copied = row;
    let plain: SmallTile = SmallTile::Plain;
    let marked: SmallTile = SmallTile::Marked;
    println!(
        "row {} {} tile {} {} {}",
        same_row(&row, &row),
        same_row(&row, &copied),
        same_tile(&plain, &plain),
        same_tile(&plain, &marked),
        ptr::eq(tile_of(&plain, &marked, true), &plain)
    );
    let padded = [2_u8; 4];
    let other_padded = padded;
    println!(
        "padded {} {}",
        same_padded_three(&padded, &padded),
        same_padded_three(&padded, &other_padded)
    );
}
