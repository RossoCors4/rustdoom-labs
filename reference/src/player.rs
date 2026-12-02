pub struct Player {
    pub x: f32,
    pub y: f32,
    /// Radians. 0 = facing east (+x), increasing angle turns clockwise on the top-down map (y points down).
    pub angle: f32,
    pub health: i32,
    pub ammo: i32,
}

impl Player {
    pub fn new() -> Player {
        Player { x: 0.0, y: 0.0, angle: 0.0, health: 100, ammo: 30 }
    }
}
