use crate::eadk::{display, Color, Point, Rect};
use crate::game_board::{self, Cell, CellType, Status, COLUMNS, ROWS};

const TILE_SIZE: u8 = 24;
const TILE_GAP: u8 = 2;

pub trait Draw {
    #[allow(unused_variables)]
    fn draw(&self, pos: Point) {
        unimplemented!()
    }
}

impl From<Cell> for Color {
    fn from(value: Cell) -> Self {
        match value {
            Cell {
                status: Status::Unopened,
                cell_type: _,
            } => Color::from_rgb888(192, 192, 192),
            Cell {
                status: Status::Flagged,
                cell_type: _,
            } => Color::from_rgb888(255, 176, 176),
            Cell {
                status: Status::Opened,
                cell_type: CellType::Blank,
            } => Color::from_rgb888(136, 136, 136),
            Cell {
                status: Status::Opened,
                cell_type: CellType::Bomb,
            } => Color::BLACK,
            Cell {
                status: Status::Opened,
                cell_type: CellType::Numbered(n),
            } => match n {
                1 => Color::from_rgb888(0, 0, 255),
                2 => Color::from_rgb888(42, 142, 42),
                3 => Color::from_rgb888(255, 0, 0),
                4 => Color::from_rgb888(0, 0, 128),
                5 => Color::from_rgb888(128, 0, 0),
                6 => Color::from_rgb888(0, 128, 128),
                7 => Color::from_rgb888(40, 40, 40),
                8 => Color::from_rgb888(132, 132, 132),
                _ => unreachable!("cell cannot have a number greater than 8"),
            },
        }
    }
}

impl Draw for game_board::Cell {
    fn draw(&self, pos: Point) {
        let color = core::convert::Into::<Color>::into(*self);

        let rect = Rect {
            x: pos.x,
            y: pos.y,
            width: TILE_SIZE as u16,
            height: TILE_SIZE as u16,
        };

        display::push_rect_uniform(rect, color)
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
