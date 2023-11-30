use crate::eadk::Point;

pub const ROWS: usize = 9;
pub const COLUMNS: usize = 9;

#[derive(Debug, Clone, Copy)]
pub enum Status {
    Opened,
    Unopened,
    Flagged,
}

#[derive(Debug, Clone, Copy)]
pub enum CellType {
    Blank,
    Numbered(u8),
    Bomb,
}

#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub status: Status,
    pub cell_type: CellType,
}

impl Cell {
    pub fn new(status: Status, cell_type: CellType) -> Self {
        Cell { status, cell_type }
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn cell_type(&self) -> CellType {
        self.cell_type
    }

    pub fn open(&mut self) {
        self.status = Status::Opened
    }

    pub fn flag(&mut self) {
        self.status = Status::Flagged
    }
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            status: Status::Unopened,
            cell_type: CellType::Blank,
        }
    }
}

pub struct Minefield([Cell; ROWS * COLUMNS]);

impl Minefield {
    pub fn new(contents: [Cell; ROWS * COLUMNS]) -> Self {
        Self(contents)
    }

    fn index(&self, row: usize, column: usize) -> usize {
        (row * ROWS) + column
    }

    pub fn cell_at(&self, row: usize, column: usize) -> Option<&Cell> {
        if row > ROWS || column > COLUMNS {
            return None;
        }

        self.0.get(self.index(row, column))
    }

    pub fn set_cell_at(&mut self, row: usize, column: usize, value: Cell) -> Option<()> {
        if row > ROWS || column > COLUMNS {
            return None;
        }

        self.0[self.index(row, column)] = value;

        Some(())
    }
}

impl Default for Minefield {
    fn default() -> Self {
        Self([Cell::default(); ROWS * COLUMNS])
    }
}

pub struct Cursor(Point);

impl Cursor {
    pub fn new(x: u16, y: u16) -> Self {
        Self(Point { x, y })
    }

    pub fn x(&self) -> u16 {
        self.0.x
    }

    pub fn y(&self) -> u16 {
        self.0.y
    }

    pub fn move_up(&mut self) {
        if self.0.y > 0 {
            self.0.y -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.0.y < (ROWS - 1) as u16 {
            self.0.y += 1;
        }
    }

    pub fn move_left(&mut self) {
        if self.0.x > 0 {
            self.0.x -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if self.0.x < (COLUMNS - 1) as u16 {
            self.0.x += 1;
        }
    }
}
