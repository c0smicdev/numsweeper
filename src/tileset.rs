// Code adapted from https://github.com/Tatone26/Numworks-python-games/blob/main/apps/numworks_utils/src/utils.rs

use crate::eadk::{
    display::{push_rect, push_rect_uniform, SCREEN_HEIGHT},
    Color, Point, Rect,
};
use heapless::Vec;

/// Takes a decimal (from [include_bytes!]) and returns its value as a ascii number.
/// Used to read images parameters.
pub fn decimal_to_ascii_number(number: u8) -> Option<u8> {
    if !(48..=57).contains(&number) {
        None
    } else {
        Some(number - 48)
    }
}

/// A random and most likely never used [Color] to use as transparency. e700ff, ou (231, 0, 255)
pub const TRANSPARENCY_COLOR: Color = Color::from_rgb888(231, 0, 255);

/// Looks for the parameters at the start of a PPM file, and returns them as width, height and position of the first pixel in the array.
/// Probably never used outside of the drawing functions defined below.
fn get_image_parameters(image_bytes: &[u8]) -> (u16, u16, usize) {
    let mut width: u16 = 0;
    let mut height: u16 = 0;
    let mut image_start: usize = 0;
    {
        // Reading
        let mut word = Vec::<u8, 15>::new();
        let mut header_reader: u8 = 0;
        for (i, &byte) in image_bytes.iter().enumerate() {
            if byte == 10 {
                if header_reader == 0 {
                    // "P6" most likely
                } else if header_reader == 1 {
                    let mut number = 0;
                    for n in &word {
                        let converted = decimal_to_ascii_number(*n);
                        match converted {
                            None => {
                                width = number;
                                number = 0;
                            }
                            Some(n) => number = number * 10 + n as u16,
                        };
                    }
                    height = number;
                } else if header_reader == 2 {
                    // word has max value in it (255 most likely)
                    word.clear();
                    image_start = i + 1;
                    break;
                }
                header_reader += 1;
                word.clear();
            } else {
                word.push(byte).expect("word should have been cleared");
            }
        }
    }
    (width, height, image_start)
}

/// Draws a .ppm image from its bytes (read as u8 with include_bytes)
pub fn draw_image(image: &[Color], pos: Point, size: (u16, u16), scaling: u16, transparency: bool) {
    if transparency || scaling > 1 {
        let mut x_pos = 0;
        let mut y_pos = 0;
        for c in image {
            let y_temp: u16 = pos.y + y_pos * scaling;
            if y_temp < SCREEN_HEIGHT && (!transparency || c.rgb565 != TRANSPARENCY_COLOR.rgb565) {
                push_rect_uniform(
                    Rect {
                        x: pos.x + x_pos * scaling,
                        y: y_temp,
                        width: scaling,
                        height: scaling,
                    },
                    *c,
                );
            }
            x_pos += 1;
            if x_pos >= size.0 {
                x_pos = 0;
                y_pos += 1;
                if y_pos >= size.1 {
                    break;
                }
            }
        }
    } else {
        push_rect(
            Rect {
                x: pos.x,
                y: pos.y,
                width: size.0,
                height: size.1,
            },
            image,
        );
    }
}

pub struct Tileset {
    pub tile_size: u16,
    pub image: &'static [u8],
}

/// Draws an image of width*height pixels (can be scaled) from a given tileset and its position on this tileset.
pub fn draw_tile<const PIXELS: usize>(
    tileset: &Tileset,
    pos: Point,
    tile: Point,
    scaling: u16,
    transparency: bool,
) {
    let image: [Color; PIXELS] = get_tile::<PIXELS>(tileset, tile);
    draw_image(
        &image,
        pos,
        (tileset.tile_size, tileset.tile_size),
        scaling,
        transparency,
    );
}

/// Be careful ! Can be really useful for optimisation, but RAM is very limited, so don't use it to get too big images.
/// [draw_image] is better in the case of big images.
/// To use transparency : use draw_image with the image returned by this function.
pub fn get_tile<const PIXELS: usize>(
    tileset: &Tileset,
    pos_in_tileset: Point, // as tiles
) -> [Color; PIXELS] {
    let (tileset_width, _, image_start) = get_image_parameters(tileset.image);
    let mut image: [Color; PIXELS] = [TRANSPARENCY_COLOR; PIXELS];
    let mut x_pos = 0;
    let mut y_pos = 0;
    #[allow(clippy::needless_range_loop)]
    for a in 0..(tileset.tile_size * tileset.tile_size) as usize {
        let i = image_start
            + 3 * (pos_in_tileset.x * tileset.tile_size
                + x_pos
                + (y_pos + pos_in_tileset.y * tileset.tile_size) * tileset_width)
                as usize;
        let c = Color::from_rgb888(tileset.image[i], tileset.image[i + 1], tileset.image[i + 2]);
        image[a] = c;
        x_pos += 1;
        if x_pos >= tileset.tile_size {
            x_pos = 0;
            y_pos += 1;
            if y_pos >= tileset.tile_size {
                break;
            }
        }
    }
    image
}
