#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod audio;
mod gfx;

use gfx::*;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use macroquad::color::hsl_to_rgb;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const COLS: i32 = 28;
const ROWS: i32 = 20;
const SW: f32 = 1100.0;
const SH: f32 = 720.0;
const HUD: f32 = 62.0;
const MUSIC_VOL: f32 = 0.5;
const FCX: f32 = COLS as f32 / 2.0;
const FCZ: f32 = ROWS as f32 / 2.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Long Cat 3D - Arcane Edition".to_owned(),
        window_width: SW as i32,
        window_height: SH as i32,
        window_resizable: false,
        sample_count: 4,
        ..Default::default()
    }
}

// ---------- helpers ----------
fn rnd(a: f32, b: f32) -> f32 {
    rand::gen_range(a, b)
}
fn col(h: f32, s: f32, l: f32, a: f32) -> Color {
    let mut c = hsl_to_rgb(h.rem_euclid(1.0), s, l);
    c.a = a;
    c
}
fn with_a(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}
fn lerpf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn ease_out_back(x: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}
fn cc(c: IVec2) -> Vec2 {
    vec2(c.x as f32 + 0.5, c.y as f32 + 0.5)
}
fn w3(p: Vec2, y: f32) -> Vec3 {
    vec3(p.x, y, p.y)
}
fn c3(c: Color) -> Vec3 {
    vec3(c.r, c.g, c.b)
}
fn step_for(level: u32) -> f32 {
    (0.16 - 0.008 * (level as f32 - 1.0)).max(0.06)
}
fn text_c(s: &str, cx: f32, y: f32, size: f32, c: Color) {
    let d = measure_text(s, None, size as u16, 1.0);
    draw_text(s, cx - d.width / 2.0, y, size, c);
}
fn play(s: &Sound, v: f32) {
    play_sound(s, PlaySoundParams { looped: false, volume: v });
}
fn draw_paw_icon(x: f32, y: f32, s: f32, c: Color) {
    draw_circle(x, y + s * 0.25, s * 0.5, c);
    for k in 0..4 {
        let a = -PI / 2.0 + (k as f32 - 1.5) * 0.62;
        draw_circle(x + a.cos() * s * 0.85, y + a.sin() * s * 0.85 - s * 0.05, s * 0.27, c);
    }
}
fn glow2(g: &Gfx, x: f32, y: f32, r: f32, c: Color) {
    draw_texture_ex(&g.glow, x - r, y - r, c, DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
}
fn angdiff(a: f32, b: f32) -> f32 {
    let mut d = (b - a) % TAU;
    if d > PI {
        d -= TAU;
    }
    if d < -PI {
        d += TAU;
    }
    d
}

// ---------- entities ----------
struct Particle {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    max: f32,
    size: f32,
    color: Color,
    grav: f32,
    kind: u8, // 0 dot, 1 heart, 2 sparkle, 3 fur puff, 4 wisp
}
struct Ring {
    pos: Vec3,
    age: f32,
    max: f32,
    r: f32,
    color: Color,
    kind: u8, // 0 plain ring, 1 rune circle, 2 rays
}
struct Popup {
    pos: Vec3,
    text: String,
    age: f32,
    color: Color,
    size: f32,
}
struct Mote {
    pos: Vec3,
    vel: Vec3,
    ph: f32,
    size: f32,
}
struct Paw {
    pos: Vec2,
    age: f32,
    ang: f32,
}
struct Sounds {
    eat: [Sound; 8],
    fish: Sound,
    yarn: Sound,
    turn: Sound,
    die: Sound,
    pop: [Sound; 3],
    level: Sound,
    start: Sound,
    over: Sound,
    music: Sound,
    bolt: Sound,
    blast: Sound,
    zap: Sound,
    enemy: Sound,
    power: Sound,
    weapon: Sound,
    chest: Sound,
    hurt: Sound,
    gem: Sound,
}

#[derive(PartialEq, Clone, Copy)]
enum State {
    Menu,
    Playing,
    Paused,
    Dead,
}
#[derive(PartialEq, Clone, Copy)]
enum Pick {
    Fish,
    Yarn,
    Shield,
    Magnet,
    Ghost,
    Double,
    Bolt,
    Meow,
    Lightning,
    Chest,
    Golden,
    Gem,
}
impl Pick {
    fn hue(self) -> f32 {
        match self {
            Pick::Fish => 0.55,
            Pick::Yarn => 0.85,
            Pick::Shield => 0.52,
            Pick::Magnet => 0.88,
            Pick::Ghost => 0.62,
            Pick::Double => 0.13,
            Pick::Bolt => 0.78,
            Pick::Meow => 0.06,
            Pick::Lightning => 0.16,
            Pick::Chest => 0.12,
            Pick::Golden => 0.13,
            Pick::Gem => 0.5,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Pick::Fish => "FISH",
            Pick::Yarn => "YARN",
            Pick::Shield => "SHIELD",
            Pick::Magnet => "MAGNET",
            Pick::Ghost => "GHOST PAWS",
            Pick::Double => "DOUBLE SCORE",
            Pick::Bolt => "SPELL BOLT",
            Pick::Meow => "MEOW BLAST",
            Pick::Lightning => "WHISKER BOLT",
            Pick::Chest => "PRIZE CHEST",
            Pick::Golden => "GOLDEN MOUSE",
            Pick::Gem => "GEM",
        }
    }
    fn life(self) -> f32 {
        match self {
            Pick::Fish | Pick::Yarn => 9.0,
            Pick::Gem => 10.0,
            Pick::Golden => 10.0,
            _ => 12.0,
        }
    }
    fn grows(self) -> bool {
        matches!(self, Pick::Fish | Pick::Yarn | Pick::Golden)
    }
}
#[derive(PartialEq, Clone, Copy)]
enum Weapon {
    Bolt,
    Meow,
    Lightning,
}
impl Weapon {
    fn name(self) -> &'static str {
        match self {
            Weapon::Bolt => "SPELL BOLT",
            Weapon::Meow => "MEOW BLAST",
            Weapon::Lightning => "WHISKER LIGHTNING",
        }
    }
    fn hue(self) -> f32 {
        match self {
            Weapon::Bolt => 0.78,
            Weapon::Meow => 0.06,
            Weapon::Lightning => 0.16,
        }
    }
    fn ammo(self) -> u32 {
        match self {
            Weapon::Bolt => 12,
            Weapon::Meow => 4,
            Weapon::Lightning => 6,
        }
    }
}
struct Pickup {
    cell: IVec2,
    prev: IVec2,
    left: f32,
    age: f32,
    kind: Pick,
    mv: f32,
}
struct Enemy {
    cell: IVec2,
    prev: IVec2,
    mv: f32,
    age: f32,
}
struct Bolt {
    pos: Vec3,
    dir: Vec3,
    life: f32,
}
struct Zap {
    pts: Vec<Vec3>,
    age: f32,
}
#[derive(PartialEq, Clone, Copy)]
enum Eat {
    Mouse,
    Fish,
    Yarn,
}

const CAM_NAMES: [&str; 3] = ["CHASE CAM", "TILTED VIEW", "TOP VIEW"];

struct Game {
    state: State,
    snake: Vec<IVec2>,
    prev: Vec<IVec2>,
    dir: IVec2,
    queue: Vec<IVec2>,
    timer: f32,
    step: f32,
    mouse: IVec2,
    mouse_age: f32,
    pickups: Vec<Pickup>,
    enemies: Vec<Enemy>,
    bolts: Vec<Bolt>,
    zaps: Vec<Zap>,
    weapon: Option<(Weapon, u32)>,
    fire_cd: f32,
    shield: f32,
    magnet: f32,
    ghost: f32,
    double: f32,
    invuln: f32,
    hurt_flash: f32,
    spawn_t: f32,
    pick_t: f32,
    grow: u32,
    score: u32,
    high: u32,
    new_high: bool,
    level: u32,
    eaten: u32,
    combo: u32,
    combo_t: f32,
    zoomies: f32,
    slow: f32,
    chomp: f32,
    aurora: f32,
    bulges: Vec<f32>,
    particles: Vec<Particle>,
    rings: Vec<Ring>,
    popups: Vec<Popup>,
    motes: Vec<Mote>,
    paws: Vec<Paw>,
    paw_flip: bool,
    shake: f32,
    flash: f32,
    score_pop: f32,
    border_pulse: f32,
    t: f32,
    pop_t: f32,
    pop_n: usize,
    over_t: f32,
    last_head: Vec2,
    music_on: bool,
    cam: Cam,
    cam_mode: usize,
    cam_yaw: f32,
    cam_note: f32,
    demo: bool,
}

impl Game {
    fn new(high: u32) -> Self {
        let motes = (0..90)
            .map(|_| Mote {
                pos: vec3(rnd(-6.0, COLS as f32 + 6.0), rnd(0.3, 4.0), rnd(-6.0, ROWS as f32 + 6.0)),
                vel: vec3(rnd(-0.3, 0.3), rnd(-0.15, 0.25), rnd(-0.3, 0.3)),
                ph: rnd(0.0, TAU),
                size: rnd(0.8, 1.8),
            })
            .collect();
        let mut g = Game {
            state: State::Menu,
            snake: vec![],
            prev: vec![],
            dir: ivec2(1, 0),
            queue: vec![],
            timer: 0.0,
            step: step_for(1),
            mouse: ivec2(-1, -1),
            mouse_age: 0.0,
            pickups: vec![],
            enemies: vec![],
            bolts: vec![],
            zaps: vec![],
            weapon: None,
            fire_cd: 0.0,
            shield: 0.0,
            magnet: 0.0,
            ghost: 0.0,
            double: 0.0,
            invuln: 0.0,
            hurt_flash: 0.0,
            spawn_t: 3.0,
            pick_t: 8.0,
            grow: 0,
            score: 0,
            high,
            new_high: false,
            level: 1,
            eaten: 0,
            combo: 0,
            combo_t: 0.0,
            zoomies: 0.0,
            slow: 0.0,
            chomp: 0.0,
            aurora: 0.0,
            bulges: vec![],
            particles: vec![],
            rings: vec![],
            popups: vec![],
            motes,
            paws: vec![],
            paw_flip: false,
            shake: 0.0,
            flash: 0.0,
            score_pop: 0.0,
            border_pulse: 0.0,
            t: 0.0,
            pop_t: 0.0,
            pop_n: 0,
            over_t: 0.0,
            last_head: vec2(FCX, FCZ),
            music_on: true,
            cam: Cam { pos: vec3(FCX, 19.0, 28.0), target: vec3(FCX, 0.0, 11.0), up: Vec3::Y, fovy: 58f32.to_radians() },
            cam_mode: 1,
            cam_yaw: 0.0,
            cam_note: 0.0,
            demo: std::env::var("LONGCAT_DEMO").is_ok(),
        };
        g.reset();
        g.state = State::Menu;
        g
    }

    fn reset(&mut self) {
        self.snake = vec![ivec2(8, 10), ivec2(7, 10), ivec2(6, 10), ivec2(5, 10)];
        self.prev = self.snake.clone();
        self.dir = ivec2(1, 0);
        self.queue.clear();
        self.timer = 0.0;
        self.level = 1;
        self.step = step_for(1);
        self.score = 0;
        self.eaten = 0;
        self.combo = 0;
        self.combo_t = 0.0;
        self.pickups.clear();
        self.enemies.clear();
        self.bolts.clear();
        self.zaps.clear();
        self.weapon = None;
        self.fire_cd = 0.0;
        self.shield = 0.0;
        self.magnet = 0.0;
        self.ghost = 0.0;
        self.double = 0.0;
        self.invuln = 0.0;
        self.hurt_flash = 0.0;
        self.spawn_t = 4.0;
        self.pick_t = 8.0;
        self.grow = 0;
        self.zoomies = 0.0;
        self.slow = 0.0;
        self.chomp = 0.0;
        self.aurora = 0.0;
        self.new_high = false;
        self.over_t = 0.0;
        self.pop_n = 0;
        self.bulges.clear();
        self.particles.clear();
        self.popups.clear();
        self.rings.clear();
        self.paws.clear();
        self.mouse = self.free_cell();
        self.mouse_age = 0.0;
        self.cam_yaw = 0.0;
        if self.demo {
            self.eaten = 6;
            self.weapon = Some((Weapon::Bolt, 12));
            let items = [
                (ivec2(10, 7), Pick::Magnet),
                (ivec2(13, 7), Pick::Ghost),
                (ivec2(16, 7), Pick::Double),
                (ivec2(10, 13), Pick::Bolt),
                (ivec2(13, 13), Pick::Meow),
                (ivec2(16, 13), Pick::Lightning),
                (ivec2(14, 10), Pick::Chest),
                (ivec2(19, 10), Pick::Gem),
                (ivec2(22, 5), Pick::Golden),
                (ivec2(11, 10), Pick::Shield),
            ];
            for (c, k) in items {
                self.pickups.push(Pickup { cell: c, prev: c, left: 60.0, age: 0.0, kind: k, mv: 0.4 });
            }
            for c in [ivec2(23, 10), ivec2(21, 14)] {
                self.enemies.push(Enemy { cell: c, prev: c, mv: 0.5, age: 1.0 });
            }
        }
    }

    fn theme(&self) -> f32 {
        [0.72, 0.55, 0.9, 0.35, 0.62][((self.level - 1) % 5) as usize]
    }
    fn magic(&self) -> f32 {
        [0.78, 0.5, 0.97, 0.3, 0.57][((self.level - 1) % 5) as usize]
    }
    fn cur_step(&self) -> f32 {
        self.step * if self.slow > 0.0 { 1.7 } else { 1.0 }
    }

    fn free_cell(&self) -> IVec2 {
        loop {
            let c = ivec2(rand::gen_range(0, COLS), rand::gen_range(0, ROWS));
            if !self.snake.contains(&c)
                && c != self.mouse
                && !self.pickups.iter().any(|p| p.cell == c)
                && !self.enemies.iter().any(|e| e.cell == c)
            {
                return c;
            }
        }
    }

    fn ring(&mut self, pos: Vec3, max: f32, r: f32, color: Color, kind: u8) {
        self.rings.push(Ring { pos, age: 0.0, max, r, color, kind });
    }

    fn burst(&mut self, pos: Vec3, hue: f32, n: usize, speed: f32, grav: f32, kind: u8) {
        for _ in 0..n {
            let d = vec3(rnd(-1.0, 1.0), rnd(-0.1, 1.3), rnd(-1.0, 1.0)).normalize_or_zero();
            let s = rnd(0.2, 1.0) * speed;
            let l = if kind == 4 { rnd(1.0, 2.2) } else { rnd(0.5, 1.2) };
            let size = match kind {
                1 => rnd(0.22, 0.38),
                2 => rnd(0.16, 0.32),
                3 => rnd(0.22, 0.42),
                4 => rnd(0.12, 0.22),
                _ => rnd(0.07, 0.15),
            };
            let (sat, lig) = if kind == 3 { (0.8, 0.55) } else { (0.9, 0.68) };
            self.particles.push(Particle {
                pos,
                vel: d * s,
                life: l,
                max: l,
                size,
                color: col(hue + rnd(-0.04, 0.04), sat, lig, 1.0),
                grav: match kind {
                    1 => -1.6,
                    4 => -1.2,
                    _ => grav,
                },
                kind,
            });
        }
    }

    fn visual_points(&self) -> Vec<Vec2> {
        let tt = if self.state == State::Playing { (self.timer / self.cur_step()).clamp(0.0, 1.0) } else { 1.0 };
        self.snake
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                let a = cc(self.prev.get(i).copied().unwrap_or(c));
                let b = cc(c);
                a + (b - a) * tt
            })
            .collect()
    }

    fn die(&mut self, snd: &Sounds) {
        self.state = State::Dead;
        self.prev = self.snake.clone();
        self.shake = 1.2;
        self.flash = 0.7;
        self.pop_t = 0.0;
        self.pop_n = 0;
        self.combo = 0;
        play(&snd.die, 0.9);
        let hp = cc(self.snake[0]);
        self.last_head = hp;
        let p = w3(hp, 0.05);
        self.ring(p, 0.9, 8.0, col(0.0, 0.9, 0.6, 1.0), 0);
        self.ring(p, 1.2, 6.0, col(self.magic(), 0.9, 0.6, 1.0), 1);
        if self.score > self.high {
            self.high = self.score;
            self.new_high = true;
            let _ = std::fs::write("longcat3d_highscore.txt", self.high.to_string());
        }
    }

    fn on_eat(&mut self, pos: Vec3, what: Eat, snd: &Sounds) {
        if self.combo_t > 0.0 {
            self.combo += 1;
        } else {
            self.combo = 1;
        }
        self.combo_t = 3.0;
        let mult = self.combo.min(8);
        let base = match what {
            Eat::Mouse => 10,
            Eat::Fish => 50,
            Eat::Yarn => 30,
        };
        let pts = base * mult * self.smul();
        self.score += pts;
        self.score_pop = 1.0;
        self.chomp = 0.35;
        self.bulges.push(0.0);
        let mg = self.magic();
        let hue = match what {
            Eat::Mouse => mg,
            Eat::Fish => 0.55,
            Eat::Yarn => 0.85,
        };
        let fl = vec3(pos.x, 0.05, pos.z);
        self.burst(pos, hue, 7, 3.5, 0.0, 1);
        self.burst(pos, 0.13, 18, 6.0, 5.0, 2);
        self.burst(pos, hue, 10, 2.5, 0.0, 4);
        self.burst(pos, 0.08, 5, 2.5, 0.0, 3);
        self.ring(fl, 0.9, 3.4, col(hue, 0.9, 0.65, 1.0), 1);
        self.ring(pos, 0.5, 2.8, col(hue, 0.9, 0.7, 1.0), 2);
        self.ring(fl, 0.4, 2.2, col(hue, 0.9, 0.8, 1.0), 0);
        self.popups.push(Popup { pos: pos + vec3(0.0, 0.8, 0.0), text: format!("+{}", pts), age: 0.0, color: col(0.12, 0.95, 0.72, 1.0), size: 32.0 });
        if mult > 1 {
            self.popups.push(Popup { pos: pos + vec3(0.0, 1.5, 0.0), text: format!("x{} COMBO", mult), age: 0.0, color: col(0.95, 0.9, 0.75, 1.0), size: 24.0 });
        }
        self.shake = self.shake.max(0.2);
        self.border_pulse = 1.0;
        match what {
            Eat::Fish => {
                self.grow = 2;
                self.zoomies = 6.0;
                self.flash = 0.3;
                self.aurora = 2.5;
                play(&snd.fish, 0.8);
                self.popups.push(Popup { pos: pos + vec3(0.0, 2.2, 0.0), text: "ZOOMIES!".to_string(), age: 0.0, color: col(0.55, 0.9, 0.7, 1.0), size: 28.0 });
            }
            Eat::Yarn => {
                self.slow = 6.0;
                play(&snd.yarn, 0.8);
                self.popups.push(Popup { pos: pos + vec3(0.0, 2.2, 0.0), text: "TIME SLOWS...".to_string(), age: 0.0, color: col(0.85, 0.8, 0.75, 1.0), size: 28.0 });
            }
            Eat::Mouse => {
                self.eaten += 1;
                self.mouse = self.free_cell();
                self.mouse_age = 0.0;
                play(&snd.eat[(mult - 1) as usize], 0.7);
                if self.eaten % 5 == 0 {
                    self.level += 1;
                    self.step = step_for(self.level);
                    self.flash = 0.45;
                    self.aurora = 3.5;
                    play(&snd.level, 0.75);
                    let c = vec3(FCX, 0.05, FCZ);
                    let m2 = self.magic();
                    self.ring(c, 1.5, 17.0, col(m2, 0.9, 0.65, 1.0), 1);
                    self.ring(c, 1.1, 13.0, col(m2, 0.9, 0.75, 1.0), 0);
                    self.burst(c + vec3(0.0, 1.0, 0.0), m2, 50, 9.0, 0.0, 2);
                    self.popups.push(Popup { pos: vec3(FCX, 2.0, FCZ), text: format!("LEVEL {}", self.level), age: 0.0, color: WHITE, size: 80.0 });
                }
                if rnd(0.0, 1.0) < 0.3 {
                    self.spawn_pickup(None);
                }
            }
        }
    }

    fn smul(&self) -> u32 {
        if self.double > 0.0 {
            2
        } else {
            1
        }
    }

    fn inb(c: IVec2) -> bool {
        c.x >= 0 && c.y >= 0 && c.x < COLS && c.y < ROWS
    }

    fn pull(&self, c: IVec2, h: IVec2) -> IVec2 {
        let d = h - c;
        if d.x.abs() + d.y.abs() <= 1 {
            return c;
        }
        let st = if d.x.abs() >= d.y.abs() { ivec2(d.x.signum(), 0) } else { ivec2(0, d.y.signum()) };
        let n = c + st;
        if self.snake.contains(&n) {
            c
        } else {
            n
        }
    }

    fn random_pick() -> Pick {
        let table = [
            (Pick::Fish, 14),
            (Pick::Yarn, 10),
            (Pick::Shield, 10),
            (Pick::Magnet, 8),
            (Pick::Ghost, 8),
            (Pick::Double, 8),
            (Pick::Bolt, 10),
            (Pick::Meow, 8),
            (Pick::Lightning, 8),
            (Pick::Chest, 7),
            (Pick::Golden, 5),
        ];
        let total: i32 = table.iter().map(|t| t.1).sum();
        let mut r = rand::gen_range(0, total);
        for (k, w) in table {
            if r < w {
                return k;
            }
            r -= w;
        }
        Pick::Fish
    }

    fn spawn_pickup(&mut self, kind: Option<Pick>) {
        if self.pickups.len() >= 4 {
            return;
        }
        let kind = kind.unwrap_or_else(Self::random_pick);
        let cell = self.free_cell();
        self.pickups.push(Pickup { cell, prev: cell, left: kind.life(), age: 0.0, kind, mv: 0.4 });
        let p = w3(cc(cell), 0.5);
        self.ring(vec3(p.x, 0.05, p.z), 0.8, 2.0, col(kind.hue(), 0.9, 0.7, 1.0), 1);
    }

    fn give_weapon(&mut self, w: Weapon) {
        let add = w.ammo();
        self.weapon = match self.weapon {
            Some((cw, a)) if cw == w => Some((w, a + add)),
            _ => Some((w, add)),
        };
    }

    fn pickup_fx(&mut self, pos: Vec3, hue: f32, text: &str, snd: &Sounds, weapon: bool) {
        self.burst(pos, hue, 24, 5.0, 2.0, 2);
        self.burst(pos, hue, 10, 2.0, 0.0, 4);
        let fl = vec3(pos.x, 0.05, pos.z);
        self.ring(fl, 0.9, 4.0, col(hue, 0.9, 0.65, 1.0), 1);
        self.ring(fl, 0.5, 3.0, col(hue, 0.9, 0.8, 1.0), 0);
        self.popups.push(Popup { pos: pos + vec3(0.0, 1.0, 0.0), text: text.to_string(), age: 0.0, color: col(hue, 0.8, 0.75, 1.0), size: 34.0 });
        self.shake = self.shake.max(0.15);
        self.border_pulse = 1.0;
        play(if weapon { &snd.weapon } else { &snd.power }, 0.8);
    }

    fn collect(&mut self, kind: Pick, pos: Vec3, snd: &Sounds) {
        match kind {
            Pick::Fish => self.on_eat(pos, Eat::Fish, snd),
            Pick::Yarn => self.on_eat(pos, Eat::Yarn, snd),
            Pick::Shield => {
                self.shield = 10.0;
                self.pickup_fx(pos, kind.hue(), "SHIELD!", snd, false);
            }
            Pick::Magnet => {
                self.magnet = 10.0;
                self.pickup_fx(pos, kind.hue(), "MAGNET!", snd, false);
            }
            Pick::Ghost => {
                self.ghost = 8.0;
                self.pickup_fx(pos, kind.hue(), "GHOST PAWS!", snd, false);
            }
            Pick::Double => {
                self.double = 12.0;
                self.pickup_fx(pos, kind.hue(), "DOUBLE SCORE!", snd, false);
            }
            Pick::Bolt | Pick::Meow | Pick::Lightning => {
                let w = match kind {
                    Pick::Bolt => Weapon::Bolt,
                    Pick::Meow => Weapon::Meow,
                    _ => Weapon::Lightning,
                };
                self.give_weapon(w);
                self.pickup_fx(pos, kind.hue(), &format!("{}  SPACE to fire", w.name()), snd, true);
            }
            Pick::Gem => {
                self.score += 25 * self.smul();
                self.score_pop = 1.0;
                self.burst(pos, 0.5, 14, 4.0, 3.0, 2);
                self.popups.push(Popup { pos: pos + vec3(0.0, 0.8, 0.0), text: format!("+{}", 25 * self.smul()), age: 0.0, color: col(0.5, 0.8, 0.75, 1.0), size: 28.0 });
                play(&snd.gem, 0.7);
            }
            Pick::Golden => {
                let pts = 100 * self.combo.max(1).min(8) * self.smul();
                self.score += pts;
                self.score_pop = 1.0;
                self.grow = 2;
                self.chomp = 0.35;
                self.burst(pos, 0.13, 40, 6.0, 3.0, 2);
                self.burst(pos, 0.13, 6, 3.0, 0.0, 1);
                self.ring(vec3(pos.x, 0.05, pos.z), 1.0, 5.0, col(0.13, 0.9, 0.65, 1.0), 1);
                self.popups.push(Popup { pos: pos + vec3(0.0, 1.0, 0.0), text: format!("GOLDEN MOUSE +{}", pts), age: 0.0, color: col(0.13, 0.9, 0.7, 1.0), size: 34.0 });
                self.flash = 0.25;
                play(&snd.fish, 0.8);
            }
            Pick::Chest => {
                let pts = 100 * self.smul();
                self.score += pts;
                self.score_pop = 1.0;
                self.flash = 0.3;
                self.shake = 0.5;
                self.burst(pos, 0.13, 60, 7.0, 6.0, 2);
                self.burst(pos, 0.13, 10, 3.0, 0.0, 1);
                self.ring(vec3(pos.x, 0.05, pos.z), 1.2, 7.0, col(0.13, 0.9, 0.65, 1.0), 1);
                self.popups.push(Popup { pos: pos + vec3(0.0, 1.0, 0.0), text: format!("PRIZE CHEST! +{}", pts), age: 0.0, color: col(0.13, 0.9, 0.72, 1.0), size: 38.0 });
                play(&snd.chest, 0.9);
                // guaranteed reward + a shower of gems
                let rewards = [Pick::Shield, Pick::Magnet, Pick::Ghost, Pick::Double, Pick::Bolt, Pick::Meow, Pick::Lightning];
                let r = rewards[rand::gen_range(0, rewards.len() as i32) as usize];
                self.collect(r, pos + vec3(0.0, 0.5, 0.0), snd);
                for _ in 0..3 {
                    let c = self.free_cell();
                    self.pickups.push(Pickup { cell: c, prev: c, left: Pick::Gem.life(), age: 0.0, kind: Pick::Gem, mv: 0.4 });
                }
            }
        }
    }

    fn kill_fx(&mut self, p: Vec3) {
        self.burst(p, 0.78, 14, 4.0, 4.0, 3);
        self.burst(p, 0.9, 12, 5.0, 2.0, 2);
        self.burst(p, 0.8, 6, 1.5, 0.0, 4);
        self.ring(vec3(p.x, 0.05, p.z), 0.5, 2.4, col(0.9, 0.9, 0.6, 1.0), 0);
    }

    fn enemy_world(&self, e: &Enemy) -> Vec2 {
        let interval = self.enemy_interval();
        let k = 1.0 - (e.mv / interval).clamp(0.0, 1.0);
        cc(e.prev) + (cc(e.cell) - cc(e.prev)) * k
    }

    fn enemy_interval(&self) -> f32 {
        (0.55 - 0.03 * self.level as f32).max(0.28)
    }

    fn kill_enemy(&mut self, i: usize, snd: &Sounds) {
        let e = self.enemies.remove(i);
        let p = w3(cc(e.cell), 0.6);
        self.kill_fx(p);
        let pts = 20 * self.smul();
        self.score += pts;
        self.score_pop = 1.0;
        self.popups.push(Popup { pos: p + vec3(0.0, 0.8, 0.0), text: format!("+{}", pts), age: 0.0, color: col(0.85, 0.8, 0.75, 1.0), size: 26.0 });
        play(&snd.enemy, 0.7);
        if rnd(0.0, 1.0) < 0.6 && self.pickups.len() < 6 {
            let c = e.cell;
            if !self.pickups.iter().any(|q| q.cell == c) && !self.snake.contains(&c) {
                self.pickups.push(Pickup { cell: c, prev: c, left: Pick::Gem.life(), age: 0.0, kind: Pick::Gem, mv: 0.4 });
            }
        }
    }

    fn enemy_hit(&mut self, i: usize, snd: &Sounds) {
        if self.shield > 0.0 {
            self.kill_enemy(i, snd);
            return;
        }
        let e = self.enemies.remove(i);
        let p = w3(cc(e.cell), 0.6);
        self.kill_fx(p);
        let new_len = self.snake.len().saturating_sub(3).max(4);
        for k in new_len..self.snake.len() {
            let sp = w3(cc(self.snake[k]), 0.5);
            self.burst(sp, 0.08, 6, 4.0, 5.0, 3);
            self.burst(sp, 0.08, 4, 5.0, 5.0, 2);
        }
        self.snake.truncate(new_len);
        self.prev.truncate(new_len);
        self.invuln = 1.4;
        self.shake = self.shake.max(0.7);
        self.hurt_flash = 0.5;
        self.combo = 0;
        play(&snd.hurt, 0.9);
        self.popups.push(Popup { pos: p + vec3(0.0, 1.0, 0.0), text: "OUCH! -3".to_string(), age: 0.0, color: col(0.0, 0.9, 0.65, 1.0), size: 34.0 });
    }

    fn check_enemy_hits(&mut self, snd: &Sounds) {
        if self.ghost > 0.0 || (self.invuln > 0.0 && self.shield <= 0.0) {
            return;
        }
        let mut hit = vec![];
        for (i, e) in self.enemies.iter().enumerate() {
            if e.age > 0.8 && self.snake.contains(&e.cell) {
                hit.push(i);
            }
        }
        for i in hit.into_iter().rev() {
            self.enemy_hit(i, snd);
        }
    }

    fn fire(&mut self, snd: &Sounds) {
        let Some((w, ammo)) = self.weapon else { return };
        if self.fire_cd > 0.0 || ammo == 0 {
            return;
        }
        let head = cc(self.snake[0]);
        let hp = w3(head, 0.8);
        let fwd = vec3(self.dir.x as f32, 0.0, self.dir.y as f32);
        match w {
            Weapon::Bolt => {
                self.bolts.push(Bolt { pos: hp + fwd * 0.8, dir: fwd, life: 1.6 });
                self.burst(hp + fwd * 0.8, 0.78, 10, 3.0, 0.0, 2);
                self.fire_cd = 0.18;
                play(&snd.bolt, 0.6);
            }
            Weapon::Meow => {
                for i in (0..self.enemies.len()).rev() {
                    if (cc(self.enemies[i].cell) - head).length() <= 5.8 {
                        self.kill_enemy(i, snd);
                    }
                }
                let fl = vec3(head.x, 0.05, head.y);
                self.ring(fl, 0.8, 6.5, col(0.06, 0.9, 0.65, 1.0), 1);
                self.ring(fl, 0.6, 6.0, col(0.08, 0.9, 0.75, 1.0), 0);
                self.ring(hp, 0.5, 4.0, col(0.08, 0.9, 0.75, 1.0), 2);
                self.burst(hp, 0.08, 40, 8.0, 0.0, 2);
                self.shake = self.shake.max(0.6);
                self.flash = 0.25;
                self.fire_cd = 0.6;
                play(&snd.blast, 0.9);
            }
            Weapon::Lightning => {
                let mut idx: Vec<(usize, f32)> = self
                    .enemies
                    .iter()
                    .enumerate()
                    .map(|(i, e)| (i, (cc(e.cell) - head).length()))
                    .filter(|(_, d)| *d <= 11.0)
                    .collect();
                if idx.is_empty() {
                    return;
                }
                idx.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
                idx.truncate(3);
                let mut from = hp;
                let mut targets: Vec<(usize, Vec3)> = vec![];
                for (i, _) in &idx {
                    let to = w3(self.enemy_world(&self.enemies[*i]), 0.6);
                    targets.push((*i, to));
                    let mut pts = vec![from];
                    let n = 9;
                    for k in 1..n {
                        let f = k as f32 / n as f32;
                        let base = from.lerp(to, f);
                        pts.push(base + vec3(rnd(-0.35, 0.35), rnd(-0.25, 0.25), rnd(-0.35, 0.35)));
                    }
                    pts.push(to);
                    self.zaps.push(Zap { pts, age: 0.0 });
                    from = to;
                }
                let mut order: Vec<usize> = targets.iter().map(|t| t.0).collect();
                order.sort_unstable_by(|a, b| b.cmp(a));
                for i in order {
                    self.kill_enemy(i, snd);
                }
                self.shake = self.shake.max(0.3);
                self.flash = 0.15;
                self.fire_cd = 0.4;
                play(&snd.zap, 0.8);
            }
        }
        let left = ammo - 1;
        self.weapon = if left == 0 { None } else { Some((w, left)) };
    }

    fn update_world(&mut self, dt: f32, snd: &Sounds) {
        let edt = if self.slow > 0.0 { dt / 1.7 } else { dt };
        self.fire_cd = (self.fire_cd - dt).max(0.0);
        self.shield = (self.shield - dt).max(0.0);
        self.magnet = (self.magnet - dt).max(0.0);
        self.ghost = (self.ghost - dt).max(0.0);
        self.double = (self.double - dt).max(0.0);
        self.invuln = (self.invuln - dt).max(0.0);
        self.hurt_flash = (self.hurt_flash - dt * 2.0).max(0.0);

        // pickups
        let head = self.snake[0];
        let occupied: Vec<IVec2> = self.pickups.iter().map(|p| p.cell).collect();
        let mut expired = vec![];
        for (i, p) in self.pickups.iter_mut().enumerate() {
            p.age += dt;
            p.left -= dt;
            if p.left <= 0.0 {
                expired.push(i);
            }
            if p.kind == Pick::Golden {
                p.mv -= edt;
                if p.mv <= 0.0 {
                    p.mv += 0.38;
                    p.prev = p.cell;
                    let mut best = p.cell;
                    let mut bd = (p.cell - head).as_vec2().length();
                    for d in [ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1)] {
                        let n = p.cell + d;
                        if !Game::inb(n) || self.snake.contains(&n) || occupied.contains(&n) {
                            continue;
                        }
                        let dd = (n - head).as_vec2().length() + rnd(0.0, 0.8);
                        if dd > bd {
                            bd = dd;
                            best = n;
                        }
                    }
                    p.cell = best;
                }
            }
        }
        for i in expired.into_iter().rev() {
            let p = self.pickups.remove(i);
            let pos = w3(cc(p.cell), 0.5);
            self.burst(pos, p.kind.hue(), 12, 3.0, 2.0, 2);
            self.burst(pos, p.kind.hue(), 5, 1.5, 0.0, 4);
        }

        // pickup spawning
        self.pick_t -= dt;
        if self.pick_t <= 0.0 {
            self.pick_t = rnd(9.0, 15.0);
            self.spawn_pickup(None);
        }

        // enemies
        self.spawn_t -= dt;
        let target = ((self.eaten + 1) / 3).min(6) as usize;
        if self.enemies.len() < target && self.spawn_t <= 0.0 {
            self.spawn_t = rnd(3.0, 5.0);
            for _ in 0..30 {
                let c = ivec2(rand::gen_range(0, COLS), rand::gen_range(0, ROWS));
                if (c - head).as_vec2().length() > 8.0 && !self.snake.contains(&c) && c != self.mouse {
                    self.enemies.push(Enemy { cell: c, prev: c, mv: self.enemy_interval(), age: 0.0 });
                    let p = w3(cc(c), 0.05);
                    self.ring(p, 0.9, 2.6, col(0.78, 0.9, 0.55, 1.0), 1);
                    break;
                }
            }
        }
        let interval = self.enemy_interval();
        for e in &mut self.enemies {
            e.age += edt;
            e.mv -= edt;
            if e.mv <= 0.0 {
                e.mv += interval;
                e.prev = e.cell;
                let d = head - e.cell;
                let step = if rnd(0.0, 1.0) < 0.6 {
                    if d.x.abs() > d.y.abs() {
                        ivec2(d.x.signum(), 0)
                    } else {
                        ivec2(0, d.y.signum())
                    }
                } else {
                    [ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1)][rand::gen_range(0, 4) as usize]
                };
                let n = e.cell + step;
                if Game::inb(n) {
                    e.cell = n;
                }
            }
        }
        self.check_enemy_hits(snd);

        // projectiles
        let mut kills: Vec<usize> = vec![];
        let n_enemies = self.enemies.len();
        let epos: Vec<Vec2> = self.enemies.iter().map(|e| self.enemy_world(e)).collect();
        for b in &mut self.bolts {
            b.pos += b.dir * 16.0 * dt;
            b.life -= dt;
            if b.pos.x < 0.0 || b.pos.x > COLS as f32 || b.pos.z < 0.0 || b.pos.z > ROWS as f32 {
                b.life = 0.0;
            }
            for i in 0..n_enemies {
                if !kills.contains(&i) && (epos[i] - vec2(b.pos.x, b.pos.z)).length() < 0.8 {
                    kills.push(i);
                    b.life = 0.0;
                    break;
                }
            }
        }
        let trail: Vec<Vec3> = self.bolts.iter().map(|b| b.pos).collect();
        for p in trail {
            self.burst(p, 0.78, 1, 0.6, 0.0, 2);
        }
        let dead_bolts: Vec<Vec3> = self.bolts.iter().filter(|b| b.life <= 0.0).map(|b| b.pos).collect();
        for p in dead_bolts {
            self.burst(p, 0.78, 8, 3.0, 2.0, 2);
        }
        self.bolts.retain(|b| b.life > 0.0);
        kills.sort_unstable_by(|a, b| b.cmp(a));
        for i in kills {
            self.kill_enemy(i, snd);
        }
        for z in &mut self.zaps {
            z.age += dt;
        }
        self.zaps.retain(|z| z.age < 0.35);
    }

    fn step_once(&mut self, snd: &Sounds) {
        if !self.queue.is_empty() {
            self.dir = self.queue.remove(0);
        }
        if self.magnet > 0.0 {
            let h = self.snake[0];
            self.mouse = self.pull(self.mouse, h);
            for i in 0..self.pickups.len() {
                if self.pickups[i].kind == Pick::Gem {
                    let c = self.pickups[i].cell;
                    let nc = self.pull(c, h);
                    self.pickups[i].cell = nc;
                    self.pickups[i].prev = nc;
                }
            }
        }
        let old = self.snake.clone();
        let mut head = self.snake[0] + self.dir;
        if self.ghost > 0.0 && !Game::inb(head) {
            let l = ivec2(self.dir.y, -self.dir.x);
            let r = ivec2(-self.dir.y, self.dir.x);
            for d in [l, r] {
                if Game::inb(self.snake[0] + d) {
                    self.dir = d;
                    head = self.snake[0] + d;
                    break;
                }
            }
        }
        let ate = head == self.mouse;
        let pidx = self.pickups.iter().position(|p| p.cell == head);
        let pkind = pidx.map(|i| self.pickups[i].kind);
        let grows = ate || pkind.map_or(false, |k| k.grows()) || self.grow > 0;
        let check_len = if grows { self.snake.len() } else { self.snake.len() - 1 };
        if !Game::inb(head) || (self.ghost <= 0.0 && self.snake[..check_len].contains(&head)) {
            self.die(snd);
            return;
        }
        self.paw_flip = !self.paw_flip;
        let dv = vec2(self.dir.x as f32, self.dir.y as f32);
        let nv = vec2(-dv.y, dv.x);
        let side = if self.paw_flip { 1.0 } else { -1.0 };
        self.paws.push(Paw { pos: cc(old[0]) + nv * side * 0.22, age: 0.0, ang: dv.y.atan2(dv.x) });

        self.snake.insert(0, head);
        if ate || pkind.map_or(false, |k| k.grows()) {
        } else if self.grow > 0 {
            self.grow -= 1;
        } else {
            self.snake.pop();
        }
        let mut prev = old;
        while prev.len() < self.snake.len() {
            let l = *prev.last().unwrap();
            prev.push(l);
        }
        prev.truncate(self.snake.len());
        self.prev = prev;
        let hp = w3(cc(head), 0.5);
        if ate {
            self.on_eat(hp, Eat::Mouse, snd);
        }
        if let Some(i) = pidx {
            let pk = self.pickups.remove(i);
            self.collect(pk.kind, hp, snd);
        }
        self.check_enemy_hits(snd);
    }

    fn update_camera(&mut self, dt: f32) {
        let head = w3(self.last_head, 0.3);
        let (pos, target, up, fov) = if self.state == State::Menu {
            let a = self.t * 0.12;
            (vec3(FCX + a.cos() * 24.0, 12.0, FCZ + a.sin() * 18.0), vec3(FCX, 0.0, FCZ), Vec3::Y, 55f32.to_radians())
        } else {
            match self.cam_mode {
                0 => {
                    let target_yaw = (self.dir.y as f32).atan2(self.dir.x as f32);
                    self.cam_yaw += angdiff(self.cam_yaw, target_yaw) * (1.0 - (-dt * 3.0).exp());
                    let f = vec3(self.cam_yaw.cos(), 0.0, self.cam_yaw.sin());
                    (head - f * 5.2 + vec3(0.0, 4.2, 0.0), head + f * 3.5, Vec3::Y, 64f32.to_radians())
                }
                1 => (vec3(FCX, 19.0, 28.0), vec3(FCX, 0.0, 11.0), Vec3::Y, 58f32.to_radians()),
                _ => (vec3(FCX, 27.0, FCZ + 0.01), vec3(FCX, 0.0, FCZ), vec3(0.0, 0.0, -1.0), 52f32.to_radians()),
            }
        };
        let k = 1.0 - (-dt * if self.cam_mode == 0 && self.state != State::Menu { 8.0 } else { 3.5 }).exp();
        self.cam.pos = self.cam.pos.lerp(pos, k);
        self.cam.target = self.cam.target.lerp(target, k);
        self.cam.up = up;
        self.cam.fovy = lerpf(self.cam.fovy, fov, k);
    }

    fn update(&mut self, dt: f32, snd: &Sounds) {
        self.t += dt;
        self.shake = (self.shake - dt * 1.8).max(0.0);
        self.flash = (self.flash - dt * 2.5).max(0.0);
        self.score_pop = (self.score_pop - dt * 3.0).max(0.0);
        self.border_pulse = (self.border_pulse - dt * 1.6).max(0.0);
        self.chomp = (self.chomp - dt).max(0.0);
        self.aurora = (self.aurora - dt).max(0.0);
        self.cam_note = (self.cam_note - dt).max(0.0);
        self.mouse_age += dt;

        for p in &mut self.particles {
            p.life -= dt;
            p.vel.y -= p.grav * dt;
            p.vel *= 0.3f32.powf(dt);
            p.pos += p.vel * dt;
            if p.pos.y < 0.05 && p.kind != 4 {
                p.pos.y = 0.05;
                p.vel.y = p.vel.y.abs() * 0.3;
            }
        }
        self.particles.retain(|p| p.life > 0.0);
        for r in &mut self.rings {
            r.age += dt;
        }
        self.rings.retain(|r| r.age < r.max);
        for p in &mut self.popups {
            p.age += dt;
            p.pos.y += 0.9 * dt;
        }
        self.popups.retain(|p| p.age < 1.2);
        for p in &mut self.paws {
            p.age += dt;
        }
        self.paws.retain(|p| p.age < 7.0);
        for m in &mut self.motes {
            m.pos += m.vel * dt;
            m.pos.x += (self.t * 0.6 + m.ph).sin() * 0.4 * dt;
            m.pos.y += (self.t * 0.8 + m.ph * 2.0).cos() * 0.25 * dt;
            m.pos.y = m.pos.y.clamp(0.25, 4.5);
            if m.pos.x < -6.0 {
                m.pos.x = COLS as f32 + 6.0;
            }
            if m.pos.x > COLS as f32 + 6.0 {
                m.pos.x = -6.0;
            }
            if m.pos.z < -6.0 {
                m.pos.z = ROWS as f32 + 6.0;
            }
            if m.pos.z > ROWS as f32 + 6.0 {
                m.pos.z = -6.0;
            }
        }

        if is_key_pressed(KeyCode::M) {
            self.music_on = !self.music_on;
            set_sound_volume(&snd.music, if self.music_on { MUSIC_VOL } else { 0.0 });
        }
        if is_key_pressed(KeyCode::C) {
            self.cam_mode = (self.cam_mode + 1) % 3;
            self.cam_note = 1.8;
        }

        match self.state {
            State::Menu => {
                if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                    self.reset();
                    self.state = State::Playing;
                    self.aurora = 2.0;
                    play(&snd.start, 0.8);
                }
            }
            State::Paused => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    self.state = State::Playing;
                }
            }
            State::Playing => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    self.state = State::Paused;
                    return;
                }
                let last = self.queue.last().copied().unwrap_or(self.dir);
                let mut want: Vec<IVec2> = vec![];
                if self.cam_mode == 0 {
                    // chase cam: steer relative to where the cat is facing
                    let left = ivec2(last.y, -last.x);
                    let right = ivec2(-last.y, last.x);
                    if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                        want.push(left);
                    }
                    if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                        want.push(right);
                    }
                } else {
                    let dirs = [
                        ([KeyCode::Up, KeyCode::W], ivec2(0, -1)),
                        ([KeyCode::Down, KeyCode::S], ivec2(0, 1)),
                        ([KeyCode::Left, KeyCode::A], ivec2(-1, 0)),
                        ([KeyCode::Right, KeyCode::D], ivec2(1, 0)),
                    ];
                    for (keys, d) in dirs.iter() {
                        if keys.iter().any(|k| is_key_pressed(*k)) {
                            want.push(*d);
                        }
                    }
                }
                for d in want {
                    let last = self.queue.last().copied().unwrap_or(self.dir);
                    if d != last && d != -last && self.queue.len() < 3 {
                        self.queue.push(d);
                        play(&snd.turn, 0.5);
                    }
                }
                if self.combo_t > 0.0 {
                    self.combo_t -= dt;
                    if self.combo_t <= 0.0 {
                        self.combo = 0;
                    }
                }
                self.zoomies = (self.zoomies - dt).max(0.0);
                self.slow = (self.slow - dt).max(0.0);
                if is_key_pressed(KeyCode::Space) {
                    self.fire(snd);
                }
                self.update_world(dt, snd);
                self.timer += dt;
                while self.timer >= self.cur_step() && self.state == State::Playing {
                    self.timer -= self.cur_step();
                    self.step_once(snd);
                }
                let len = self.snake.len() as f32;
                let cs = self.cur_step();
                for b in &mut self.bulges {
                    *b += dt / cs;
                }
                self.bulges.retain(|b| *b < len + 1.0);
                if self.state == State::Playing && self.particles.len() < 2500 {
                    let vp = self.visual_points();
                    let head = w3(vp[0], 0.6);
                    let tail = w3(*vp.last().unwrap(), 0.3);
                    self.last_head = vp[0];
                    let mg = self.magic();
                    if self.zoomies > 0.0 {
                        self.burst(head, rnd(0.0, 1.0), 2, 1.2, 0.0, 2);
                        if rnd(0.0, 1.0) < 0.5 {
                            self.burst(head, rnd(0.0, 1.0), 1, 1.0, 0.0, 1);
                        }
                        self.burst(tail, rnd(0.0, 1.0), 2, 1.0, 0.0, 0);
                    } else {
                        if rnd(0.0, 1.0) < 0.9 {
                            let kind = if rnd(0.0, 1.0) < 0.5 { 2 } else { 0 };
                            self.burst(tail, mg, 1, 0.8, 0.0, kind);
                        }
                        if rnd(0.0, 1.0) < 0.25 {
                            self.burst(head, 0.12, 1, 0.7, 0.0, 2);
                        }
                    }
                }
            }
            State::Dead => {
                self.pop_t -= dt;
                while self.pop_t <= 0.0 && !self.snake.is_empty() {
                    self.pop_t += 0.045;
                    let seg = self.snake.remove(0);
                    self.prev = self.snake.clone();
                    let p = w3(cc(seg), 0.5);
                    let mg = self.magic();
                    self.burst(p, 0.08, 5, 4.0, 6.0, 3);
                    self.burst(p, 0.12, 5, 5.0, 6.0, 2);
                    self.burst(p, mg, 5, 1.5, 0.0, 4);
                    if self.pop_n % 2 == 0 {
                        play(&snd.pop[self.pop_n / 2 % 3], 0.35);
                    }
                    self.pop_n += 1;
                    if self.snake.is_empty() {
                        play(&snd.over, 0.7);
                        self.aurora = 2.0;
                    }
                }
                if self.snake.is_empty() {
                    self.over_t += dt;
                    if self.over_t > 0.7 && (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter)) {
                        self.reset();
                        self.state = State::Playing;
                        play(&snd.start, 0.8);
                    }
                }
            }
        }
        if self.state == State::Menu {
            self.last_head = vec2(FCX, FCZ);
        }
        self.update_camera(dt);
    }

    // ---------- drawing ----------
    fn menu_points(&self) -> Vec<Vec2> {
        (0..34)
            .map(|i| {
                let tt = self.t * 0.8 - i as f32 * 0.15;
                vec2(FCX + (tt * 0.7).cos() * 10.5, FCZ + (tt * 1.1).sin() * 7.0)
            })
            .collect()
    }

    fn draw(&self, g: &Gfx) {
        let t = self.t;
        let theme = self.theme();
        let mg = self.magic();
        let mut cam = self.cam;
        if self.shake > 0.0 {
            cam.pos += vec3(rnd(-1.0, 1.0), rnd(-1.0, 1.0), rnd(-1.0, 1.0)) * self.shake.min(1.0) * 0.15;
        }
        clear_background(col(theme, 0.5, 0.025, 1.0));
        cam.apply();

        let pts: Vec<Vec2> = if self.state == State::Menu { self.menu_points() } else { self.visual_points() };
        let head2 = pts.first().copied().unwrap_or(self.last_head);
        let head3 = w3(head2, 0.0);
        let mgc = col(mg, 0.85, 0.6, 1.0);
        let light = Light { cam_pos: cam.pos, point_pos: head3 + vec3(0.0, 1.6, 0.0), point_col: c3(mgc), magic_col: c3(mgc) };

        // ---- pass A: lit world ----
        g.use_lit(&light);
        g.plain_quad(vec3(FCX, -0.03, FCZ), 120.0, col(theme, 0.4, 0.035, 1.0));
        g.floor_quad(COLS as f32, ROWS as f32, col(theme, 0.38, 0.62, 1.0));
        let wall = col(theme, 0.3, 0.22, 1.0);
        let (cw, rw) = (COLS as f32, ROWS as f32);
        g.cuboid(vec3(cw / 2.0, 0.45, -0.5), vec3(cw + 2.0, 0.9, 1.0), wall);
        g.cuboid(vec3(cw / 2.0, 0.45, rw + 0.5), vec3(cw + 2.0, 0.9, 1.0), wall);
        g.cuboid(vec3(-0.5, 0.45, rw / 2.0), vec3(1.0, 0.9, rw), wall);
        g.cuboid(vec3(cw + 0.5, 0.45, rw / 2.0), vec3(1.0, 0.9, rw), wall);
        let pillars = [vec2(-0.6, -0.6), vec2(cw + 0.6, -0.6), vec2(-0.6, rw + 0.6), vec2(cw + 0.6, rw + 0.6)];
        for p in pillars {
            g.cylinder(vec3(p.x, 0.0, p.y), 0.55, 2.3, wall);
            g.cylinder(vec3(p.x, 2.3, p.y), 0.7, 0.25, col(theme, 0.3, 0.3, 1.0));
            g.crystal(vec3(p.x, 3.4 + (t * 1.5 + p.x).sin() * 0.15, p.y), 0.32, t * 0.8, col(mg, 0.8, 0.6, 1.0));
        }

        // ---- pass B: soft shadows ----
        g.use_soft();
        let shadow = Color::new(0.0, 0.0, 0.02, 0.4);
        for (i, p) in pts.iter().enumerate() {
            if i % 2 == 0 {
                g.decal(&g.glow, w3(*p, 0.02), 0.75, 0.0, shadow);
            }
        }
        if self.state != State::Menu {
            g.decal(&g.glow, w3(cc(self.mouse), 0.02), 0.5, 0.0, shadow);
            for p in &self.pickups {
                g.decal(&g.glow, w3(pickup_pos(p), 0.02), 0.5, 0.0, shadow);
            }
            for e in &self.enemies {
                g.decal(&g.glow, w3(self.enemy_world(e), 0.02), 0.6, 0.0, shadow);
            }
        }

        // ---- pass C: lit objects ----
        g.use_lit(&light);
        if self.state != State::Menu {
            let mc = cc(self.mouse);
            let away = mc - head2;
            let fear = ((6.0 - away.length()) / 6.0).clamp(0.0, 1.0);
            draw_mouse(g, mc, t, self.mouse_age, away, fear, false);
            for p in &self.pickups {
                draw_pickup(g, p, t, pickup_pos(p), head2);
            }
            for e in &self.enemies {
                let ep = self.enemy_world(e);
                let sp = ease_out_back((e.age / 0.8).min(1.0));
                draw_enemy(g, ep, t, sp, head2);
            }
        }
        let look = if self.state == State::Menu { vec2(FCX, FCZ) } else { cc(self.mouse) };
        let mood = if self.state == State::Dead {
            2
        } else if self.ghost > 0.0 {
            3
        } else if self.zoomies > 0.0 {
            1
        } else {
            0
        };
        let blink = self.invuln > 0.0 && ((t * 14.0) as i32) % 2 == 0;
        let cat_alpha = if blink {
            0.35
        } else if mood == 3 {
            0.6
        } else {
            1.0
        };
        let cat = CatInfo { head: head2, dir3: Vec3::X, hr: 0.58, fwd: Vec3::X, right: Vec3::Z, hpos: Vec3::ZERO, eyes: [Vec3::ZERO; 2], gem: Vec3::ZERO, tail: Vec3::ZERO, bell: Vec3::ZERO, body: vec![], valid: false };
        let cat = draw_cat_lit(g, &pts, t, mood, &self.bulges, look, self.chomp / 0.35, mg, cat, cat_alpha);

        // ---- pass D: unlit lines (whiskers) ----
        g.use_plain();
        if cat.valid && mood != 2 {
            for s in [-1.0f32, 1.0] {
                let base = cat.hpos + cat.fwd * cat.hr * 0.85 + cat.right * s * cat.hr * 0.28 - Vec3::Y * cat.hr * 0.12;
                for k in 0..3 {
                    let a = (k as f32 - 1.0) * 0.35 + (t * 3.0 + k as f32).sin() * 0.04;
                    let d = (cat.right * s * a.cos() + cat.fwd * 0.25 + Vec3::Y * (a * 0.8)).normalize();
                    draw_line_3d(base, base + d * cat.hr * 1.4, Color::new(1.0, 1.0, 1.0, 0.9));
                }
            }
        }

        // ---- pass E: additive magic ----
        g.use_add();
        // sky: moon, stars, aurora
        g.sprite(&g.glow, &cam, vec3(FCX - 6.0, 16.0, -40.0), 26.0, 26.0, col(0.6, 0.5, 0.85, 0.30));
        for i in 0..110 {
            let a = hash(i, 11) * TAU;
            let e = 0.15 + hash(i, 12) * 1.2;
            let p = vec3(FCX + a.cos() * e.cos() * 80.0, 8.0 + e.sin() * 60.0, FCZ + a.sin() * e.cos() * 80.0 - 20.0);
            let tw = ((t * 2.0 + hash(i, 13) * 20.0).sin() * 0.5 + 0.5).powi(2);
            g.sprite(&g.star, &cam, p, 1.3, 1.3, Color::new(1.0, 1.0, 1.0, 0.25 + 0.7 * tw));
        }
        let ak = 0.5 + (self.aurora / 1.0).min(1.5) * 1.2;
        for i in 0..44 {
            let x = -14.0 + i as f32 * 1.5;
            let h = 7.0 + (x * 0.2 + t * 0.7).sin() * 2.5 + (x * 0.5 - t).sin();
            let hue = 0.35 + i as f32 / 44.0 * 0.45 + t * 0.02;
            g.beam(&g.glow, &cam, vec3(x, 1.0 + (x * 0.15 + t * 0.5).sin(), -13.0 + (x * 0.3 + t * 0.4).sin() * 1.5), 3.2, h, col(hue, 0.9, 0.55, 0.10 * ak));
        }
        // floor magic
        let center = vec3(FCX, 0.03, FCZ);
        let near = 1.0 - ((head2 - vec2(FCX, FCZ)).length() / 12.0).min(1.0);
        let a = 0.14 + 0.18 * near + 0.45 * self.border_pulse;
        g.decal(&g.rune, center, 9.2, t * 0.12, col(mg, 0.8, 0.62, a));
        g.decal(&g.rune, center + vec3(0.0, 0.002, 0.0), 5.2, -t * 0.2, col(mg, 0.8, 0.68, a * 0.9));
        g.decal(&g.glow, center + vec3(0.0, 0.004, 0.0), 11.0, 0.0, col(mg, 0.8, 0.5, 0.05 + 0.08 * self.border_pulse));
        g.decal(&g.glow, head3 + vec3(0.0, 0.02, 0.0), 3.6, 0.0, col(mg, 0.7, 0.6, 0.22));
        for k in 0..7 {
            let kf = k as f32;
            let p = vec3(COLS as f32 * (0.5 + 0.5 * (t * 0.05 + kf * 1.7).sin()), 0.5, ROWS as f32 * (0.5 + 0.5 * (t * 0.04 + kf * 2.3).cos()));
            g.decal(&g.glow, p, 4.5 + kf * 0.8, 0.0, col(mg + kf * 0.02, 0.7, 0.5, 0.05));
        }
        for cy in 0..ROWS {
            for cx in 0..COLS {
                let h = hash(cx * 7 + 3, cy * 13 + 1);
                if h > 0.91 {
                    let p = cc(ivec2(cx, cy));
                    let d = (p - head2).length();
                    let b = 0.15 + 0.12 * (t * 1.5 + h * 40.0).sin() + 0.9 / (1.0 + d * d * 0.12);
                    g.decal(&g.glow, w3(p, 0.025), 0.9, 0.0, col(mg, 0.8, 0.6, (b * 0.35).min(0.7)));
                }
            }
        }
        // glowing wall studs
        let nstud = 2 * (COLS + ROWS);
        for k in 0..nstud {
            let f = k as f32;
            let (x, z) = if k < COLS {
                (f + 0.5, 0.0)
            } else if k < COLS + ROWS {
                (cw, (f - COLS as f32) + 0.5)
            } else if k < 2 * COLS + ROWS {
                (cw - (f - (COLS + ROWS) as f32) - 0.5, rw)
            } else {
                (0.0, rw - (f - (2 * COLS + ROWS) as f32) - 0.5)
            };
            let w = (t * 1.2 + f * 0.4).sin() * 0.5 + 0.5;
            g.sprite(&g.star, &cam, vec3(x, 0.95, z), 0.45, 0.45, col(mg, 0.8, 0.7, (0.25 + 0.5 * w) * (0.6 + self.border_pulse)));
        }
        for p in pillars {
            g.sprite(&g.glow, &cam, vec3(p.x, 3.4, p.y), 3.5, 3.5, col(mg, 0.8, 0.6, 0.55));
            g.sprite(&g.star, &cam, vec3(p.x, 3.4, p.y), 1.6, 1.6, Color::new(1.0, 1.0, 1.0, 0.6 + 0.3 * (t * 3.0 + p.x).sin()));
        }
        for p in &self.paws {
            let k = (1.0 - p.age / 7.0).clamp(0.0, 1.0);
            g.decal(&g.paw, w3(p.pos, 0.026), 0.2, p.ang + PI / 2.0, col(mg, 0.7, 0.7, k * 0.6));
            g.decal(&g.glow, w3(p.pos, 0.022), 0.5, 0.0, col(mg, 0.8, 0.6, k * 0.2));
        }
        for m in &self.motes {
            let a = (0.5 + 0.5 * (t * 2.2 + m.ph).sin()).powi(2);
            let hue = if m.ph > PI { 0.13 } else { mg };
            g.sprite(&g.glow, &cam, m.pos, m.size * 0.7, m.size * 0.7, col(hue, 0.8, 0.65, a * 0.7));
            g.sprite(&g.star, &cam, m.pos, m.size * 0.22, m.size * 0.22, Color::new(1.0, 1.0, 1.0, a));
        }
        if self.state != State::Menu {
            let mc = cc(self.mouse);
            let pop = ease_out_back((self.mouse_age * 2.5).min(1.0));
            g.decal(&g.rune, w3(mc, 0.03), 0.95 * pop, t * 0.8, col(mg, 0.8, 0.7, 0.55));
            g.sprite(&g.glow, &cam, w3(mc, 0.35), 1.9, 1.9, col(mg, 0.8, 0.65, 0.28));
            g.beam(&g.glow, &cam, w3(mc, 0.0), 1.0, 7.0, col(mg, 0.7, 0.7, 0.10 + 0.04 * (t * 3.0).sin()));
            for k in 0..3 {
                let a = t * 2.4 + k as f32 * TAU / 3.0;
                let sp = w3(mc, 0.45) + vec3(a.cos() * 0.6, (a * 1.3).sin() * 0.15, a.sin() * 0.6);
                g.sprite(&g.glow, &cam, sp, 0.35, 0.35, col(0.13, 0.8, 0.7, 0.8));
                g.sprite(&g.star, &cam, sp, 0.18, 0.18, Color::new(1.0, 1.0, 1.0, 0.9));
            }
        }
        for p in &self.pickups {
            let hue = p.kind.hue();
            let pp = pickup_pos(p);
            let pop = ease_out_back((p.age * 2.5).min(1.0));
            let fade = (p.left / 2.0).clamp(0.0, 1.0);
            let blinkp = if p.left < 3.0 { 0.5 + 0.5 * (t * 12.0).sin() } else { 1.0 };
            let k = fade * blinkp;
            let small = p.kind == Pick::Gem;
            g.decal(&g.rune, w3(pp, 0.03), if small { 0.6 } else { 0.95 } * pop, -t * 0.7, col(hue, 0.8, 0.7, 0.55 * k));
            g.sprite(&g.glow, &cam, w3(pp, 0.6), if small { 1.2 } else { 2.4 }, if small { 1.2 } else { 2.4 }, col(hue, 0.8, 0.65, 0.3 * k));
            if !small {
                g.beam(&g.glow, &cam, w3(pp, 0.0), 1.0, 7.0, col(hue, 0.7, 0.7, 0.10 * k));
            }
            if !matches!(p.kind, Pick::Fish | Pick::Yarn | Pick::Golden | Pick::Gem) {
                for j in 0..3 {
                    let a = t * 2.0 + j as f32 * TAU / 3.0;
                    let sp = w3(pp, 1.0) + vec3(a.cos() * 0.55, (a * 1.4).sin() * 0.15, a.sin() * 0.55);
                    g.sprite(&g.star, &cam, sp, 0.3, 0.3, col(hue, 0.5, 0.85, 0.9 * k));
                }
            }
            let life = (p.left / p.kind.life()).clamp(0.0, 1.0);
            let nd = 24;
            for j in 0..(nd as f32 * life) as i32 {
                let a = -PI / 2.0 + j as f32 / nd as f32 * TAU;
                g.sprite(&g.glow, &cam, w3(pp, 0.1) + vec3(a.cos() * 1.1, 0.0, a.sin() * 1.1), 0.24, 0.24, col(hue, 0.9, 0.7, 0.8 * k));
            }
        }
        for e in &self.enemies {
            let ep = self.enemy_world(e);
            let sp = ease_out_back((e.age / 0.8).min(1.0));
            let ey = 0.65 + 0.12 * (t * 2.0 + ep.x).sin();
            let toward = (head2 - ep).try_normalize().unwrap_or(vec2(1.0, 0.0));
            let fw = vec3(toward.x, 0.0, toward.y);
            let rt = fw.cross(Vec3::Y).normalize_or_zero();
            g.sprite(&g.glow, &cam, w3(ep, ey), 1.8 * sp, 1.8 * sp, col(0.0, 0.8, 0.4, 0.28));
            for sd in [-1.0f32, 1.0] {
                let epos = w3(ep, ey + 0.05) + fw * 0.26 * sp + rt * sd * 0.12 * sp;
                g.sprite(&g.glow, &cam, epos, 0.34 * sp, 0.34 * sp, col(0.0, 1.0, 0.55, 0.95));
                g.sprite(&g.star, &cam, epos, 0.16 * sp, 0.16 * sp, Color::new(1.0, 0.9, 0.9, 0.9));
            }
            if e.age < 0.8 {
                g.decal(&g.rune, w3(ep, 0.03), 1.2, t * 2.0, col(0.78, 0.9, 0.6, 1.0 - e.age / 0.8));
            }
        }
        for b in &self.bolts {
            g.sprite(&g.glow, &cam, b.pos, 1.4, 1.4, col(0.78, 0.9, 0.65, 0.8));
            g.sprite(&g.glow, &cam, b.pos, 0.7, 0.7, col(0.78, 0.4, 0.95, 1.0));
            g.sprite(&g.star, &cam, b.pos, 0.9, 0.9, Color::new(1.0, 1.0, 1.0, 0.95));
        }
        for z in &self.zaps {
            let k = (1.0 - z.age / 0.35).clamp(0.0, 1.0);
            for w in z.pts.windows(2) {
                let (a, b) = (w[0], w[1]);
                let steps = 6;
                for j in 0..steps {
                    let p = a.lerp(b, j as f32 / steps as f32);
                    g.sprite(&g.glow, &cam, p, 0.7, 0.7, col(0.16, 0.8, 0.7, 0.55 * k));
                    g.sprite(&g.star, &cam, p, 0.3, 0.3, Color::new(1.0, 1.0, 0.9, k));
                }
                draw_line_3d(a, b, Color::new(1.0, 1.0, 0.85, k));
            }
        }
        // boost effects around the cat
        let hbase = w3(head2, 0.0);
        if self.magnet > 0.0 {
            for j in 0..3 {
                let ph = (t * 0.9 + j as f32 / 3.0).fract();
                g.decal(&g.ring, hbase + vec3(0.0, 0.04, 0.0), 4.5 * (1.0 - ph), 0.0, col(0.88, 0.8, 0.65, 0.6 * ph));
            }
        }
        if self.double > 0.0 {
            g.sprite(&g.glow, &cam, hbase + vec3(0.0, 0.8, 0.0), 4.0, 4.0, col(0.13, 0.9, 0.6, 0.18 + 0.08 * (t * 6.0).sin()));
            for j in 0..4 {
                let a = t * 1.6 + j as f32 * PI / 2.0;
                g.sprite(&g.star, &cam, hbase + vec3(a.cos() * 1.0, 1.1 + (a * 2.0).sin() * 0.2, a.sin() * 1.0), 0.4, 0.4, col(0.13, 0.7, 0.8, 0.9));
            }
        }
        if self.shield > 0.0 {
            let k = if self.shield < 2.0 { 0.5 + 0.5 * (t * 14.0).sin() } else { 1.0 };
            g.decal(&g.rune, hbase + vec3(0.0, 0.04, 0.0), 1.6, t * 1.5, col(0.52, 0.8, 0.7, 0.7 * k));
            g.sprite(&g.glow, &cam, hbase + vec3(0.0, 0.8, 0.0), 3.6, 3.6, col(0.52, 0.8, 0.6, 0.16 * k));
        }
        if self.ghost > 0.0 {
            g.sprite(&g.glow, &cam, hbase + vec3(0.0, 0.7, 0.0), 4.5, 4.5, col(0.6, 0.6, 0.8, 0.14));
        }
        if cat.valid && mood != 2 {
            draw_cat_glow(g, &cam, &cat, t, mood, mg);
        }
        for r in &self.rings {
            let k = r.age / r.max;
            let e = 1.0 - (1.0 - k).powi(3);
            let a = (1.0 - k).clamp(0.0, 1.0);
            match r.kind {
                1 => {
                    g.decal(&g.rune, r.pos, r.r * e, r.age * 2.0, with_a(r.color, a * 0.95));
                    g.decal(&g.glow, r.pos + vec3(0.0, 0.003, 0.0), r.r * e * 1.15, 0.0, with_a(r.color, a * 0.2));
                }
                2 => {
                    for k2 in 0..12 {
                        let ang = k2 as f32 * TAU / 12.0 + r.age;
                        let p = r.pos + vec3(ang.cos(), 0.0, ang.sin()) * r.r * e * 0.8;
                        g.beam(&g.glow, &cam, vec3(p.x, 0.0, p.z), 0.35, 1.8 * a + 0.3, with_a(r.color, a * 0.7));
                    }
                }
                _ => g.decal(&g.ring, r.pos, r.r * e, 0.0, with_a(r.color, a * 0.9)),
            }
        }
        for p in &self.particles {
            let a = (p.life / p.max).clamp(0.0, 1.0);
            let s = p.size * (0.4 + 0.6 * a);
            match p.kind {
                0 => {
                    g.sprite(&g.glow, &cam, p.pos, s * 6.0, s * 6.0, with_a(p.color, a * 0.6));
                    g.sprite(&g.star, &cam, p.pos, s * 2.0, s * 2.0, with_a(WHITE, a));
                }
                1 => g.sprite(&g.glow, &cam, p.pos, s * 3.0, s * 3.0, with_a(p.color, a * 0.3)),
                2 => {
                    g.sprite(&g.glow, &cam, p.pos, s * 3.0, s * 3.0, with_a(p.color, a * 0.45));
                    g.sprite(&g.star, &cam, p.pos, s * 2.4, s * 2.4, with_a(p.color, a));
                    g.sprite(&g.star, &cam, p.pos, s * 1.0, s * 1.0, with_a(WHITE, a));
                }
                3 => g.sprite(&g.glow, &cam, p.pos, s * 3.0, s * 3.0, with_a(p.color, a * 0.15)),
                _ => {
                    let w = (a * (1.0 - a) * 4.0).min(1.0);
                    g.sprite(&g.glow, &cam, p.pos, s * 5.0, s * 5.0, with_a(p.color, w * 0.55));
                    g.sprite(&g.star, &cam, p.pos, s * 1.6, s * 1.6, with_a(WHITE, w));
                }
            }
        }
        // hearts and fur puffs: alpha blended
        g.use_soft();
        if self.shield > 0.0 && self.state != State::Menu {
            let k = if self.shield < 2.0 { 0.5 + 0.5 * (t * 14.0).sin() } else { 1.0 };
            g.ball(w3(head2, 0.75), 1.2 + 0.03 * (t * 5.0).sin(), col(0.52, 0.7, 0.65, 0.12 * k));
        }
        for p in &self.particles {
            let a = (p.life / p.max).clamp(0.0, 1.0);
            let s = p.size * (0.4 + 0.6 * a);
            match p.kind {
                1 => g.sprite(&g.heart, &cam, p.pos, s * 1.8, s * 1.8, with_a(p.color, a)),
                3 => g.sprite(&g.glow, &cam, p.pos, s * 2.2, s * 2.2, with_a(p.color, a * 0.6)),
                _ => {}
            }
        }
        g.use_plain();

        // ---- 2D overlay ----
        set_default_camera();
        for p in &self.pickups {
            if p.kind == Pick::Gem {
                continue;
            }
            if let Some(sp) = cam.project(w3(pickup_pos(p), 2.0)) {
                let a = (p.left / 2.0).clamp(0.0, 1.0);
                text_c(p.kind.label(), sp.x + 1.0, sp.y + 1.0, 20.0, Color::new(0.0, 0.0, 0.0, 0.7 * a));
                text_c(p.kind.label(), sp.x, sp.y, 20.0, col(p.kind.hue(), 0.8, 0.8, a));
            }
        }
        for p in &self.popups {
            if let Some(sp) = cam.project(p.pos) {
                let k = p.age / 1.2;
                let s = p.size * (1.0 + 0.4 * (1.0 - (k * 6.0).min(1.0)));
                let a = (1.0 - k).clamp(0.0, 1.0);
                text_c(&p.text, sp.x + 2.0, sp.y + 2.0, s, Color::new(0.0, 0.0, 0.0, a * 0.6));
                text_c(&p.text, sp.x, sp.y, s, with_a(p.color, a));
            }
        }
        g.use_add();
        if self.slow > 0.0 {
            draw_rectangle(0.0, 0.0, SW, SH, Color::new(0.35, 0.45, 0.7, 0.05 * self.slow.min(1.0)));
        }
        if self.flash > 0.0 {
            draw_rectangle(0.0, 0.0, SW, SH, Color::new(1.0, 1.0, 1.0, self.flash * 0.4));
        }
        if self.hurt_flash > 0.0 {
            draw_rectangle(0.0, 0.0, SW, SH, Color::new(1.0, 0.1, 0.1, self.hurt_flash * 0.4));
        }
        g.use_plain();
        for i in 0..16 {
            let a = (1.0 - i as f32 / 16.0).powi(2) * 0.5;
            let inset = i as f32 * 8.0;
            draw_rectangle_lines(inset, inset, SW - inset * 2.0, SH - inset * 2.0, 9.0, Color::new(0.0, 0.0, 0.02, a));
        }
        self.draw_hud(g);
        self.draw_overlays(g);
    }

    fn draw_hud(&self, g: &Gfx) {
        let mg = self.magic();
        let th = self.theme();
        for i in 0..8 {
            let f = i as f32 / 8.0;
            draw_rectangle(0.0, i as f32 * (HUD / 8.0), SW, HUD / 8.0 + 1.0, col(th, 0.5, 0.05 + 0.04 * f, 0.92));
        }
        for i in 0..50 {
            let x = hash(i, 1) * SW;
            let y = hash(i, 2) * (HUD - 8.0);
            let tw = ((self.t * 2.0 + hash(i, 3) * 10.0).sin() * 0.5 + 0.5).powi(2);
            draw_circle(x, y, 0.8 + hash(i, 4) * 1.2, Color::new(1.0, 1.0, 1.0, 0.15 + 0.6 * tw));
        }
        g.use_add();
        glow2(g, 170.0, 32.0, 140.0, col(mg, 0.8, 0.55, 0.22));
        glow2(g, 30.0, 32.0, 36.0, col(0.1, 0.9, 0.6, 0.35));
        draw_rectangle(0.0, HUD - 3.0, SW, 3.0, col(mg, 0.9, 0.5, 0.6 + 0.3 * (self.t * 2.0).sin()));
        g.use_plain();
        draw_rectangle(0.0, HUD - 3.0, SW, 1.0, col(mg, 0.8, 0.6, 1.0));
        for (i, ch) in "LONG CAT 3D".chars().enumerate() {
            let x = 52.0 + i as f32 * 25.0;
            let y = 44.0 + (self.t * 3.0 - i as f32 * 0.5).sin() * 3.0;
            draw_text(&ch.to_string(), x + 2.0, y + 2.0, 42.0, Color::new(0.0, 0.0, 0.0, 0.6));
            let sh = (self.t * 2.0 - i as f32 * 0.4).sin() * 0.5 + 0.5;
            draw_text(&ch.to_string(), x, y, 42.0, col(0.1 + 0.05 * sh, 0.9 - 0.3 * sh, 0.6 + 0.2 * sh, 1.0));
        }
        draw_paw_icon(30.0, 32.0, 11.0 + (self.t * 4.0).sin() * 0.8, col(0.1, 0.95, 0.65, 1.0));
        let lab = col(mg, 0.5, 0.75, 1.0);
        let x0 = 430.0;
        draw_text("SCORE", x0, 24.0, 18.0, lab);
        draw_text(&format!("{}", self.score), x0, 54.0, 34.0 + self.score_pop * 12.0, WHITE);
        draw_text("LEVEL", x0 + 150.0, 24.0, 18.0, lab);
        draw_text(&format!("{}", self.level), x0 + 150.0, 54.0, 34.0, col(0.14, 0.9, 0.7, 1.0));
        draw_text("BEST", x0 + 250.0, 24.0, 18.0, lab);
        draw_text(&format!("{}", self.high.max(self.score)), x0 + 250.0, 54.0, 34.0, col(mg + 0.1, 0.7, 0.78, 1.0));
        let cx = SW - 190.0;
        if self.combo > 1 && self.state == State::Playing {
            let w = 140.0 * (self.combo_t / 3.0).clamp(0.0, 1.0);
            draw_text(&format!("COMBO x{}", self.combo.min(8)), cx, 26.0, 22.0, col(0.14, 0.95, 0.65, 1.0));
            draw_rectangle(cx, 36.0, 140.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.4));
            draw_rectangle(cx, 36.0, w, 8.0, col(0.14 - 0.1 * (1.0 - w / 140.0), 0.95, 0.55, 1.0));
        }
        if self.zoomies > 0.0 {
            draw_text("ZOOMIES!", cx, 58.0, 16.0, col(self.t * 1.5, 0.9, 0.7, 1.0));
        } else if self.slow > 0.0 {
            draw_text("time slows...", cx, 58.0, 16.0, col(0.6, 0.6, 0.8, 1.0));
        }
        if self.state != State::Menu {
            // weapon panel
            let (wx, wy) = (20.0, SH - 66.0);
            draw_rectangle(wx, wy, 320.0, 50.0, Color::new(0.0, 0.0, 0.06, 0.6));
            draw_rectangle_lines(wx, wy, 320.0, 50.0, 2.0, col(mg, 0.7, 0.6, 0.7));
            match self.weapon {
                Some((w, a)) => {
                    g.use_add();
                    glow2(g, wx + 26.0, wy + 25.0, 30.0, col(w.hue(), 0.9, 0.6, 0.7));
                    g.use_plain();
                    draw_circle(wx + 26.0, wy + 25.0, 9.0, col(w.hue(), 0.9, 0.7, 1.0));
                    draw_text(w.name(), wx + 56.0, wy + 22.0, 22.0, col(w.hue(), 0.8, 0.8, 1.0));
                    for i in 0..a.min(16) {
                        draw_rectangle(wx + 56.0 + i as f32 * 14.0, wy + 30.0, 10.0, 8.0, col(w.hue(), 0.9, 0.65, 1.0));
                    }
                    draw_text(&format!("x{}", a), wx + 56.0 + a.min(16) as f32 * 14.0 + 4.0, wy + 40.0, 18.0, WHITE);
                    draw_text("SPACE", wx + 262.0, wy + 22.0, 16.0, Color::new(1.0, 1.0, 1.0, 0.5 + 0.3 * (self.t * 5.0).sin()));
                }
                None => {
                    draw_text("no weapon: grab a glowing orb", wx + 14.0, wy + 31.0, 18.0, Color::new(1.0, 1.0, 1.0, 0.45));
                }
            }
            // active boosts
            let boosts = [
                (self.shield, 10.0, "SHIELD", Pick::Shield.hue()),
                (self.magnet, 10.0, "MAGNET", Pick::Magnet.hue()),
                (self.ghost, 8.0, "GHOST PAWS", Pick::Ghost.hue()),
                (self.double, 12.0, "DOUBLE SCORE", Pick::Double.hue()),
            ];
            let mut by = SH - 30.0;
            for (left, total, name, hue) in boosts {
                if left > 0.0 {
                    let bx = SW - 250.0;
                    draw_rectangle(bx, by, 230.0, 22.0, Color::new(0.0, 0.0, 0.06, 0.55));
                    draw_rectangle(bx, by, 230.0 * (left / total).clamp(0.0, 1.0), 22.0, col(hue, 0.8, 0.45, 0.8));
                    draw_text(&format!("{}  {:.0}s", name, left.ceil()), bx + 8.0, by + 17.0, 18.0, WHITE);
                    by -= 28.0;
                }
            }
            text_c(
                &format!("C: camera ({})", CAM_NAMES[self.cam_mode]),
                SW / 2.0,
                SH - 14.0,
                18.0,
                Color::new(1.0, 1.0, 1.0, 0.35 + 0.5 * (self.cam_note / 1.8)),
            );
            if self.cam_mode == 0 {
                text_c("chase cam: LEFT / RIGHT turn the cat", SW / 2.0, SH - 34.0, 18.0, Color::new(1.0, 1.0, 1.0, 0.35));
            }
        }
    }

    fn draw_overlays(&self, g: &Gfx) {
        let cx = SW / 2.0;
        let cy = SH / 2.0 + HUD / 2.0;
        let mg = self.magic();
        match self.state {
            State::Menu => {
                draw_rectangle(0.0, HUD, SW, SH, Color::new(0.0, 0.0, 0.05, 0.35));
                g.use_add();
                glow2(g, cx, cy - 90.0, 420.0, col(mg, 0.8, 0.5, 0.2));
                g.use_plain();
                let title = "LONG CAT 3D";
                let size = 120.0;
                let mut total = 0.0;
                for ch in title.chars() {
                    total += measure_text(&ch.to_string(), None, size as u16, 1.0).width.max(size * 0.3);
                }
                let mut x = cx - total / 2.0;
                for (i, ch) in title.chars().enumerate() {
                    let s = ch.to_string();
                    let w = measure_text(&s, None, size as u16, 1.0).width.max(size * 0.3);
                    let y = cy - 70.0 + (self.t * 3.0 - i as f32 * 0.45).sin() * 12.0;
                    draw_text(&s, x + 5.0, y + 6.0, size, Color::new(0.0, 0.0, 0.0, 0.7));
                    let sh = (self.t * 1.5 - i as f32 * 0.35).sin() * 0.5 + 0.5;
                    draw_text(&s, x, y, size, col(0.09 + 0.07 * sh, 0.95 - 0.25 * sh, 0.58 + 0.15 * sh, 1.0));
                    x += w;
                }
                text_c("~ an enchanted midnight tale, now in three dimensions ~", cx, cy - 15.0, 28.0, col(mg, 0.6, 0.85, 1.0));
                let a = 0.55 + 0.45 * (self.t * 4.0).sin();
                text_c("PRESS SPACE TO START", cx, cy + 55.0, 36.0, Color::new(1.0, 1.0, 1.0, a));
                text_c("Arrows / WASD: steer    SPACE: fire weapon    C: camera    P: pause    M: music", cx, cy + 105.0, 22.0, Color::new(1.0, 1.0, 1.0, 0.65));
                text_c(
                    "Catch mice  |  grab boosts, weapons and prize chests  |  blast the gloom wisps!",
                    cx,
                    cy + 135.0,
                    20.0,
                    col(mg, 0.6, 0.8, 0.9),
                );
            }
            State::Paused => {
                draw_rectangle(0.0, HUD, SW, SH, Color::new(0.0, 0.0, 0.05, 0.6));
                text_c("TIME STOPS", cx, cy, 80.0, WHITE);
                text_c("press P to resume the spell", cx, cy + 45.0, 26.0, Color::new(1.0, 1.0, 1.0, 0.7));
            }
            State::Dead => {
                if self.snake.is_empty() {
                    let k = (self.over_t / 0.6).clamp(0.0, 1.0);
                    draw_rectangle(0.0, HUD, SW, SH, Color::new(0.0, 0.0, 0.05, 0.6 * k));
                    let title = "SPELL BROKEN!";
                    let size = 88.0;
                    let mut total = 0.0;
                    for ch in title.chars() {
                        total += measure_text(&ch.to_string(), None, size as u16, 1.0).width.max(size * 0.3);
                    }
                    let mut x = cx - total / 2.0;
                    for (i, ch) in title.chars().enumerate() {
                        let s = ch.to_string();
                        let w = measure_text(&s, None, size as u16, 1.0).width.max(size * 0.3);
                        let y = cy - 40.0 + (self.t * 4.0 + i as f32 * 0.6).sin() * 6.0 - (1.0 - k) * 60.0;
                        draw_text(&s, x + 3.0, y + 4.0, size, Color::new(0.0, 0.0, 0.0, 0.7 * k));
                        draw_text(&s, x, y, size, col(mg + 0.1 * (self.t + i as f32 * 0.3).sin(), 0.8, 0.65, k));
                        x += w;
                    }
                    text_c(&format!("SCORE  {}", self.score), cx, cy + 25.0, 40.0, with_a(WHITE, k));
                    if self.new_high {
                        text_c("NEW HIGH SCORE!", cx, cy + 70.0, 34.0, col(self.t * 2.0, 0.9, 0.72, k));
                    } else {
                        text_c(&format!("BEST  {}", self.high), cx, cy + 70.0, 28.0, with_a(Color::new(0.85, 0.8, 0.9, 1.0), k));
                    }
                    if self.over_t > 0.7 {
                        let a = 0.55 + 0.45 * (self.t * 4.0).sin();
                        text_c("PRESS SPACE TO CAST AGAIN", cx, cy + 125.0, 28.0, Color::new(1.0, 1.0, 1.0, a));
                    }
                }
            }
            State::Playing => {}
        }
    }
}

// ---------- food ----------
fn basis(dir: Vec3) -> [Vec3; 3] {
    let fwd = dir.normalize_or_zero();
    let right = fwd.cross(Vec3::Y).normalize_or_zero();
    [right, Vec3::Y, fwd]
}

fn draw_mouse(g: &Gfx, p: Vec2, t: f32, age: f32, away: Vec2, fear: f32, gold: bool) {
    let pop = ease_out_back((age * 2.5).min(1.0));
    let r = 0.3 * pop;
    let jit = vec2(rnd(-1.0, 1.0), rnd(-1.0, 1.0)) * fear * 0.04;
    let hop = (t * 6.0 + p.x * 0.7).sin().max(0.0) * 0.12 * (0.4 + fear);
    let dir = if away.length() > 0.01 { vec3(away.x, 0.0, away.y).normalize() } else { Vec3::X };
    let b = basis(dir);
    let (right, fwd) = (b[0], b[2]);
    let c = w3(p + jit, r * 0.9 + hop);
    let grey = if gold { col(0.13, 0.95, 0.55, 1.0) } else { col(0.08, 0.1, 0.62, 1.0) };
    let pink = if gold { col(0.1, 0.9, 0.8, 1.0) } else { col(0.97, 0.55, 0.78, 1.0) };
    g.ell(c - fwd * r * 0.1, b, vec3(r * 0.85, r * 0.8, r * 1.25), grey);
    let hc = c + fwd * r * 1.1 + Vec3::Y * r * 0.05;
    g.ell(hc, b, vec3(r * 0.6, r * 0.55, r * 0.7), grey);
    for s in [-1.0f32, 1.0] {
        g.ell(hc + Vec3::Y * r * 0.55 - fwd * r * 0.1 + right * s * r * 0.5, b, vec3(r * 0.4, r * 0.42, r * 0.09), grey);
        g.ell(hc + Vec3::Y * r * 0.55 - fwd * r * 0.05 + right * s * r * 0.5, b, vec3(r * 0.27, r * 0.3, r * 0.1), pink);
        g.ball(hc + fwd * r * 0.42 + Vec3::Y * r * 0.2 + right * s * r * 0.28, r * 0.09, BLACK);
    }
    g.ball(hc + fwd * r * 0.68, r * 0.1, pink);
    for k in 0..8 {
        let kk = k as f32;
        let tp = c - fwd * r * (1.1 + 0.45 * kk) + right * (t * 9.0 - kk).sin() * r * 0.14 * kk - Vec3::Y * (r * 0.6 - 0.02 * kk).max(0.0) * 0.8;
        g.ball(tp, r * (0.13 - 0.01 * kk).max(0.05), pink);
    }
}

fn draw_fish(g: &Gfx, p: Vec2, t: f32, age: f32) {
    let pop = ease_out_back((age * 2.5).min(1.0));
    let s = pop;
    let a = t * 0.9;
    let dir = vec3(a.cos(), 0.0, a.sin());
    let b = basis(dir);
    let (right, fwd) = (b[0], b[2]);
    let c = w3(p, 0.6 + 0.1 * (t * 3.0).sin());
    let body = col(0.55, 0.65, 0.6, 1.0);
    let dark = col(0.58, 0.7, 0.3, 1.0);
    g.ell(c, b, vec3(0.17 * s, 0.22 * s, 0.46 * s), body);
    g.ell(c - Vec3::Y * 0.07 * s, b, vec3(0.14 * s, 0.14 * s, 0.4 * s), col(0.55, 0.5, 0.85, 1.0));
    let wag = (t * 10.0).sin() * 0.12 * s;
    let tb = c - fwd * 0.4 * s;
    g.tris(
        &[[tb, c - fwd * 0.75 * s + Vec3::Y * 0.25 * s + right * wag, c - fwd * 0.75 * s - Vec3::Y * 0.25 * s + right * wag]],
        dark,
    );
    g.tris(&[[c + Vec3::Y * 0.17 * s + fwd * 0.12 * s, c + Vec3::Y * 0.42 * s - fwd * 0.05 * s, c + Vec3::Y * 0.17 * s - fwd * 0.22 * s]], dark);
    for sd in [-1.0f32, 1.0] {
        g.ball(c + fwd * 0.3 * s + Vec3::Y * 0.08 * s + right * sd * 0.12 * s, 0.06 * s, WHITE);
        g.ball(c + fwd * 0.33 * s + Vec3::Y * 0.08 * s + right * sd * 0.14 * s, 0.03 * s, BLACK);
    }
}

fn draw_yarn(g: &Gfx, p: Vec2, t: f32, age: f32) {
    let pop = ease_out_back((age * 2.5).min(1.0));
    let r = 0.32 * pop;
    let c = w3(p, r + 0.03 + 0.05 * (t * 3.0).sin().abs());
    g.ball(c, r, col(0.88, 0.7, 0.62, 1.0));
    for k in 0..3 {
        let a = t * 0.8 + k as f32 * PI / 3.0;
        let n = vec3(a.cos(), 0.55 * (a * 1.7).sin(), a.sin()).normalize();
        let bs = basis(n);
        g.ell(c, bs, vec3(r * 1.03, r * 1.03, r * 0.07), col(0.88, 0.75, 0.38, 1.0));
    }
    for k in 0..9 {
        let kk = k as f32;
        let tp = c + vec3(r * 0.9 + kk * 0.13, -r * 0.7 + (t * 4.0 + kk).sin() * 0.03, 0.15 + (kk * 0.5).sin() * 0.1);
        g.ball(vec3(tp.x, (tp.y).max(0.04), tp.z), 0.035, col(0.88, 0.75, 0.55, 1.0));
    }
}

fn pickup_pos(p: &Pickup) -> Vec2 {
    if p.kind == Pick::Golden {
        let k = 1.0 - (p.mv / 0.38).clamp(0.0, 1.0);
        cc(p.prev) + (cc(p.cell) - cc(p.prev)) * k
    } else {
        cc(p.cell)
    }
}

fn draw_pickup(g: &Gfx, p: &Pickup, t: f32, pos: Vec2, head: Vec2) {
    let pop = ease_out_back((p.age * 2.5).min(1.0));
    let hue = p.kind.hue();
    let bob = 0.1 * (t * 3.0 + pos.x).sin();
    match p.kind {
        Pick::Fish => draw_fish(g, pos, t, p.age),
        Pick::Yarn => draw_yarn(g, pos, t, p.age),
        Pick::Golden => draw_mouse(g, pos, t, p.age, pos - head, 0.6, true),
        Pick::Chest => {
            let s = pop;
            let c = w3(pos, 0.0);
            let wood = col(0.07, 0.6, 0.3, 1.0);
            let gold = col(0.13, 0.9, 0.55, 1.0);
            let lid = 0.04 * (t * 2.0).sin().max(0.0);
            g.cuboid(c + Vec3::Y * 0.2 * s, vec3(0.64, 0.4, 0.44) * s, wood);
            g.ell(c + Vec3::Y * (0.42 + lid) * s, [Vec3::X, Vec3::Y, Vec3::Z], vec3(0.32, 0.17, 0.22) * s, col(0.07, 0.6, 0.24, 1.0));
            for sx in [-1.0f32, 1.0] {
                g.cuboid(c + vec3(sx * 0.2, 0.2, 0.0) * s, vec3(0.07, 0.42, 0.46) * s, gold);
                g.ell(c + vec3(sx * 0.2, 0.42 + lid, 0.0) * s, [Vec3::X, Vec3::Y, Vec3::Z], vec3(0.04, 0.18, 0.23) * s, gold);
            }
            g.ball(c + vec3(0.0, 0.34, 0.23) * s, 0.065 * s, gold);
        }
        Pick::Bolt | Pick::Meow | Pick::Lightning => {
            let c = w3(pos, 0.85 + bob);
            g.ball(c, 0.27 * pop, col(hue, 0.85, 0.55, 1.0));
            for j in 0..3 {
                let a = t * 2.2 + j as f32 * TAU / 3.0;
                g.ball(c + vec3(a.cos() * 0.5, (a * 1.5).sin() * 0.1, a.sin() * 0.5), 0.07 * pop, col(hue, 0.4, 0.85, 1.0));
            }
        }
        Pick::Gem => {
            let h = hue + 0.35 * hash(p.cell.x, p.cell.y);
            g.crystal(w3(pos, 0.55 + bob), 0.17 * pop, t * 2.0 + pos.x, col(h, 0.85, 0.62, 1.0));
        }
        _ => {
            g.crystal(w3(pos, 0.95 + bob), 0.3 * pop, t * 1.5, col(hue, 0.85, 0.6, 1.0));
            g.ball(w3(pos, 0.95 + bob), 0.13 * pop, col(hue, 0.4, 0.9, 1.0));
        }
    }
}

fn draw_enemy(g: &Gfx, p: Vec2, t: f32, sp: f32, head: Vec2) {
    let y = 0.65 + 0.12 * (t * 2.0 + p.x).sin();
    let toward = (head - p).try_normalize().unwrap_or(vec2(1.0, 0.0));
    let fw = vec3(toward.x, 0.0, toward.y);
    let rt = fw.cross(Vec3::Y).normalize_or_zero();
    let body = col(0.76, 0.55, 0.22, 1.0);
    let dark = col(0.78, 0.6, 0.1, 1.0);
    g.ball(w3(p, y), 0.34 * sp, body);
    g.ell(w3(p, y + 0.1 * sp) - fw * 0.04, [rt, Vec3::Y, fw], vec3(0.31, 0.26, 0.31) * sp, dark);
    for k in 1..6 {
        let kf = k as f32;
        let off = rt * (t * 4.0 - kf).sin() * 0.1 * kf - fw * 0.07 * kf;
        g.ball(w3(p, y - 0.1 * kf * sp) + off, 0.3 * (1.0 - kf / 6.5) * sp, body);
    }
    for sd in [-1.0f32, 1.0] {
        g.ball(w3(p, y + 0.05) + fw * 0.27 * sp + rt * sd * 0.12 * sp, 0.06 * sp, col(0.35, 1.0, 0.7, 1.0));
    }
}

// ---------- the cat ----------
fn chaikin(p: &[Vec2]) -> Vec<Vec2> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut o = vec![p[0]];
    for w in p.windows(2) {
        o.push(w[0] * 0.75 + w[1] * 0.25);
        o.push(w[0] * 0.25 + w[1] * 0.75);
    }
    o.push(*p.last().unwrap());
    o
}

struct CatInfo {
    head: Vec2,
    dir3: Vec3,
    hr: f32,
    fwd: Vec3,
    right: Vec3,
    hpos: Vec3,
    eyes: [Vec3; 2],
    gem: Vec3,
    tail: Vec3,
    bell: Vec3,
    body: Vec<(Vec3, f32)>,
    valid: bool,
}

fn draw_cat_lit(g: &Gfx, pts: &[Vec2], t: f32, mood: u8, bulges: &[f32], look: Vec2, chomp: f32, mg: f32, mut ci: CatInfo, alpha: f32) -> CatInfo {
    if pts.is_empty() {
        return ci;
    }
    let mut raw = pts.to_vec();
    if raw.len() == 1 {
        raw.push(raw[0] - vec2(1.0, 0.0));
    }
    let mut sm = chaikin(&chaikin(&raw));
    let n = sm.len();
    let tan: Vec<Vec2> = (0..n).map(|i| (sm[i.saturating_sub(1)] - sm[(i + 1).min(n - 1)]).try_normalize().unwrap_or(vec2(1.0, 0.0))).collect();
    let start = (n as f32 * 0.6) as usize;
    for i in start..n {
        let k = (i - start) as f32 / (n - start).max(1) as f32;
        let nm = vec2(-tan[i].y, tan[i].x);
        sm[i] += nm * (t * 7.0 - i as f32 * 0.25).sin() * k.powf(1.5) * 0.25;
    }
    let radius = |i: usize| -> f32 {
        let seg = i as f32 / 4.0;
        let frac = i as f32 / (n - 1).max(1) as f32;
        let mut r = 0.40 - 0.27 * frac.powf(1.8);
        for b in bulges {
            let d = seg - b;
            r += 0.16 * (-d * d / 1.2).exp();
        }
        r
    };
    let fur = |i: usize| -> (Color, Color) {
        let seg = i as f32 / 4.0;
        let (h, s, l) = match mood {
            1 => (t * 0.8 - seg * 0.06, 0.8, 0.58),
            2 => (0.08, 0.08, 0.42),
            3 => (0.6, 0.55, 0.72),
            _ => (0.075, 0.88, 0.55 + 0.04 * (seg * 0.8 - t * 4.0).sin()),
        };
        let mut c = col(h, s, l, alpha);
        let mut d = col(h, (s + 0.1).min(1.0), l * 0.55, alpha);
        if mood != 2 && mood != 3 && i + 3 > n {
            c = col(0.1, 0.25, 0.93, alpha);
            d = c;
        }
        (c, d)
    };
    let cream = col(0.1, 0.4, 0.9, alpha);

    // body
    let stride = if n > 240 { 2 } else { 1 };
    for i in (0..n).rev().step_by(stride) {
        let r = radius(i);
        let (c, d) = fur(i);
        let bob = 0.02 * (t * 8.0 - i as f32 * 0.3).sin();
        let col_i = if (i / 3) % 6 == 2 { d } else { c };
        g.ball(vec3(sm[i].x, r * 0.95 + bob, sm[i].y), r, col_i);
    }
    // paws
    for i in (10..n.saturating_sub(10)).step_by(12) {
        let r = radius(i);
        let nm = vec3(-tan[i].y, 0.0, tan[i].x);
        let tn = vec3(tan[i].x, 0.0, tan[i].y);
        let bs = [nm, Vec3::Y, tn];
        for s in [-1.0f32, 1.0] {
            let off = (t * 9.0 + i as f32 + s * 1.5).sin() * 0.14;
            let pp = vec3(sm[i].x, 0.1, sm[i].y) + nm * s * r * 0.8 + tn * off;
            g.ell(pp, bs, vec3(0.13, 0.1, 0.19), cream);
        }
    }
    // collar + bell
    if n > 12 {
        let i = 7;
        let r = radius(i);
        let nm = vec3(-tan[i].y, 0.0, tan[i].x);
        let tn = vec3(tan[i].x, 0.0, tan[i].y);
        let cpos = vec3(sm[i].x, r * 0.95, sm[i].y);
        g.ell(cpos, [nm, Vec3::Y, tn], vec3(r * 1.07, r * 1.07, 0.11), col(0.98, 0.85, 0.42, 1.0));
        ci.bell = cpos + Vec3::Y * r * 1.05 + vec3(0.0, 0.0, 0.0);
        g.ball(ci.bell, 0.1, col(0.13, 0.9, 0.55, 1.0));
    }

    // head
    let head = raw[0];
    let d2 = (head - sm[3.min(n - 1)]).try_normalize().unwrap_or(vec2(1.0, 0.0));
    let fwd = vec3(d2.x, 0.0, d2.y);
    let right = fwd.cross(Vec3::Y).normalize_or_zero();
    let hr = 0.58;
    let hpos = vec3(head.x, hr * 0.98, head.y);
    let (hf, hd) = fur(0);
    let bs = [right, Vec3::Y, fwd];
    g.ell(hpos, bs, vec3(hr * 1.05, hr * 0.92, hr * 1.0), hf);
    for s in [-1.0f32, 1.0] {
        g.ell(hpos + fwd * hr * 0.35 + right * s * hr * 0.78 - Vec3::Y * hr * 0.15, bs, vec3(hr * 0.42, hr * 0.38, hr * 0.42), hf);
    }
    g.ell(hpos + fwd * hr * 0.74 - Vec3::Y * hr * 0.2, bs, vec3(hr * 0.42, hr * 0.3, hr * 0.34), cream);
    g.ball(hpos + fwd * hr * 1.0 - Vec3::Y * hr * 0.08, hr * 0.09, col(0.97, 0.6, 0.72, 1.0));
    // ears
    for s in [-1.0f32, 1.0] {
        let twitch = if (t * 0.7 + s).fract() < 0.1 { 0.25 } else { 0.0 };
        let wig = twitch * (t * 40.0).sin() * 0.05;
        let e = hpos + Vec3::Y * hr * 0.72 + right * s * hr * 0.55 - fwd * hr * 0.1;
        let a = e - fwd * hr * 0.25 + right * s * hr * 0.3;
        let b2 = e - fwd * hr * 0.25 - right * s * hr * 0.22;
        let c = e + fwd * hr * 0.3;
        let tip = e + Vec3::Y * hr * 0.75 + right * (s * hr * 0.12 + wig) - fwd * hr * 0.05;
        g.tris(&[[a, b2, tip], [b2, c, tip], [c, a, tip], [a, b2, c]], hf);
        let ip = e + fwd * hr * 0.06 + Vec3::Y * hr * 0.02;
        let tip2 = e + Vec3::Y * hr * 0.55 + right * (s * hr * 0.1 + wig) + fwd * hr * 0.05;
        g.tris(&[[ip - fwd * hr * 0.12 + right * s * hr * 0.16, ip - fwd * hr * 0.12 - right * s * hr * 0.12, tip2], [ip - fwd * hr * 0.12 - right * s * hr * 0.12, ip + fwd * hr * 0.2, tip2], [ip + fwd * hr * 0.2, ip - fwd * hr * 0.12 + right * s * hr * 0.16, tip2]], col(0.97, 0.55, 0.75, 1.0));
    }
    // forehead stripes
    if mood != 2 {
        for k in -1..=1 {
            let p = hpos + Vec3::Y * hr * 0.9 + right * hr * 0.2 * k as f32 - fwd * hr * 0.1;
            g.ell(p, bs, vec3(hr * 0.045, hr * 0.03, hr * 0.28), hd);
        }
    }
    // eyes
    let blink = (t % 4.1) < 0.13;
    let lv2 = (look - head).try_normalize().unwrap_or(d2);
    let lv = vec3(lv2.x, 0.0, lv2.y);
    for (si, &s) in [-1.0f32, 1.0].iter().enumerate() {
        let ep = hpos + fwd * hr * 0.7 + right * s * hr * 0.42 + Vec3::Y * hr * 0.2;
        ci.eyes[si] = ep;
        if mood == 2 {
            g.ell(ep, bs, vec3(hr * 0.2, hr * 0.04, hr * 0.05), BLACK);
            g.ell(ep, [right + fwd, Vec3::Y, fwd - right], vec3(hr * 0.2, hr * 0.04, hr * 0.05), BLACK);
        } else if blink {
            g.ell(ep, bs, vec3(hr * 0.24, hr * 0.05, hr * 0.12), hd);
        } else {
            g.ball(ep, hr * 0.25, col(mg + 0.08, 0.9, 0.62, 1.0));
            let pc = ep + fwd * hr * 0.15 + lv * hr * 0.03;
            let w = if chomp > 0.0 { hr * 0.075 } else { hr * 0.035 };
            g.ell(pc, bs, vec3(w, hr * 0.17, hr * 0.05), BLACK);
            g.ball(ep + fwd * hr * 0.14 + Vec3::Y * hr * 0.1 - right * s * hr * 0.06, hr * 0.045, WHITE);
        }
    }
    if chomp > 0.0 {
        let mc = hpos + fwd * hr * 0.95 - Vec3::Y * hr * 0.3;
        g.ell(mc, bs, vec3(hr * 0.18 * chomp.min(1.0) + 0.02, hr * 0.12 * chomp.min(1.0) + 0.01, hr * 0.12), col(0.0, 0.7, 0.15, 1.0));
    }
    // gem
    let gem = hpos + Vec3::Y * hr * 0.98 + fwd * hr * 0.12;
    if mood != 2 {
        g.crystal(gem, hr * 0.1, t * 2.0, col(mg, 0.9, 0.7, 1.0));
    }
    ci.hpos = hpos;
    ci.fwd = fwd;
    ci.right = right;
    ci.hr = hr;
    ci.gem = gem;
    ci.tail = vec3(sm[n - 1].x, 0.25, sm[n - 1].y);
    ci.head = head;
    ci.dir3 = fwd;
    ci.body = (0..n).step_by(stride * 2).map(|i| (vec3(sm[i].x, radius(i) * 0.95, sm[i].y), radius(i))).collect();
    ci.valid = true;
    ci
}

fn draw_cat_glow(g: &Gfx, cam: &Cam, ci: &CatInfo, t: f32, mood: u8, mg: f32) {
    let n = ci.body.len();
    for (k, (p, r)) in ci.body.iter().enumerate() {
        let seg = k as f32 / 2.0;
        let a = 0.05 + 0.06 * (seg * 0.7 - t * 5.0).sin().max(0.0);
        let hue = if mood == 1 { t * 0.8 - seg * 0.06 } else { mg };
        g.sprite(&g.glow, cam, *p + Vec3::Y * 0.1, r * 3.0, r * 3.0, col(hue, 0.85, 0.6, a));
    }
    if n > 0 {
        let wi = ((t * 3.0) as usize) % n.max(1);
        let _ = wi;
        let w = (t * 3.0) % (n as f32);
        let (p, _) = ci.body[(w as usize).min(n - 1)];
        g.sprite(&g.glow, cam, p + Vec3::Y * 0.2, 1.1, 1.1, col(mg, 0.6, 0.85, 0.4));
    }
    g.sprite(&g.glow, cam, ci.tail + Vec3::Y * 0.1, 1.0, 1.0, col(0.12, 0.6, 0.85, 0.6));
    g.sprite(&g.star, cam, ci.tail + Vec3::Y * 0.1, 0.8, 0.8, Color::new(1.0, 1.0, 0.95, 0.8));
    g.sprite(&g.glow, cam, ci.hpos, ci.hr * 3.2, ci.hr * 3.2, col(mg, 0.8, 0.6, 0.16));
    for e in ci.eyes {
        g.sprite(&g.glow, cam, e, ci.hr * 0.9, ci.hr * 0.9, col(mg + 0.08, 0.9, 0.65, 0.5 + 0.15 * (t * 3.0).sin()));
    }
    g.sprite(&g.glow, cam, ci.gem, ci.hr * 0.9, ci.hr * 0.9, col(mg, 0.9, 0.7, 0.75 + 0.2 * (t * 4.0).sin()));
    g.sprite(&g.star, cam, ci.gem, ci.hr * (0.7 + 0.25 * (t * 4.0).sin()), ci.hr * (0.7 + 0.25 * (t * 4.0).sin()), Color::new(1.0, 1.0, 1.0, 0.85));
    let gl = (t * 2.0).sin().max(0.0).powi(4);
    g.sprite(&g.star, cam, ci.bell, 0.45, 0.45, Color::new(1.0, 0.95, 0.7, gl));
}

async fn load(buf: Vec<f32>, gain: f32) -> Sound {
    load_sound_from_bytes(&audio::to_wav(&buf, gain)).await.expect("sound")
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let gfx = Gfx::new(COLS, ROWS);
    let mut eat_v = Vec::new();
    for k in 0..8 {
        eat_v.push(load(audio::sfx_eat(k), 1.0).await);
    }
    let eat: [Sound; 8] = match eat_v.try_into() {
        Ok(a) => a,
        Err(_) => panic!("eat sounds"),
    };
    let snd = Sounds {
        eat,
        fish: load(audio::sfx_fish(), 1.0).await,
        yarn: load(audio::sfx_yarn(), 1.0).await,
        turn: load(audio::sfx_turn(), 1.0).await,
        die: load(audio::sfx_die(), 1.0).await,
        pop: [load(audio::sfx_pop(0), 1.0).await, load(audio::sfx_pop(1), 1.0).await, load(audio::sfx_pop(2), 1.0).await],
        level: load(audio::sfx_level(), 1.0).await,
        start: load(audio::sfx_start(), 1.0).await,
        over: load(audio::sfx_over(), 1.0).await,
        music: load(audio::music(), 1.6).await,
        bolt: load(audio::sfx_bolt(), 1.0).await,
        blast: load(audio::sfx_blast(), 1.0).await,
        zap: load(audio::sfx_zap(), 1.0).await,
        enemy: load(audio::sfx_enemy(), 1.0).await,
        power: load(audio::sfx_power(), 1.0).await,
        weapon: load(audio::sfx_weapon(), 1.0).await,
        chest: load(audio::sfx_chest(), 1.0).await,
        hurt: load(audio::sfx_hurt(), 1.0).await,
        gem: load(audio::sfx_gem(), 1.0).await,
    };
    play_sound(&snd.music, PlaySoundParams { looped: true, volume: MUSIC_VOL });

    let high = std::fs::read_to_string("longcat3d_highscore.txt").ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let mut game = Game::new(high);

    loop {
        let dt = get_frame_time().min(0.05);
        game.update(dt, &snd);
        game.draw(&gfx);
        next_frame().await;
    }
}
