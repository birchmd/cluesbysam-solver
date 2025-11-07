use std::{fmt, str::FromStr};

const REPRESENTATIONS: [&str; 20] = [
    "A1", "B1", "C1", "D1", "A2", "B2", "C2", "D2", "A3", "B3", "C3", "D3", "A4", "B4", "C4", "D4",
    "A5", "B5", "C5", "D5",
];

/// Coordinate of a cell in the Clues By Sam grid.
/// The index is a number 0-19 (inclusive) representing the row-major position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cell(u32);

impl Cell {
    /// Represents a state where this cell is a criminal and all
    /// other cells are innocent. This can be used to detect if
    /// this cell is marked as a criminal in a general state using
    /// the bitwise AND operation.
    pub const fn mask(self) -> u32 {
        1 << self.0
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (0..20).map(Self)
    }
}

impl FromStr for Cell {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();

        if bytes.len() != 2 {
            return Err("Incorrect length. Cells have the form <column><row>. For example A1.");
        }

        let col = match bytes[0] {
            b'A' | b'a' => 0u8,
            b'B' | b'b' => 1,
            b'C' | b'c' => 2,
            b'D' | b'd' => 3,
            _ => return Err("Invalid column. Must be A-D (inclusive)."),
        };

        if !(b'1'..=b'5').contains(&bytes[1]) {
            return Err("Invalid row. Must be 1-5 (inclusive).");
        }

        let row = bytes[1] - b'1';

        let index = row * 4 + col;
        Ok(Cell(index.into()))
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REPRESENTATIONS[self.0 as usize])
    }
}

/// Represents a set of cells as a bit set. I.e. the ith bit is set
/// iff the ith cell is present in the set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSet(pub u32);

impl CellSet {
    pub fn intersect(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Constructs the set of cells for the corresponding row.
    /// Note: the row index here is 0-based; this does NOT match the notation of the game!
    pub fn row(r: u32) -> Self {
        let starting_index = 4 * r;
        let state = (starting_index..(starting_index + 4))
            .fold(0u32, |acc, index| acc + Cell(index).mask());
        Self(state)
    }

    pub fn rows() -> Vec<Self> {
        vec![
            Self::row(0),
            Self::row(1),
            Self::row(2),
            Self::row(3),
            Self::row(4),
        ]
    }

    /// Constructs the set of cells for the corresponding column.
    /// Note: we use a 0-based index here instead of the A-D notation of the game!
    pub fn col(c: u32) -> Self {
        let state = (0u32..5).fold(0u32, |acc, r| {
            let index = 4 * r + c;
            acc + Cell(index).mask()
        });
        Self(state)
    }

    pub fn cols() -> Vec<Self> {
        vec![Self::col(0), Self::col(1), Self::col(2), Self::col(3)]
    }

    pub const fn corners() -> Self {
        let state = Cell(0).mask() + Cell(3).mask() + Cell(16).mask() + Cell(19).mask();
        Self(state)
    }

    pub const fn edges() -> Self {
        let state = Cell(0).mask()
            + Cell(1).mask()
            + Cell(2).mask()
            + Cell(3).mask()
            + Cell(4).mask()
            + Cell(7).mask()
            + Cell(8).mask()
            + Cell(11).mask()
            + Cell(12).mask()
            + Cell(15).mask()
            + Cell(16).mask()
            + Cell(17).mask()
            + Cell(18).mask()
            + Cell(19).mask();
        Self(state)
    }

    pub fn neighbors(center: Cell) -> Self {
        let r = center.0 / 4;
        let c = center.0 % 4;
        let mut result = 0u32;

        // left/up
        for (dr, dc) in [(0, 1), (1, 0), (1, 1)] {
            let index = 4 * r.saturating_sub(dr) + c.saturating_sub(dc);
            if index == center.0 {
                continue;
            }
            result |= Cell(index).mask();
        }
        // right/down
        for (dr, dc) in [(0, 1), (1, 0), (1, 1)] {
            let index = 4 * (r + dr).clamp(0, 4) + (c + dc).clamp(0, 3);
            if index == center.0 {
                continue;
            }

            result |= Cell(index).mask();
        }
        // left+down
        let index = 4 * (r + 1).clamp(0, 4) + c.saturating_sub(1);
        if index != center.0 {
            result |= Cell(index).mask();
        }
        // right+up
        let index = 4 * r.saturating_sub(1) + (c + 1).clamp(0, 3);
        if index != center.0 {
            result |= Cell(index).mask();
        }

        Self(result)
    }
}

impl FromStr for CellSet {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut result = 0u32;
        for repr in s.split(',') {
            let cell: Cell = repr.trim().parse()?;
            result |= cell.mask();
        }
        Ok(Self(result))
    }
}

#[test]
fn test_cell_from_str() {
    let mut cells = Vec::new();
    for row in '1'..='5' {
        for col in 'A'..='D' {
            let str = format!("{col}{row}");
            cells.push(str);
        }
    }
    for (i, repr) in cells.iter().enumerate() {
        let cell = Cell::from_str(repr).unwrap();
        assert_eq!(&cell.to_string(), repr);
        assert_eq!(cell, Cell(i as u32));
    }
}

#[test]
fn test_mask() {
    for index in 0..20 {
        let cell = Cell(index);
        assert_eq!(cell.mask(), 2u32.pow(index));
    }
}

#[test]
fn test_cell_neighbors() {
    let cell: Cell = "C2".parse().unwrap();
    assert_eq!(CellSet::neighbors(cell).0.count_ones(), 8);

    let cell: Cell = "A1".parse().unwrap();
    assert_eq!(
        CellSet::neighbors(cell).0,
        Cell(1).mask() + Cell(4).mask() + Cell(5).mask()
    );

    let cell: Cell = "B1".parse().unwrap();
    assert_eq!(
        CellSet::neighbors(cell).0,
        Cell(0).mask() + Cell(2).mask() + Cell(4).mask() + Cell(5).mask() + Cell(6).mask()
    );

    let cell: Cell = "A2".parse().unwrap();
    assert_eq!(
        CellSet::neighbors(cell).0,
        Cell(0).mask() + Cell(1).mask() + Cell(5).mask() + Cell(8).mask() + Cell(9).mask()
    );

    let cell: Cell = "C3".parse().unwrap();
    assert_eq!(
        CellSet::neighbors(cell).0,
        Cell(5).mask()
            + Cell(6).mask()
            + Cell(7).mask()
            + Cell(9).mask()
            + Cell(11).mask()
            + Cell(13).mask()
            + Cell(14).mask()
            + Cell(15).mask()
    );
}

#[test]
fn test_set_from_str() {
    let set: CellSet = "A1,A2,B4".parse().unwrap();
    assert_eq!(set.0, Cell(0).mask() + Cell(4).mask() + Cell(13).mask());

    let set: CellSet = "B2,C2".parse().unwrap();
    assert_eq!(set.0, Cell(5).mask() + Cell(6).mask());
}
