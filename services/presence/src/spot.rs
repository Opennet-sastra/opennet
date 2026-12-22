//! A grid spot packed into one 32-bit integer, so a stored spot is 4 bytes.
//!
//! The phone does the packing (it already computes the grid, see the app's
//! `src/features/campus_map/grid.rs`); the service only checks the number.
//!
//! ```text
//!  bit  31   30..28    27..16     15..4     3..0
//!       0    grid      col        row       sub = dx * 3 + dy
//!            version   0..4095    0..4095   0..8
//! ```
//!
//! - **sub**: the 10 m spot inside the 30 m square, `dx * 3 + dy` with `dx`
//!   and `dy` in `0..3`.
//! - **row, col**: the 30 m square, counted from the fixed origin south-west
//!   of campus (`10.7225, 79.0110`). The campus spans about 100 squares, so
//!   12 bits each leave plenty of room.
//! - **grid version**: what the numbers mean. `0` = the 30 m / 10 m grid from
//!   that origin (the `g30` codes). A changed origin or size gets a new
//!   version, so "precision" costs no extra field.
//! - **bit 31** stays 0, so the number is never negative.
//!
//! Example: `g30:41:17:21` → col 41, row 17, sub 2 * 3 + 1 = 7 →
//! `(41 << 16) | (17 << 4) | 7 = 2_687_255`.

pub const GRID_V0: u8 = 0;

/// Packs a spot; `None` if a part is out of range.
pub fn pack(version: u8, col: u16, row: u16, dx: u8, dy: u8) -> Option<i32> {
    if version > 7 || col > 0xFFF || row > 0xFFF || dx > 2 || dy > 2 {
        return None;
    }
    let sub = u32::from(dx) * 3 + u32::from(dy);
    let v = (u32::from(version) << 28) | (u32::from(col) << 16) | (u32::from(row) << 4) | sub;
    i32::try_from(v).ok()
}

/// `(version, col, row, dx, dy)`; `None` if the number is not a valid spot.
pub fn unpack(s: i32) -> Option<(u8, u16, u16, u8, u8)> {
    let v = u32::try_from(s).ok()?;
    let sub = (v & 0xF) as u8;
    if sub > 8 {
        return None;
    }
    let row = ((v >> 4) & 0xFFF) as u16;
    let col = ((v >> 16) & 0xFFF) as u16;
    let version = (v >> 28) as u8;
    Some((version, col, row, sub / 3, sub % 3))
}

/// True for a spot this service accepts (known grid versions only).
pub fn valid(s: i32) -> bool {
    unpack(s).is_some_and(|(version, ..)| version == GRID_V0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_from_the_docs() {
        assert_eq!(pack(0, 41, 17, 2, 1), Some(2_687_255));
        assert_eq!(unpack(2_687_255), Some((0, 41, 17, 2, 1)));
    }

    #[test]
    fn round_trips_every_sub_spot_and_the_corners() {
        for (col, row) in [(0, 0), (4095, 4095), (41, 17), (4095, 0)] {
            for dx in 0..3 {
                for dy in 0..3 {
                    let s = pack(0, col, row, dx, dy).unwrap();
                    assert!(s >= 0 && valid(s));
                    assert_eq!(unpack(s), Some((0, col, row, dx, dy)));
                }
            }
        }
    }

    #[test]
    fn refuses_what_is_not_a_spot() {
        assert_eq!(pack(0, 4096, 0, 0, 0), None);
        assert_eq!(pack(0, 0, 0, 3, 0), None);
        assert_eq!(pack(8, 0, 0, 0, 0), None);
        assert!(!valid(-1));
        assert!(!valid(9)); // sub 9
        assert!(!valid(pack(1, 1, 1, 1, 1).unwrap())); // unknown grid version
    }
}
