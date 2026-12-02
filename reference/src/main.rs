mod entity;
mod fb;
mod game;
mod hud;
mod level;
mod player;
mod render;
mod textures;

use fb::Framebuffer;
use game::{Game, Input};
use level::Level;
use minifb::{Key, KeyRepeat, Scale, Window, WindowOptions};
use std::time::{Duration, Instant};
use textures::Textures;

const W: usize = 320;
const H: usize = 200;

/// Load every `*.txt` file in `dir`, in alphabetical order. e1m1.txt comes before e1m2.txt.
fn load_levels(dir: &str) -> Result<Vec<Level>, String> {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("cannot read directory '{dir}': {e} (run the game from the project folder)"))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|p| p.extension().map_or(false, |ext| ext == "txt"))
        .collect();
    paths.sort();
    if paths.is_empty() {
        return Err(format!("no .txt level files found in '{dir}'"));
    }
    let mut levels = Vec::new();
    for path in paths {
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        levels.push(Level::parse(&name, &text)?);
    }
    Ok(levels)
}

fn read_input(w: &Window) -> Input {
    let axis = |neg: Key, pos: Key| (w.is_key_down(pos) as i32 - w.is_key_down(neg) as i32) as f32;
    Input {
        forward: axis(Key::S, Key::W),
        strafe: axis(Key::A, Key::D),
        turn: axis(Key::Left, Key::Right),
        fire: w.is_key_down(Key::Space),
        use_key: w.is_key_pressed(Key::E, KeyRepeat::No),
        restart: w.is_key_pressed(Key::R, KeyRepeat::No),
    }
}

fn main() {
    let levels = match load_levels("levels") {
        Ok(l) => l,
        Err(e) => {
            eprintln!("level error: {e}");
            std::process::exit(1);
        }
    };

    // `cargo run -- --check` validates all levels without opening a window.
    if std::env::args().any(|a| a == "--check") {
        for l in &levels {
            println!("OK  {:<12} {}x{}  {} things", l.name, l.w, l.h, l.spawns.len());
        }
        return;
    }

    let mut window = Window::new(
        "RustDoom",
        W,
        H,
        WindowOptions { scale: Scale::X2, ..WindowOptions::default() },
    )
    .expect("could not open a window");
    window.limit_update_rate(Some(Duration::from_micros(16_600)));

    let textures = Textures::new();
    let mut fb = Framebuffer::new(W, H);
    let mut zbuf = vec![0.0f32; W];
    let mut game = Game::new(levels);
    let mut title = String::new();
    let mut last = Instant::now();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.05);
        last = now;

        let input = read_input(&window);
        game.update(&input, dt);

        render::render_world(&mut fb, &game.level, &textures, &game.player, &mut zbuf);
        render::render_sprites(&mut fb, &textures, &game.player, &game.entities, &zbuf);
        hud::draw(&mut fb, &game);

        let t = game.title();
        if t != title {
            window.set_title(&t);
            title = t;
        }
        window.update_with_buffer(&fb.pixels, W, H).expect("could not update the window");
    }
}
