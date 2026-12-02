//! Heads-up display: gun, crosshair, status bar and screen tints.

use crate::fb::{rgb, Framebuffer};
use crate::game::{Game, Mode};

/// 3x5 pixel digits. Each row is 3 bits, left-most pixel is the highest bit.
const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b001, 0b001, 0b001],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

pub fn draw_number(fb: &mut Framebuffer, n: i32, x: i32, y: i32, scale: i32, c: u32) {
    let mut cx = x;
    for ch in n.max(0).to_string().chars() {
        let d = ch.to_digit(10).unwrap() as usize;
        for (ry, &row) in DIGITS[d].iter().enumerate() {
            for bit in 0..3 {
                if row & (1u8 << (2 - bit)) != 0 {
                    fb.rect(cx + bit * scale, y + ry as i32 * scale, scale, scale, c);
                }
            }
        }
        cx += 4 * scale;
    }
}

pub fn draw(fb: &mut Framebuffer, g: &Game) {
    let (w, h) = (fb.w as i32, fb.h as i32);

    // gun
    fb.rect(w / 2 - 5, h - 56, 10, 40, rgb(75, 75, 80));
    fb.rect(w / 2 - 14, h - 30, 28, 14, rgb(50, 50, 55));
    if g.muzzle > 0.0 {
        fb.rect(w / 2 - 8, h - 70, 16, 14, rgb(255, 220, 80));
    }
    // crosshair
    fb.rect(w / 2 - 1, h / 2 - 1, 3, 3, rgb(255, 255, 255));

    // status bar
    fb.rect(0, h - 16, w, 16, rgb(30, 30, 30));
    draw_number(fb, g.player.health, 8, h - 13, 2, rgb(220, 40, 40));
    draw_number(fb, g.player.ammo, w - 50, h - 13, 2, rgb(240, 200, 40));

    if g.hurt > 0.0 {
        fb.tint(255, 0, 0, 0.5 * (g.hurt / 0.2));
    }
    match g.mode {
        Mode::Dead => fb.tint(150, 0, 0, 0.6),
        Mode::Victory => fb.tint(0, 150, 0, 0.5),
        Mode::Playing => {}
    }
}
