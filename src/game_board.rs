use crate::eadk;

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

pub struct Minefield<const WIDTH: usize, const HEIGHT: usize> {
    contents: [[Cell; WIDTH]; HEIGHT],
}

impl<const WIDTH: usize, const HEIGHT: usize> Minefield<WIDTH, HEIGHT> {}

impl<const WIDTH: usize, const HEIGHT: usize> Default for Minefield<WIDTH, HEIGHT> {
    fn default() -> Self {
        Self {
            contents: [[Cell::default(); WIDTH]; HEIGHT],
        }
    }
}
