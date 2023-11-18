use crate::eadk::{display, Color, Point, Rect};
use crate::game_board::{self, Cell, CellType, Status, COLUMNS, ROWS};
use crate::tileset::{draw_tile, Tileset};

const TILE_SIZE: u8 = 24;
const TILE_GAP: u8 = 2;

/// How many pixels are in a tile (because square -> tile_size squared).
pub const PIXELS_PER_TILE: usize = TILE_SIZE as usize * TILE_SIZE as usize;

pub static TILEMAP: Tileset = Tileset {
    tile_size: TILE_SIZE as u16,
    image: include_bytes!("./assets/generated/tiles.ppm"),
};

pub trait Draw {
    #[allow(unused_variables)]
    fn draw(&self, pos: Point) {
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

impl Draw for game_board::Cell {
    fn draw(&self, pos: Point) {
        let tile = core::convert::Into::<Point>::into(*self);

        draw_tile::<PIXELS_PER_TILE>(&TILEMAP, pos, tile, 1, false)
    }
}

impl Draw for game_board::Minefield {
    fn draw(&self, pos: Point) {
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let cell = self.cell_at(row, column);
                if cell.is_none() {
                    return;
                }

                cell.unwrap().draw(Point {
                    x: pos.x + ((TILE_SIZE + TILE_GAP) * column as u8) as u16,
                    y: pos.y + ((TILE_SIZE + TILE_GAP) * row as u8) as u16,
                })
            }
        }
    }
}
