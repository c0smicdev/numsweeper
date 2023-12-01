use crate::eadk::{
    display::{SCREEN_HEIGHT, SCREEN_WIDTH},
    Point,
};
use crate::game_board::{self, Cell, CellType, Status, COLUMNS, ROWS};
use crate::point;
use crate::tileset::{draw_tile, Tileset};

pub const TILE_SIZE: u8 = 24;

pub const MINEFIELD_WIDTH: u16 = game_board::ROWS * TILE_SIZE as u16;
/// x coordinate to align the board to.
pub const START_X: u16 = (SCREEN_WIDTH - MINEFIELD_WIDTH) / 2;

pub const MINEFIELD_HEIGHT: u16 = game_board::COLUMNS * TILE_SIZE as u16;
/// y coordinate to align the board to.
pub const START_Y: u16 = (SCREEN_HEIGHT - MINEFIELD_HEIGHT) / 2;

/// How many pixels are in a tile (because square -> tile_size squared).
pub const PIXELS_PER_TILE: usize = TILE_SIZE as usize * TILE_SIZE as usize;

pub static TILEMAP: Tileset = Tileset {
    tile_size: TILE_SIZE as u16,
    image: include_bytes!("./assets/generated/tiles.ppm"),
};

/// Convert a point from the grid into a point on the gameboard.
pub fn convert_grid_point(point: Point) -> Point {
    Point {
        x: START_X + TILE_SIZE as u16 * point.x,
        y: START_Y + TILE_SIZE as u16 * point.y,
    }
}

pub trait Draw {
    #[allow(unused_variables)]
    fn draw(&self) {
        unimplemented!()
    }
}

pub trait DrawPos {
    #[allow(unused_variables)]
    fn draw_pos(&self, pos: Point) {
        unimplemented!()
    }
}

impl From<Cell> for Point {
    /// Convert the cell type into its representation on the tile map.
    fn from(value: Cell) -> Self {
        match value {
            Cell {
                status: Status::Unopened,
                cell_type: _,
            } => Point { x: 0, y: 0 },
            Cell {
                status: Status::Flagged,
                cell_type: _,
            } => Point { x: 1, y: 0 },
            Cell {
                status: Status::Opened,
                cell_type: CellType::Blank,
            } => Point { x: 2, y: 0 },
            Cell {
                status: Status::Opened,
                cell_type: CellType::Bomb,
            } => Point { x: 3, y: 0 },
            Cell {
                status: Status::Opened,
                cell_type: CellType::Numbered(n),
            } => match n {
                1 => Point { x: 4, y: 0 },
                2 => Point { x: 5, y: 0 },
                3 => Point { x: 6, y: 0 },
                4 => Point { x: 7, y: 0 },
                5 => Point { x: 8, y: 0 },
                6 => Point { x: 9, y: 0 },
                7 => Point { x: 10, y: 0 },
                8 => Point { x: 11, y: 0 },
                _ => unreachable!("cell cannot have a number greater than 8"),
            },
        }
    }
}

impl DrawPos for game_board::Cell {
    fn draw_pos(&self, pos: Point) {
        let tile = Point::from(*self);

        draw_tile::<PIXELS_PER_TILE>(&TILEMAP, pos, tile, 1, false)
    }
}

impl DrawPos for game_board::Minefield {
    fn draw_pos(&self, pos: Point) {
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let cell = self.cell_at(point!(column, row));
                if cell.is_none() {
                    return;
                }

                cell.unwrap().draw_pos(Point {
                    x: pos.x + TILE_SIZE as u16 * column,
                    y: pos.y + TILE_SIZE as u16 * row,
                })
            }
        }
    }
}

impl Draw for game_board::Minefield {
    fn draw(&self) {
        self.draw_pos(Point {
            x: START_X,
            y: START_Y,
        })
    }
}

impl DrawPos for game_board::Cursor {
    fn draw_pos(&self, pos: Point) {
        draw_tile::<PIXELS_PER_TILE>(&TILEMAP, pos, Point { x: 12, y: 0 }, 1, true);
    }
}

impl Draw for game_board::Cursor {
    fn draw(&self) {
        let pos = convert_grid_point(Point::from(*self));

        self.draw_pos(pos);
    }
}
