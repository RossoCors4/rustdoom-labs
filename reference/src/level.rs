//! Level data: a grid of cells, doors, spawn points. Loaded from ASCII text files.

use crate::entity::Kind;
use std::collections::VecDeque;

pub const DOOR: u8 = 9;
const VOID: u8 = 255;

#[derive(Clone, Copy, Default)]
pub struct Door {
    pub open: f32,   // 0.0 = closed, 1.0 = fully open
    pub target: f32, // where it is heading
    pub timer: f32,  // seconds until it starts closing again
}

#[derive(Clone)]
pub struct Level {
    pub name: String,
    pub w: usize,
    pub h: usize,
    pub cells: Vec<u8>,
    pub doors: Vec<Door>,
    pub start: (f32, f32),
    pub spawns: Vec<(Kind, f32, f32)>,
}

impl Level {
    pub fn parse(name: &str, text: &str) -> Result<Level, String> {
        let rows: Vec<Vec<char>> = text
            .lines()
            .filter(|l| !l.starts_with(';'))
            .map(|l| l.trim_end().chars().collect())
            .collect();
        let first = rows.iter().position(|r| !r.is_empty()).ok_or(format!("{name}: level is empty"))?;
        let last = rows.iter().rposition(|r| !r.is_empty()).unwrap();
        let rows = &rows[first..=last];

        let h = rows.len();
        let w = rows.iter().map(|r| r.len()).max().unwrap();
        let mut cells = vec![VOID; w * h];
        let mut start = None;
        let mut spawns = Vec::new();

        for (y, row) in rows.iter().enumerate() {
            for (x, &ch) in row.iter().enumerate() {
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                let cell = match ch {
                    '#' => 1,
                    '%' => 2,
                    '=' => 3,
                    'D' => DOOR,
                    '.' => 0,
                    ' ' => VOID,
                    'P' => {
                        if start.is_some() {
                            return Err(format!("{name}: second player start 'P' at column {x}, row {y}"));
                        }
                        start = Some((cx, cy));
                        0
                    }
                    'E' => {
                        spawns.push((Kind::Enemy, cx, cy));
                        0
                    }
                    'h' => {
                        spawns.push((Kind::Health, cx, cy));
                        0
                    }
                    'a' => {
                        spawns.push((Kind::Ammo, cx, cy));
                        0
                    }
                    'X' => {
                        spawns.push((Kind::Exit, cx, cy));
                        0
                    }
                    other => {
                        return Err(format!("{name}: unknown character '{other}' at column {x}, row {y}"));
                    }
                };
                cells[y * w + x] = cell;
            }
        }

        let start = start.ok_or(format!("{name}: no player start 'P'"))?;
        if !spawns.iter().any(|s| s.0 == Kind::Exit) {
            return Err(format!("{name}: no exit 'X'"));
        }
        let level = Level { name: name.to_string(), w, h, cells, doors: vec![Door::default(); w * h], start, spawns };
        level.validate()?;
        Ok(level)
    }

    /// Flood fill (breadth-first search) from the player start. If we can ever step off
    /// the map or into the void, the level has a leak and the renderer could break.
    fn validate(&self) -> Result<(), String> {
        let mut seen = vec![false; self.w * self.h];
        let mut queue = VecDeque::new();
        let (sx, sy) = (self.start.0 as usize, self.start.1 as usize);
        seen[sy * self.w + sx] = true;
        queue.push_back((sx, sy));
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 {
                    return Err(format!("{}: level leaks off the map edge near column {x}, row {y}", self.name));
                }
                let i = ny as usize * self.w + nx as usize;
                match self.cells[i] {
                    VOID => {
                        return Err(format!("{}: open floor touches empty space near column {x}, row {y}", self.name));
                    }
                    0 | DOOR if !seen[i] => {
                        seen[i] = true;
                        queue.push_back((nx as usize, ny as usize));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Cell value at integer coordinates. Anything outside the map counts as wall 1.
    pub fn cell(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return 1;
        }
        self.cells[y as usize * self.w + x as usize]
    }

    pub fn door_open(&self, x: i32, y: i32) -> f32 {
        if self.cell(x, y) == DOOR {
            self.doors[y as usize * self.w + x as usize].open
        } else {
            0.0
        }
    }

    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        match self.cell(x, y) {
            0 => false,
            DOOR => self.door_open(x, y) < 0.9,
            _ => true,
        }
    }

    /// Is a circle of radius `r` at (x, y) touching anything solid? (Approximated by its 4 corners.)
    pub fn blocked(&self, x: f32, y: f32, r: f32) -> bool {
        self.is_solid((x - r).floor() as i32, (y - r).floor() as i32)
            || self.is_solid((x + r).floor() as i32, (y - r).floor() as i32)
            || self.is_solid((x - r).floor() as i32, (y + r).floor() as i32)
            || self.is_solid((x + r).floor() as i32, (y + r).floor() as i32)
    }

    /// Move by (dx, dy), sliding along walls by testing each axis separately.
    pub fn try_move(&self, x: f32, y: f32, dx: f32, dy: f32, r: f32) -> (f32, f32) {
        let mut nx = x;
        let mut ny = y;
        if !self.blocked(x + dx, y, r) {
            nx = x + dx;
        }
        if !self.blocked(nx, y + dy, r) {
            ny = y + dy;
        }
        (nx, ny)
    }

    pub fn use_door(&mut self, x: i32, y: i32) {
        if self.cell(x, y) == DOOR {
            let i = y as usize * self.w + x as usize;
            self.doors[i].target = 1.0;
            self.doors[i].timer = 3.0;
        }
    }

    pub fn update_doors(&mut self, dt: f32, px: f32, py: f32) {
        let (pcx, pcy) = (px.floor() as usize, py.floor() as usize);
        for y in 0..self.h {
            for x in 0..self.w {
                let i = y * self.w + x;
                if self.cells[i] != DOOR {
                    continue;
                }
                let d = &mut self.doors[i];
                if d.open < d.target {
                    d.open = (d.open + dt * 1.5).min(d.target);
                } else if d.open > d.target {
                    d.open = (d.open - dt * 1.5).max(d.target);
                }
                if d.open >= 1.0 {
                    if x == pcx && y == pcy {
                        d.timer = 3.0; // never close on the player
                    } else {
                        d.timer -= dt;
                        if d.timer <= 0.0 {
                            d.target = 0.0;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_level_parses() {
        let l = Level::parse("t", "#####\n#P.X#\n#####").unwrap();
        assert_eq!((l.w, l.h), (5, 3));
        assert_eq!(l.start, (1.5, 1.5));
    }

    #[test]
    fn leak_is_rejected() {
        let e = Level::parse("t", "#####\n#P.X.\n#####").err().unwrap();
        assert!(e.contains("leaks"), "{e}");
    }

    #[test]
    fn missing_player_is_rejected() {
        let e = Level::parse("t", "#####\n#..X#\n#####").err().unwrap();
        assert!(e.contains("no player"), "{e}");
    }

    #[test]
    fn unknown_character_is_rejected() {
        let e = Level::parse("t", "#####\n#P?X#\n#####").err().unwrap();
        assert!(e.contains("unknown character"), "{e}");
    }

    #[test]
    fn walls_block_movement_but_allow_sliding() {
        let l = Level::parse("t", "#####\n#P.X#\n#####").unwrap();
        // moving diagonally into the north wall: x may change, y must not
        let (x, y) = l.try_move(1.5, 1.5, 0.2, -0.9, 0.25);
        assert!(x > 1.5 && (y - 1.5).abs() < 1e-6);
    }

    #[test]
    fn doors_open_and_close_again() {
        let mut l = Level::parse("t", "#####\n#PDX#\n#####").unwrap();
        assert!(l.is_solid(2, 1));
        l.use_door(2, 1);
        l.update_doors(1.0, 1.5, 1.5);
        assert!(!l.is_solid(2, 1));
        l.update_doors(2.5, 1.5, 1.5); // the timer runs out: the door starts closing
        l.update_doors(1.0, 1.5, 1.5);
        assert!(l.is_solid(2, 1));
    }
}
