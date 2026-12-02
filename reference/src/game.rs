//! Game rules: player movement, shooting, monster AI, pickups, level progression.

use crate::entity::{Entity, Kind};
use crate::level::{Level, DOOR};
use crate::player::Player;
use crate::render::cast_ray;

/// What the player wants to do this frame. Keeping this separate from the window library
/// means the game logic never needs to know about keyboards.
#[derive(Default, Clone, Copy)]
pub struct Input {
    pub forward: f32, // -1..1
    pub strafe: f32,  // -1..1
    pub turn: f32,    // -1..1
    pub fire: bool,
    pub use_key: bool,
    pub restart: bool,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    Playing,
    Dead,
    Victory,
}

/// xorshift32: tiny deterministic random number generator.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    fn chance(&mut self, p: f32) -> bool {
        ((self.next() % 1000) as f32 / 1000.0) < p
    }
}

pub struct Game {
    levels: Vec<Level>,
    index: usize,
    pub level: Level,
    pub player: Player,
    pub entities: Vec<Entity>,
    pub mode: Mode,
    fire_cooldown: f32,
    pub muzzle: f32,
    pub hurt: f32,
    rng: Rng,
}

impl Game {
    pub fn new(levels: Vec<Level>) -> Game {
        let mut g = Game {
            level: levels[0].clone(),
            levels,
            index: 0,
            player: Player::new(),
            entities: Vec::new(),
            mode: Mode::Playing,
            fire_cooldown: 0.0,
            muzzle: 0.0,
            hurt: 0.0,
            rng: Rng(0x2545_F491),
        };
        g.start_level(0);
        g
    }

    fn start_level(&mut self, i: usize) {
        self.index = i;
        self.level = self.levels[i].clone();
        self.player.x = self.level.start.0;
        self.player.y = self.level.start.1;
        self.player.angle = 0.0;
        self.entities = self.level.spawns.iter().map(|&(k, x, y)| Entity::new(k, x, y)).collect();
    }

    fn restart_level(&mut self) {
        self.player = Player::new();
        self.start_level(self.index);
        self.mode = Mode::Playing;
    }

    fn restart_game(&mut self) {
        self.player = Player::new();
        self.start_level(0);
        self.mode = Mode::Playing;
    }

    fn next_level(&mut self) {
        if self.index + 1 < self.levels.len() {
            self.start_level(self.index + 1);
        } else {
            self.mode = Mode::Victory;
        }
    }

    pub fn title(&self) -> String {
        match self.mode {
            Mode::Playing => format!(
                "RustDoom - {} - HP {} - AMMO {}",
                self.level.name, self.player.health, self.player.ammo
            ),
            Mode::Dead => "YOU DIED - press R to retry the level".to_string(),
            Mode::Victory => "YOU WIN - press R to play again".to_string(),
        }
    }

    pub fn update(&mut self, input: &Input, dt: f32) {
        match self.mode {
            Mode::Dead => {
                if input.restart {
                    self.restart_level();
                }
                return;
            }
            Mode::Victory => {
                if input.restart {
                    self.restart_game();
                }
                return;
            }
            Mode::Playing => {}
        }

        self.fire_cooldown = (self.fire_cooldown - dt).max(0.0);
        self.muzzle = (self.muzzle - dt).max(0.0);
        self.hurt = (self.hurt - dt).max(0.0);

        self.player_update(input, dt);
        self.level.update_doors(dt, self.player.x, self.player.y);
        self.enemies_update(dt);
        self.pickups_update();

        if self.player.health <= 0 {
            self.mode = Mode::Dead;
        }
    }

    fn player_update(&mut self, input: &Input, dt: f32) {
        let p = &mut self.player;
        p.angle += input.turn * 2.5 * dt;
        let (dx, dy) = (p.angle.cos(), p.angle.sin());

        // normalise so moving diagonally is not faster
        let len = (input.forward * input.forward + input.strafe * input.strafe).sqrt().max(1.0);
        let (f, s) = (input.forward / len, input.strafe / len);
        let step = 3.2 * dt;
        let (nx, ny) = self.level.try_move(p.x, p.y, (dx * f - dy * s) * step, (dy * f + dx * s) * step, 0.25);
        p.x = nx;
        p.y = ny;

        // use: open the door we are looking at
        if input.use_key {
            if let Some(hit) = cast_ray(&self.level, p.x, p.y, dx, dy) {
                if hit.cell == DOOR && hit.dist < 1.5 {
                    self.level.use_door(hit.mx, hit.my);
                }
            }
        }

        // fire: hitscan, the shot arrives instantly
        if input.fire && self.fire_cooldown <= 0.0 && p.ammo > 0 {
            p.ammo -= 1;
            self.fire_cooldown = 0.35;
            self.muzzle = 0.08;
            let wall = cast_ray(&self.level, p.x, p.y, dx, dy).map_or(f32::MAX, |h| h.dist);
            let mut best: Option<(f32, usize)> = None;
            for (i, e) in self.entities.iter().enumerate() {
                if e.kind != Kind::Enemy || e.health <= 0 {
                    continue;
                }
                let (rx, ry) = (e.x - p.x, e.y - p.y);
                let depth = rx * dx + ry * dy;
                let lateral = -rx * dy + ry * dx;
                if depth > 0.0 && depth < wall && lateral.abs() < 0.3 && best.map_or(true, |b| depth < b.0) {
                    best = Some((depth, i));
                }
            }
            if let Some((_, i)) = best {
                self.entities[i].health -= 25;
                self.entities[i].alerted = true;
            }
        }
    }

    fn enemies_update(&mut self, dt: f32) {
        for e in self.entities.iter_mut() {
            if e.kind != Kind::Enemy || e.health <= 0 {
                continue;
            }
            e.cooldown -= dt;
            let (rx, ry) = (self.player.x - e.x, self.player.y - e.y);
            let dist = (rx * rx + ry * ry).sqrt().max(0.001);
            let (ux, uy) = (rx / dist, ry / dist);
            let sees_player = dist < 10.0 && cast_ray(&self.level, e.x, e.y, ux, uy).map_or(true, |h| h.dist > dist);
            if sees_player {
                e.alerted = true;
            }
            if !e.alerted {
                continue;
            }
            if dist > 1.2 {
                let step = 1.4 * dt;
                let (nx, ny) = self.level.try_move(e.x, e.y, ux * step, uy * step, 0.25);
                e.x = nx;
                e.y = ny;
            }
            if sees_player && dist < 6.0 && e.cooldown <= 0.0 {
                e.cooldown = 1.2;
                if self.rng.chance(0.6) {
                    self.player.health -= 5 + (self.rng.next() % 6) as i32;
                    self.hurt = 0.2;
                }
            }
        }
    }

    fn pickups_update(&mut self) {
        let p = &mut self.player;
        let mut finished = false;
        self.entities.retain(|e| {
            let d2 = (e.x - p.x).powi(2) + (e.y - p.y).powi(2);
            match e.kind {
                Kind::Health if d2 < 0.36 && p.health < 100 => {
                    p.health = (p.health + 25).min(100);
                    false
                }
                Kind::Ammo if d2 < 0.36 => {
                    p.ammo += 10;
                    false
                }
                Kind::Exit if d2 < 0.36 => {
                    finished = true;
                    true
                }
                _ => true,
            }
        });
        if finished {
            self.next_level();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(map: &str) -> Game {
        Game::new(vec![Level::parse("t", map).unwrap()])
    }

    fn fire() -> Input {
        Input { fire: true, ..Input::default() }
    }

    #[test]
    fn shooting_hurts_the_enemy_in_front() {
        let mut g = game("#######\n#P.E.X#\n#######");
        g.update(&fire(), 0.016);
        assert_eq!(g.player.ammo, 29);
        let e = g.entities.iter().find(|e| e.kind == Kind::Enemy).unwrap();
        assert_eq!(e.health, 35);
    }

    #[test]
    fn walls_block_shots() {
        let mut g = game("#######\n#P#E.X#\n#######");
        g.update(&fire(), 0.016);
        let e = g.entities.iter().find(|e| e.kind == Kind::Enemy).unwrap();
        assert_eq!(e.health, 60);
    }

    #[test]
    fn walking_over_ammo_picks_it_up() {
        let mut g = game("#######\n#Pa..X#\n#######");
        let go = Input { forward: 1.0, ..Input::default() };
        for _ in 0..30 {
            g.update(&go, 0.016);
        }
        assert_eq!(g.player.ammo, 40);
        assert!(g.entities.iter().all(|e| e.kind != Kind::Ammo));
    }

    #[test]
    fn touching_the_exit_ends_the_game_when_it_is_the_last_level() {
        let mut g = game("#######\n#P.X..#\n#######");
        let go = Input { forward: 1.0, ..Input::default() };
        for _ in 0..60 {
            g.update(&go, 0.016);
        }
        assert!(g.mode == Mode::Victory);
    }
}
