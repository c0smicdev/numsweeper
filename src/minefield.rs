pub enum Status {
    Opened,
    Unopened,
    Flagged,
}

pub enum CellType {
    Blank,
    Numbered(u8),
    Bomb,
}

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

    pub fn cell_type(&self) -> Status {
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

pub struct Minefield<const WIDTH: u8, const HEIGHT: u8> {
    contents: [Cell; WIDTH * HEIGHT],
}
