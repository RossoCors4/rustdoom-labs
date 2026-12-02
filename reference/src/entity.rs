//! Things that live in the level but are not walls: monsters, pickups, the exit.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Enemy,
    Health,
    Ammo,
    Exit,
}

#[derive(Clone)]
pub struct Entity {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub health: i32,
    pub alerted: bool,
    pub cooldown: f32,
}

impl Entity {
    pub fn new(kind: Kind, x: f32, y: f32) -> Entity {
        let health = if kind == Kind::Enemy { 60 } else { 0 };
        Entity { kind, x, y, health, alerted: false, cooldown: 0.0 }
    }

    pub fn is_dead_enemy(&self) -> bool {
        self.kind == Kind::Enemy && self.health <= 0
    }
}
