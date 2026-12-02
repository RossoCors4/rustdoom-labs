//! Procedurally generated textures, so the project needs no image files.
//! A pixel value of 0 means "transparent" (used by sprites).

use crate::fb::rgb;
use crate::level::DOOR;

pub const TS: usize = 64; // texture size, must be a power of two

pub struct Texture {
    px: Vec<u32>,
}

impl Texture {
    fn from_fn(f: impl Fn(usize, usize) -> u32) -> Texture {
        let mut px = Vec::with_capacity(TS * TS);
        for y in 0..TS {
            for x in 0..TS {
                px.push(f(x, y));
            }
        }
        Texture { px }
    }

    /// Wraps around, so any x/y is valid.
    pub fn get(&self, x: usize, y: usize) -> u32 {
        self.px[(y & (TS - 1)) * TS + (x & (TS - 1))]
    }
}

/// Cheap deterministic pseudo-random number from a coordinate.
fn hash(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

fn noise(x: usize, y: usize, range: u32) -> u8 {
    (hash(x as u32, y as u32) % range) as u8
}

fn ellipse(x: usize, y: usize, cx: f32, cy: f32, rx: f32, ry: f32) -> bool {
    let dx = (x as f32 - cx) / rx;
    let dy = (y as f32 - cy) / ry;
    dx * dx + dy * dy < 1.0
}

pub struct Textures {
    pub brick: Texture,
    pub stone: Texture,
    pub tech: Texture,
    pub door: Texture,
    pub floor: Texture,
    pub ceiling: Texture,
    pub enemy: Texture,
    pub enemy_dead: Texture,
    pub health: Texture,
    pub ammo: Texture,
    pub exit: Texture,
}

impl Textures {
    pub fn new() -> Textures {
        Textures {
            brick: Texture::from_fn(|x, y| {
                let row = y / 16;
                let off = if row % 2 == 0 { 0 } else { 16 };
                if y % 16 < 2 || (x + off) % 32 < 2 {
                    rgb(170, 165, 150)
                } else {
                    let n = noise(x, y, 24);
                    rgb(150 + n, 60 + n / 2, 40)
                }
            }),
            stone: Texture::from_fn(|x, y| {
                if (x * 5 + y * 3) % 67 == 0 {
                    rgb(40, 40, 45)
                } else {
                    let n = noise(x / 2, y / 2, 40);
                    rgb(90 + n, 90 + n, 100 + n)
                }
            }),
            tech: Texture::from_fn(|x, y| {
                let n = noise(x, y, 8);
                if x % 32 < 2 || y % 32 < 2 {
                    rgb(15, 20, 35)
                } else if y % 32 >= 14 && y % 32 < 18 {
                    rgb(60, 200, 220)
                } else {
                    rgb(40 + n, 60 + n, 100 + n)
                }
            }),
            door: Texture::from_fn(|x, y| {
                if x < 3 || x > 60 || y < 3 || y > 60 {
                    rgb(40, 40, 40)
                } else if ((x + y) / 8) % 2 == 0 {
                    rgb(200, 160, 30)
                } else {
                    rgb(70, 70, 70)
                }
            }),
            floor: Texture::from_fn(|x, y| {
                let n = noise(x, y, 12);
                if ((x / 16) + (y / 16)) % 2 == 0 {
                    rgb(80 + n, 80 + n, 85 + n)
                } else {
                    rgb(60 + n, 60 + n, 65 + n)
                }
            }),
            ceiling: Texture::from_fn(|x, y| {
                let n = noise(x, y, 10);
                if x % 32 < 1 || y % 32 < 1 {
                    rgb(25, 25, 35)
                } else {
                    rgb(45 + n, 45 + n, 60 + n)
                }
            }),
            enemy: Texture::from_fn(|x, y| {
                let (fx, fy) = (x as f32, y as f32);
                let eye = |cx: f32| ((fx - cx).powi(2) + (fy - 12.0).powi(2)).sqrt() < 2.5;
                if eye(26.0) || eye(38.0) {
                    rgb(255, 230, 0)
                } else if ellipse(x, y, 32.0, 14.0, 9.0, 10.0) {
                    rgb(170, 80, 50)
                } else if ellipse(x, y, 32.0, 40.0, 16.0, 17.0) {
                    rgb(150, 60 + noise(x, y, 20), 40)
                } else if y >= 54 && ((22..28).contains(&x) || (36..42).contains(&x)) {
                    rgb(80, 30, 20)
                } else {
                    0
                }
            }),
            enemy_dead: Texture::from_fn(|x, y| {
                if ellipse(x, y, 32.0, 58.0, 22.0, 5.0) {
                    rgb(120, 30, 30)
                } else {
                    0
                }
            }),
            health: Texture::from_fn(|x, y| {
                let in_box = (14..50).contains(&x) && (36..60).contains(&y);
                let cross = ((29..35).contains(&x) && (40..56).contains(&y))
                    || ((20..44).contains(&x) && (45..51).contains(&y));
                if cross {
                    rgb(220, 20, 20)
                } else if in_box {
                    rgb(235, 235, 235)
                } else {
                    0
                }
            }),
            ammo: Texture::from_fn(|x, y| {
                if (18..46).contains(&x) && (38..60).contains(&y) {
                    if (44..48).contains(&y) { rgb(220, 180, 40) } else { rgb(120, 100, 40) }
                } else {
                    0
                }
            }),
            exit: Texture::from_fn(|x, y| {
                let d = ((x as f32 - 32.0).powi(2) + (y as f32 - 40.0).powi(2)).sqrt();
                if d < 22.0 {
                    if (d as i32 / 4) % 2 == 0 { rgb(60, 255, 120) } else { rgb(10, 120, 60) }
                } else {
                    0
                }
            }),
        }
    }

    pub fn wall(&self, cell: u8) -> &Texture {
        match cell {
            2 => &self.stone,
            3 => &self.tech,
            DOOR => &self.door,
            _ => &self.brick,
        }
    }
}
