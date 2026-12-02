//! A software framebuffer: a Vec<u32> of 0xAARRGGBB pixels plus drawing helpers.

pub fn rgb(r: u8, g: u8, b: u8) -> u32 {
    0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

/// Multiply a colour by `f` (0.0 = black, 1.0 = unchanged).
pub fn shade(c: u32, f: f32) -> u32 {
    let f = f.clamp(0.0, 1.0);
    let r = (((c >> 16) & 0xFF) as f32 * f) as u8;
    let g = (((c >> 8) & 0xFF) as f32 * f) as u8;
    let b = ((c & 0xFF) as f32 * f) as u8;
    rgb(r, g, b)
}

pub struct Framebuffer {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u32>,
}

impl Framebuffer {
    pub fn new(w: usize, h: usize) -> Framebuffer {
        Framebuffer { w, h, pixels: vec![0; w * h] }
    }

    pub fn clear(&mut self, c: u32) {
        self.pixels.fill(c);
    }

    /// Bounds-checked pixel write. Off-screen coordinates are silently ignored.
    pub fn set(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.pixels[y as usize * self.w + x as usize] = c;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    /// Bresenham's line algorithm (integer only).
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        let (mut x, mut y) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.set(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Blend the whole screen towards a colour. `a` is 0.0 (no effect) to 1.0 (solid colour).
    pub fn tint(&mut self, r: u8, g: u8, b: u8, a: f32) {
        let a = a.clamp(0.0, 1.0);
        for p in self.pixels.iter_mut() {
            let pr = ((*p >> 16) & 0xFF) as f32;
            let pg = ((*p >> 8) & 0xFF) as f32;
            let pb = (*p & 0xFF) as f32;
            *p = rgb(
                (pr + (r as f32 - pr) * a) as u8,
                (pg + (g as f32 - pg) * a) as u8,
                (pb + (b as f32 - pb) * a) as u8,
            );
        }
    }
}
