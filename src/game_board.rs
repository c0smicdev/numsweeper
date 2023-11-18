use crate::eadk;

const FIELD_WIDTH: usize = 9;
const FIELD_HEIGHT: usize = 9;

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
    status: Status,
    cell_type: CellType,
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

pub struct Minefield {
    contents: [Cell; FIELD_WIDTH * FIELD_HEIGHT],
}

impl Default for Minefield {
    fn default() -> Self {
        Self {
            contents: [Cell::default(); FIELD_WIDTH * FIELD_HEIGHT],
        }
    }
}
