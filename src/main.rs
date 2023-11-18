#![no_std]
#![no_main]

pub mod draw;
pub mod eadk;
pub mod game_board;
pub mod tileset;

use draw::Draw;
use eadk::{display, Color, Point, Rect};
use game_board::{Cell, CellType, Minefield, Status};

#[used]
#[link_section = ".rodata.eadk_app_name"]
pub static EADK_APP_NAME: [u8; 12] = *b"Minesweeper\0";

#[used]
#[link_section = ".rodata.eadk_api_level"]
pub static EADK_APP_API_LEVEL: u32 = 0;

#[used]
#[link_section = ".rodata.eadk_app_icon"]
pub static EADK_APP_ICON: [u8; 4250] = *include_bytes!("../target/icon.nwi");

#[no_mangle]
pub fn main() {
    display::push_rect_uniform(
        Rect {
            x: 0,
            y: 0,
            width: display::SCREEN_WIDTH,
            height: display::SCREEN_HEIGHT,
        },
        Color::BLACK,
    );

    let mut minefield = Minefield::default();

    minefield.set_cell_at(0, 0, Cell::new(Status::Flagged, CellType::Bomb));
    minefield.set_cell_at(0, 1, Cell::new(Status::Opened, CellType::Blank));
    minefield.set_cell_at(0, 2, Cell::new(Status::Opened, CellType::Bomb));

    minefield.set_cell_at(1, 0, Cell::new(Status::Opened, CellType::Numbered(1)));
    minefield.set_cell_at(1, 1, Cell::new(Status::Opened, CellType::Numbered(2)));
    minefield.set_cell_at(1, 2, Cell::new(Status::Opened, CellType::Numbered(3)));
    minefield.set_cell_at(1, 3, Cell::new(Status::Opened, CellType::Numbered(4)));
    minefield.set_cell_at(1, 4, Cell::new(Status::Opened, CellType::Numbered(5)));
    minefield.set_cell_at(1, 5, Cell::new(Status::Opened, CellType::Numbered(6)));
    minefield.set_cell_at(1, 6, Cell::new(Status::Opened, CellType::Numbered(7)));
    minefield.set_cell_at(1, 7, Cell::new(Status::Opened, CellType::Numbered(8)));

    // Center the game board on the x axis
    let minefield_width = game_board::ROWS as u16 * draw::TILE_SIZE as u16;
    let start_x = (display::SCREEN_WIDTH - minefield_width) / 2;

    let minefield_height = game_board::COLUMNS as u16 * draw::TILE_SIZE as u16;
    let start_y = (display::SCREEN_HEIGHT - minefield_height) / 2;

    minefield.draw(Point {
        x: start_x,
        y: start_y,
    });

    loop {}
}
