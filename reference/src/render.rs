//! The renderer: raycasting for walls, floor/ceiling casting, and sprite billboards.

use crate::entity::{Entity, Kind};
use crate::fb::{shade, Framebuffer};
use crate::level::{Level, DOOR};
use crate::player::Player;
use crate::textures::{Texture, Textures, TS};

/// Length of the camera plane relative to the direction vector. 0.66 gives about a 66 degree field of view.
pub const FOV: f32 = 0.66;

pub struct Hit {
    pub dist: f32,   // perpendicular distance to the wall (no fisheye)
    pub cell: u8,    // which wall type was hit
    pub x_side: bool, // true if we hit a wall that faces west/east
    pub u: f32,      // 0..1 position along the wall face, for texturing
    pub mx: i32,     // map cell that was hit
    pub my: i32,
}

/// DDA grid traversal: step from cell border to cell border until a wall is hit.
pub fn cast_ray(level: &Level, ox: f32, oy: f32, dx: f32, dy: f32) -> Option<Hit> {
    let mut mx = ox.floor() as i32;
    let mut my = oy.floor() as i32;
    // distance along the ray between two vertical (x) or two horizontal (y) grid lines
    let ddx = if dx == 0.0 { f32::INFINITY } else { (1.0 / dx).abs() };
    let ddy = if dy == 0.0 { f32::INFINITY } else { (1.0 / dy).abs() };
    let (step_x, mut sdx) = if dx < 0.0 {
        (-1, (ox - mx as f32) * ddx)
    } else {
        (1, (mx as f32 + 1.0 - ox) * ddx)
    };
    let (step_y, mut sdy) = if dy < 0.0 {
        (-1, (oy - my as f32) * ddy)
    } else {
        (1, (my as f32 + 1.0 - oy) * ddy)
    };

    for _ in 0..(level.w + level.h + 2) {
        let x_side;
        if sdx < sdy {
            sdx += ddx;
            mx += step_x;
            x_side = true;
        } else {
            sdy += ddy;
            my += step_y;
            x_side = false;
        }
        let c = level.cell(mx, my);
        if c == 0 {
            continue;
        }
        let dist = if x_side { sdx - ddx } else { sdy - ddy };
        let mut u = if x_side { oy + dist * dy } else { ox + dist * dx };
        u -= u.floor();
        // A sliding door lets the ray through where it has already slid open.
        if c == DOOR && u < level.door_open(mx, my) {
            continue;
        }
        return Some(Hit { dist, cell: c, x_side, u, mx, my });
    }
    None
}

pub fn render_world(fb: &mut Framebuffer, level: &Level, tex: &Textures, p: &Player, zbuf: &mut [f32]) {
    let (dirx, diry) = (p.angle.cos(), p.angle.sin());
    let (plx, ply) = (-diry * FOV, dirx * FOV); // camera plane, perpendicular to direction

    draw_floor_ceiling(fb, tex, p, dirx, diry, plx, ply);

    let w = fb.w;
    for x in 0..w {
        let cam = 2.0 * x as f32 / w as f32 - 1.0; // -1 (left edge) .. +1 (right edge)
        let rdx = dirx + plx * cam;
        let rdy = diry + ply * cam;
        match cast_ray(level, p.x, p.y, rdx, rdy) {
            None => zbuf[x] = f32::MAX,
            Some(hit) => {
                zbuf[x] = hit.dist;
                draw_wall_column(fb, tex, &hit, x, rdx, rdy);
            }
        }
    }
}

fn draw_wall_column(fb: &mut Framebuffer, tex: &Textures, hit: &Hit, x: usize, rdx: f32, rdy: f32) {
    let h = fb.h as i32;
    let line_h = (h as f32 / hit.dist.max(0.0001)) as i32;
    let top = h / 2 - line_h / 2;
    let t = tex.wall(hit.cell);

    let mut u = hit.u;
    if (hit.x_side && rdx > 0.0) || (!hit.x_side && rdy < 0.0) {
        u = 1.0 - u; // keep textures from appearing mirrored on some faces
    }
    let tx = ((u * TS as f32) as usize).min(TS - 1);
    let side_dim = if hit.x_side { 1.0 } else { 0.7 };
    let light = (1.0 / (1.0 + hit.dist * 0.18)).clamp(0.12, 1.0) * side_dim;

    let step = TS as f32 / line_h as f32;
    let y0 = top.max(0);
    let y1 = (top + line_h).min(h);
    let mut tpos = (y0 - top) as f32 * step;
    for y in y0..y1 {
        let ty = (tpos as usize).min(TS - 1);
        tpos += step;
        fb.pixels[y as usize * fb.w + x] = shade(t.get(tx, ty), light);
    }
}

fn draw_floor_ceiling(fb: &mut Framebuffer, tex: &Textures, p: &Player, dirx: f32, diry: f32, plx: f32, ply: f32) {
    let (w, h) = (fb.w, fb.h);
    // rays through the left-most and right-most screen columns
    let (lx, ly) = (dirx - plx, diry - ply);
    let (rx, ry) = (dirx + plx, diry + ply);
    for y in (h / 2)..h {
        let row = (y - h / 2) as f32 + 0.5; // +0.5: use the pixel centre, avoids dividing by zero
        let row_dist = (h as f32 * 0.5) / row;
        let step_x = row_dist * (rx - lx) / w as f32;
        let step_y = row_dist * (ry - ly) / w as f32;
        let mut fx = p.x + row_dist * lx;
        let mut fy = p.y + row_dist * ly;
        let light = (1.0 / (1.0 + row_dist * 0.18)).clamp(0.12, 1.0);
        for x in 0..w {
            let tx = ((fx - fx.floor()) * TS as f32) as usize;
            let ty = ((fy - fy.floor()) * TS as f32) as usize;
            fx += step_x;
            fy += step_y;
            fb.pixels[y * w + x] = shade(tex.floor.get(tx, ty), light);
            fb.pixels[(h - 1 - y) * w + x] = shade(tex.ceiling.get(tx, ty), light);
        }
    }
}

fn sprite_texture<'a>(t: &'a Textures, e: &Entity) -> &'a Texture {
    match e.kind {
        Kind::Enemy => {
            if e.health <= 0 { &t.enemy_dead } else { &t.enemy }
        }
        Kind::Health => &t.health,
        Kind::Ammo => &t.ammo,
        Kind::Exit => &t.exit,
    }
}

/// Draw entities as flat billboards, far to near, hidden where a wall is closer (z-buffer test).
pub fn render_sprites(fb: &mut Framebuffer, tex: &Textures, p: &Player, entities: &[Entity], zbuf: &[f32]) {
    let (dx, dy) = (p.angle.cos(), p.angle.sin());
    let mut order: Vec<(f32, usize)> = entities
        .iter()
        .enumerate()
        .map(|(i, e)| ((e.x - p.x).powi(2) + (e.y - p.y).powi(2), i))
        .collect();
    order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap()); // farthest first

    let (w, h) = (fb.w as i32, fb.h as i32);
    for (_, i) in order {
        let e = &entities[i];
        let rx = e.x - p.x;
        let ry = e.y - p.y;
        let depth = rx * dx + ry * dy; // distance along the view direction
        if depth < 0.2 {
            continue; // behind us or too close
        }
        let lateral = -rx * dy + ry * dx; // distance to the right of the view direction
        let cam = lateral / (depth * FOV);
        let size = (h as f32 / depth) as i32;
        if size <= 0 {
            continue;
        }
        let sprite = sprite_texture(tex, e);
        let cx = ((cam + 1.0) * 0.5 * w as f32) as i32;
        let x0 = cx - size / 2;
        let y0 = h / 2 - size / 2;
        let light = (1.0 / (1.0 + depth * 0.18)).clamp(0.12, 1.0);

        for sx in x0.max(0)..(x0 + size).min(w) {
            if depth >= zbuf[sx as usize] {
                continue; // a wall is in front of this column
            }
            let tx = ((sx - x0) as usize * TS / size as usize).min(TS - 1);
            for sy in y0.max(0)..(y0 + size).min(h) {
                let ty = ((sy - y0) as usize * TS / size as usize).min(TS - 1);
                let c = sprite.get(tx, ty);
                if c >> 24 == 0 {
                    continue; // transparent
                }
                fb.pixels[sy as usize * fb.w + sx as usize] = shade(c, light);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level() -> Level {
        Level::parse("t", "######\n#P..X#\n######").unwrap()
    }

    #[test]
    fn ray_east_hits_far_wall() {
        let hit = cast_ray(&level(), 1.5, 1.5, 1.0, 0.0).unwrap();
        assert!((hit.dist - 3.5).abs() < 1e-4, "dist was {}", hit.dist);
        assert!(hit.x_side);
    }

    #[test]
    fn ray_north_hits_near_wall() {
        let hit = cast_ray(&level(), 1.5, 1.5, 0.0, -1.0).unwrap();
        assert!((hit.dist - 0.5).abs() < 1e-4, "dist was {}", hit.dist);
        assert!(!hit.x_side);
    }

    #[test]
    fn diagonal_ray_reports_perpendicular_distance() {
        // Going north-east at 45 degrees from (1.5, 1.5) hits the north wall after travelling 0.5 in y.
        // For a ray direction that is not unit length the distance is measured in units of that vector.
        let hit = cast_ray(&level(), 1.5, 1.5, 1.0, -1.0).unwrap();
        assert!((hit.dist - 0.5).abs() < 1e-4, "dist was {}", hit.dist);
    }
}
