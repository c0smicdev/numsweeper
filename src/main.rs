#![no_std]
#![no_main]

pub mod draw;
pub mod eadk;
pub mod game_board;
pub mod tileset;

use draw::{Draw, DrawPos};
use eadk::{display, key, timing, Color, Point};
use game_board::{Cell, CellType, Cursor, Minefield, Status, MINES};

use crate::eadk::keyboard;

#[used]
#[link_section = ".rodata.eadk_app_name"]
pub static EADK_APP_NAME: [u8; 12] = *b"Minesweeper\0";

#[used]
#[link_section = ".rodata.eadk_api_level"]
pub static EADK_APP_API_LEVEL: u32 = 0;

#[used]
#[link_section = ".rodata.eadk_app_icon"]
pub static EADK_APP_ICON: [u8; 2446] = *include_bytes!("../target/icon.nwi");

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

impl Action {
    pub fn sleep_time(&self) -> u32 {
        match &self {
            Self::Exit => 0,
            Self::Flag => 300,
            Self::Open => 300,
            Self::Move(_) => 200,
        }
    }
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

pub enum ExitStatus {
    Replay,
    Exit,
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
        let cell = self
            .minefield
            .cell_at(point)
            .expect("point should be part of minefield");

        cell.draw_pos(self.cursor.as_screen_position());

        self.cursor.move_to(direction);
        self.cursor.draw();
    }

    pub fn open_cell(&mut self) {
        let point = Point::from(self.cursor);

        let cell = self
            .minefield
            .cell_at_mut(point)
            .expect("point should be part of minefield");

        if cell.is_blank() && !cell.is_open() {
            self.minefield.clear_connected_blank_cells(point);
            self.minefield.draw();
        }

        let cell = self
            .minefield
            .cell_at_mut(point)
            .expect("point should be part of minefield");
        cell.open();
        cell.draw_pos(self.cursor.as_screen_position());
        self.cursor.draw();
    }

    pub fn flag_cell(&mut self) {
        let point = Point::from(self.cursor);
        let cell = self
            .minefield
            .cell_at_mut(point)
            .expect("point should be part of minefield");

        if !cell.is_flagged() && cell.is_bomb() {
            self.mines_flagged += 1;
        } else if cell.is_flagged() && cell.is_bomb() && self.mines_flagged > 0 {
            self.mines_flagged -= 1;
        }

        cell.flag();
        cell.draw_pos(self.cursor.as_screen_position());
        self.cursor.draw();
    }

    pub fn play_again(&self) -> ExitStatus {
        loop {
            let state = keyboard::scan();

            if state.key_down(key::OK) {
                return ExitStatus::Replay;
            }

            if state.key_down(key::BACK) || state.key_down(key::HOME) {
                return ExitStatus::Exit;
            }
        }
    }

    pub fn show_win_screen(&self) {
        display::blank_background();

        display::draw_string_centered("Congratulations!\0", 30, true, Color::LIGHT, Color::DARK);
        display::draw_string_centered("You won!\0", 50, true, Color::LIGHT, Color::DARK);

        display::draw_string_centered("Press\0", 90, false, Color::LIGHT, Color::DARK);
        // We print this first so that the overhanging "y" in "OK to play again" gets printed over this
        display::draw_string_centered("BACK to exit\0", 120, false, Color::LIGHT, Color::DARK);
        display::draw_string_centered("OK to play again\0", 105, false, Color::LIGHT, Color::DARK);
    }

    pub fn show_lose_screen(&self) {
        display::blank_background();

        display::draw_string_centered("You lose.\0", 30, true, Color::LIGHT, Color::DARK);

        display::draw_string_centered("Press\0", 90, false, Color::LIGHT, Color::DARK);
        // We print this first so that the overhanging "y" in "OK to play again" gets printed over this
        display::draw_string_centered("BACK to exit\0", 120, false, Color::LIGHT, Color::DARK);
        display::draw_string_centered("OK to play again\0", 105, false, Color::LIGHT, Color::DARK);
    }

    pub fn play(&mut self) -> ExitStatus {
        loop {
            let action = get_action();
            match action {
                Some(Action::Move(direction)) => self.move_cursor(direction),
                Some(Action::Exit) => {
                    return ExitStatus::Exit;
                }
                Some(Action::Open) => {
                    if !self.started {
                        self.start();
                    } else {
                        self.open_cell();

                        let cell = self
                            .minefield
                            .cell_at(Point::from(self.cursor))
                            .expect("point should be part of minefield");

                        let bomb = Cell::new(Status::Opened, CellType::Bomb);
                        let bomb_alt = Cell::new(Status::Opened, CellType::BombAlt);
                        let pos = self.cursor.as_screen_position();

                        if cell.is_bomb() {
                            for _ in 0..3 {
                                timing::msleep(500);
                                bomb_alt.draw_pos(pos);
                                timing::msleep(500);
                                bomb.draw_pos(pos);
                            }

                            self.show_lose_screen();
                            timing::msleep(500);

                            return self.play_again();
                        }
                    }
                }
                Some(Action::Flag) => {
                    if self.started {
                        self.flag_cell();
                    }
                }
                None => {}
            }

            if self.mines_flagged == MINES as u8 {
                self.show_win_screen();
                timing::msleep(500);

                return self.play_again();
            }

            if let Some(action) = action {
                timing::msleep(action.sleep_time());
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
    loop {
        display::blank_background();
        timing::msleep(500);

        let mut game = Game::new();
        game.draw();

        timing::msleep(500);

        match game.play() {
            ExitStatus::Replay => continue,
            ExitStatus::Exit => break,
        }
    }
}
