// use core::fmt::Write;
// use heapless::String;

use crate::{
    draw::{START_X, START_Y, TILE_SIZE},
    eadk::Point,
    Direction,
};

pub const ROWS: u16 = 9;
pub const COLUMNS: u16 = 9;

#[derive(Debug, Clone, Copy, PartialEq)]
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
        match self.status {
            Status::Flagged => self.status = Status::Unopened,
            Status::Unopened => self.status = Status::Opened,
            Status::Opened => {}
        }
    }

    pub fn flag(&mut self) {
        match self.status {
            Status::Flagged => self.status = Status::Unopened,
            Status::Unopened => self.status = Status::Flagged,
            Status::Opened => {}
        }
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

pub struct Minefield([Cell; (ROWS * COLUMNS) as usize]);

impl Minefield {
    pub fn new(contents: [Cell; (ROWS * COLUMNS) as usize]) -> Self {
        Self(contents)
    }

    fn index(&self, pos: Point) -> usize {
        (pos.y * ROWS + pos.x) as usize
    }

    pub fn cell_at(&self, pos: Point) -> Option<&Cell> {
        if pos.y > ROWS || pos.x > COLUMNS {
            return None;
        }

        self.0.get(self.index(pos))
    }

    pub fn cell_at_mut(&mut self, pos: Point) -> Option<&mut Cell> {
        if pos.y > ROWS || pos.x > COLUMNS {
            return None;
        }

        let pos = self.index(pos);

        self.0.get_mut(pos)
    }

    pub fn set_cell_at(&mut self, pos: Point, value: Cell) -> Option<()> {
        if pos.y > ROWS || pos.x > COLUMNS {
            return None;
        }

        self.0[self.index(pos)] = value;

        Some(())
    }
}

impl Default for Minefield {
    fn default() -> Self {
        Self([Cell::default(); (ROWS * COLUMNS) as usize])
    }
}

#[derive(Copy, Clone)]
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

    pub fn move_to(&mut self, direction: Direction) {
        use Direction::*;

        match direction {
            Up => self.move_up(),
            Down => self.move_down(),
            Left => self.move_left(),
            Right => self.move_right(),
        }
    }

    pub fn move_up(&mut self) {
        if self.0.y > 0 {
            self.0.y -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.0.y < ROWS - 1 {
            self.0.y += 1;
        }
    }

    pub fn move_left(&mut self) {
        if self.0.x > 0 {
            self.0.x -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if self.0.x < COLUMNS - 1 {
            self.0.x += 1;
        }
    }

    /// Get the position of the top-left corner of the cursor as a position on the screen.
    pub fn as_screen_position(&self) -> Point {
        Point {
            x: START_X + TILE_SIZE as u16 * self.0.x,
            y: START_Y + TILE_SIZE as u16 * self.0.y,
        }
    }
}

impl From<Cursor> for Point {
    fn from(value: Cursor) -> Self {
        value.0
    }
}
