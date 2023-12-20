#![no_std]
#![no_main]

pub mod draw;
pub mod eadk;
pub mod game_board;
pub mod tileset;

use core::fmt::Write;

use draw::{Draw, DrawPos};
use eadk::{
    display::{self, SCREEN_HEIGHT, SCREEN_WIDTH},
    key, timing, Color, Point, Rect,
};
use game_board::{Cursor, Minefield, MINES};
use heapless::String;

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

#[derive(Debug, Copy, Clone)]
pub struct Game {
    started: bool,
    mines_flagged: u8,

    minefield: Minefield,
    cursor: Cursor,
}

impl Game {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self) {
        self.started = true;

        self.minefield = Minefield::generate(Point::from(self.cursor));
        self.minefield.draw();
        self.cursor.draw();
    }

    pub fn move_cursor(&mut self, direction: Direction) {
        let point = Point::from(self.cursor);
        let cell = self.minefield.cell_at(point).unwrap();

        cell.draw_pos(self.cursor.as_screen_position());

        self.cursor.move_to(direction);
        self.cursor.draw();
    }

    pub fn open_cell(&mut self) {
        let point = Point::from(self.cursor);

        let cell = self.minefield.cell_at_mut(point).unwrap();

        if cell.is_blank() && !cell.is_open() {
            self.minefield.clear_connected_blank_cells(point);
            self.minefield.draw();
        }

        let cell = self.minefield.cell_at_mut(point).unwrap();
        cell.open();
        cell.draw_pos(self.cursor.as_screen_position());
        self.cursor.draw();
    }

    pub fn flag_cell(&mut self) {
        let point = Point::from(self.cursor);
        let cell = self.minefield.cell_at_mut(point).unwrap();

        if !cell.is_flagged() && cell.is_bomb() {
            self.mines_flagged += 1;
        } else if cell.is_flagged() && cell.is_bomb() && self.mines_flagged > 0 {
            self.mines_flagged -= 1;
        }

        cell.flag();
        cell.draw_pos(self.cursor.as_screen_position());
        self.cursor.draw();
    }

    pub fn play(&mut self) -> bool {
        loop {
            let action = get_action();
            match action {
                Some(Action::Move(direction)) => self.move_cursor(direction),
                Some(Action::Exit) => {
                    return false;
                }
                Some(Action::Open) => {
                    if !self.started {
                        self.start();
                    } else {
                        self.open_cell();
                    }
                }
                Some(Action::Flag) => {
                    if self.started {
                        self.flag_cell();
                    }
                }
                None => {}
            }

            if action.is_some() && action != Some(Action::Exit) {
                timing::msleep(200);
            }
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self {
            started: false,
            mines_flagged: 0,

            minefield: Minefield::default(),
            cursor: Cursor::new(0, 0),
        }
    }
}

impl Draw for Game {
    fn draw(&self) {
        self.minefield.draw();
        self.cursor.draw();
    }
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

    let mut game = Game::new();
    game.draw();

    loop {
        timing::msleep(500);
        // TODO: Use more idiomatic way of indicating if the player wishes to replay
        if !game.play() {
            break;
        }
    }
}
