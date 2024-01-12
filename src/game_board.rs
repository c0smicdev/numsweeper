use heapless::Vec;

use crate::{
    draw::{START_X, START_Y, TILE_SIZE},
    eadk::{random::rand_range, Point},
    point, Direction,
};

pub const ROWS: u16 = 9;
pub const COLUMNS: u16 = 9;
pub const TILES: usize = (ROWS * COLUMNS) as usize;

pub const MINES: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    Opened,
    Unopened,
    Flagged,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CellType {
    Blank,
    Numbered(u8),
    Bomb,
    BombAlt,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    pub status: Status,
    pub cell_type: CellType,
}

impl Cell {
    pub const BOMB_UNOPENED: Cell = Cell {
        status: Status::Unopened,
        cell_type: CellType::Bomb,
    };

    pub fn new(status: Status, cell_type: CellType) -> Self {
        Cell { status, cell_type }
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn cell_type(&self) -> CellType {
        self.cell_type
    }

    pub fn is_blank(&self) -> bool {
        self.cell_type == CellType::Blank
    }

    pub fn is_bomb(&self) -> bool {
        self.cell_type == CellType::Bomb
    }

    pub fn is_open(&self) -> bool {
        self.status == Status::Opened
    }

    pub fn is_flagged(&self) -> bool {
        self.status == Status::Flagged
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

    pub fn count_up(&mut self) {
        match self.cell_type {
            CellType::Numbered(n) => {
                // Cannot have more than eight neighbours
                if n < 8 {
                    self.cell_type = CellType::Numbered(n + 1);
                }
            }
            CellType::Blank => self.cell_type = CellType::Numbered(1),
            CellType::Bomb | CellType::BombAlt => {}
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

#[derive(Debug, Clone, Copy)]
pub struct Minefield([Cell; (ROWS * COLUMNS) as usize]);

impl Minefield {
    pub fn new(contents: [Cell; (ROWS * COLUMNS) as usize]) -> Self {
        Self(contents)
    }

    pub fn generate(starter: Point) -> Self {
        let mut mine_positions: Vec<Point, MINES> = Vec::new();

        while mine_positions.len() < MINES {
            let bomb_pos = point!(
                rand_range(0, (COLUMNS - 1) as u32) as u16,
                rand_range(0, (ROWS - 1) as u32) as u16
            );

            // TODO: Disable spawning bombs in the tiles adjacent to the starter.
            if bomb_pos == starter {
                continue;
            }

            if starter.neighbours().contains(&bomb_pos) {
                continue;
            }

            if !mine_positions.contains(&bomb_pos) {
                mine_positions
                    .push(bomb_pos)
                    .expect("mine positions vector should be big enough to contain all mines");
            }
        }

        let mut minefield = Minefield::default();

        // Set bombs
        for &point in &mine_positions {
            minefield.set_cell_at(point, Cell::BOMB_UNOPENED);
        }

        for &point in &mine_positions {
            // Count all surrounding cells up.
            for neighbour in point.neighbours() {
                minefield
                    .cell_at_mut(neighbour)
                    .expect("point should be part of minefield")
                    .count_up();
            }
        }

        minefield.clear_connected_blank_cells(starter);

        minefield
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

    pub fn clear_connected_blank_cells(&mut self, start: Point) {
        let mut visited_points: Vec<Point, TILES> = Vec::new();
        let mut points_to_visit: Vec<Point, TILES> = Vec::new();

        self.cell_at_mut(start)
            .expect("point should be part of minefield")
            .open();

        visited_points
            .push(start)
            .expect("visited points should be able to contain all points");

        for neighbour in start.neighbours() {
            points_to_visit
                .push(neighbour)
                .expect("points to visit should be able to contain all points");
        }

        while !points_to_visit.is_empty() {
            let point = points_to_visit
                .pop()
                .expect("points to visit shouldn't be empty");

            if visited_points.contains(&point) {
                continue;
            }

            let cell = self
                .cell_at_mut(point)
                .expect("point should be part of minefield");

            cell.open();

            if cell.is_blank() {
                for neighbour in point.neighbours() {
                    if !points_to_visit.contains(&neighbour) {
                        points_to_visit
                            .push(neighbour)
                            .expect("points to visit should be able to contain all points");
                    }
                }
            }

            visited_points
                .push(point)
                .expect("visited points should be able to contain all points");
        }
    }
}

impl Default for Minefield {
    fn default() -> Self {
        Self([Cell::default(); (ROWS * COLUMNS) as usize])
    }
}

#[derive(Debug, Copy, Clone)]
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
