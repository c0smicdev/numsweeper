#![no_std]
#![no_main]

pub mod draw;
pub mod eadk;
pub mod game_board;
pub mod tileset;

use draw::{Draw, DrawPos};
use eadk::{display, key, timing, Color, Point, Rect};
use game_board::{Cell, CellType, Cursor, Minefield, Status};

use crate::eadk::keyboard;

#[used]
#[link_section = ".rodata.eadk_app_name"]
pub static EADK_APP_NAME: [u8; 12] = *b"Minesweeper\0";

#[used]
#[link_section = ".rodata.eadk_api_level"]
pub static EADK_APP_API_LEVEL: u32 = 0;

#[used]
#[link_section = ".rodata.eadk_app_icon"]
pub static EADK_APP_ICON: [u8; 4250] = *include_bytes!("../target/icon.nwi");

#[macro_export]
macro_rules! point {
    ($x:expr, $y:expr) => {{
        Point { x: $x, y: $y }
    }};
}

#[derive(Copy, Clone, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Copy, Clone, PartialEq)]
pub enum Action {
    Exit,
    Flag,
    Open,
    Move(Direction),
}

fn get_action() -> Option<Action> {
    use Action::*;
    use Direction::*;

    let state = keyboard::scan();

    if !state.any_down() {
        return None;
    }

    if state.key_down(key::UP) {
        return Some(Move(Up));
    }

    if state.key_down(key::DOWN) {
        return Some(Move(Down));
    }

    if state.key_down(key::LEFT) {
        return Some(Move(Left));
    }

    if state.key_down(key::RIGHT) {
        return Some(Move(Right));
    }

    if state.key_down(key::OK) {
        return Some(Open);
    }

    if state.key_down(key::BACK) {
        return Some(Flag);
    }

    if state.key_down(key::HOME) {
        return Some(Exit);
    }

    None
}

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

    minefield.set_cell_at(point!(0, 0), Cell::new(Status::Flagged, CellType::Bomb));
    minefield.set_cell_at(point!(1, 0), Cell::new(Status::Opened, CellType::Blank));
    minefield.set_cell_at(point!(2, 0), Cell::new(Status::Opened, CellType::Bomb));
    minefield.set_cell_at(
        point!(0, 1),
        Cell::new(Status::Opened, CellType::Numbered(1)),
    );
    minefield.set_cell_at(
        point!(1, 1),
        Cell::new(Status::Opened, CellType::Numbered(2)),
    );
    minefield.set_cell_at(
        point!(2, 1),
        Cell::new(Status::Opened, CellType::Numbered(3)),
    );
    minefield.set_cell_at(
        point!(3, 1),
        Cell::new(Status::Opened, CellType::Numbered(4)),
    );
    minefield.set_cell_at(
        point!(4, 1),
        Cell::new(Status::Opened, CellType::Numbered(5)),
    );
    minefield.set_cell_at(
        point!(5, 1),
        Cell::new(Status::Opened, CellType::Numbered(6)),
    );
    minefield.set_cell_at(
        point!(6, 1),
        Cell::new(Status::Opened, CellType::Numbered(7)),
    );
    minefield.set_cell_at(
        point!(7, 1),
        Cell::new(Status::Opened, CellType::Numbered(8)),
    );

    minefield.draw();

    let mut cursor = Cursor::new(0, 0);
    cursor.draw();

    loop {
        let action = get_action();
        match action {
            Some(Action::Move(direction)) => {
                let point = Point::from(cursor);
                let cell = minefield.cell_at(point).unwrap();

                cell.draw_pos(cursor.as_screen_position());

                cursor.move_to(direction);
                cursor.draw();
            }
            Some(Action::Exit) => {}
            Some(Action::Open) => {
                let point = Point::from(cursor);
                let cell = minefield.cell_at_mut(point).unwrap();

                cell.open();
                cell.draw_pos(cursor.as_screen_position());
                cursor.draw()
            }
            Some(Action::Flag) => {
                let point = Point::from(cursor);
                let cell = minefield.cell_at_mut(point).unwrap();

                cell.flag();
                cell.draw_pos(cursor.as_screen_position());
                cursor.draw()
            }
            None => {}
        }

        if action.is_some() && action != Some(Action::Exit) {
            timing::msleep(200);
        }
    }
}
