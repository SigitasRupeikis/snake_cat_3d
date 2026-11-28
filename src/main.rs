#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod audio;
mod gfx;

use gfx::*;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use macroquad::color::hsl_to_rgb;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicU32, Ordering};

const SW: f32 = 1100.0;
const SH: f32 = 720.0;
const HUD: f32 = 62.0;
static SFX_VOL: AtomicU32 = AtomicU32::new(0x3f800000);
static MUS_VOL: AtomicU32 = AtomicU32::new(0x3f000000);
fn sfx_vol() -> f32 {
    f32::from_bits(SFX_VOL.load(Ordering::Relaxed))
}
fn mus_vol() -> f32 {
    f32::from_bits(MUS_VOL.load(Ordering::Relaxed))
}
fn set_sfx_vol(v: f32) {
    SFX_VOL.store(v.to_bits(), Ordering::Relaxed);
}
fn set_mus_vol(v: f32) {
    MUS_VOL.store(v.to_bits(), Ordering::Relaxed);
}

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
    play_sound(s, PlaySoundParams { looped: false, volume: v * sfx_vol() });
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
    portal: Sound,
    spit: Sound,
    select: Sound,
    tick: Sound,
    exitg: Sound,
    clear: Sound,
    life: Sound,
    sprint: Sound,
    heart: Sound,
    layer: Sound,
    amb: Sound,
}

#[derive(PartialEq, Clone, Copy)]
enum State {
    Menu,
    Playing,
    Paused,
    Perk,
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
    Life,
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
            Pick::Life => 0.97,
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
            Pick::Life => "EXTRA LIFE",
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
#[derive(PartialEq, Clone, Copy)]
enum EKind {
    Wisp,
    Bat,
    Golem,
    Turret,
}
struct Enemy {
    cell: IVec2,
    prev: IVec2,
    mv: f32,
    age: f32,
    kind: EKind,
    hp: i32,
    stun: f32,
    shoot: f32,
    flash: f32,
}
struct Spore {
    pos: Vec3,
    dir: Vec3,
    life: f32,
}
struct Boulder {
    a: IVec2,
    b: IVec2,
    t: f32,
    dir: f32,
    spd: f32,
}
struct Layout {
    cols: i32,
    rows: i32,
    name: &'static str,
    blocks: Vec<IVec2>,
    spikes: Vec<IVec2>,
    tunnels: Vec<(IVec2, IVec2)>,
    boulders: Vec<(IVec2, IVec2)>,
}

/// every arena is designed on the original grid and scaled up by 1.5
fn sc(v: i32) -> i32 {
    (v as f32 * 1.5).round() as i32
}
fn wall_h(l: &mut Layout, x0: i32, x1: i32, y: i32) {
    for x in sc(x0)..=sc(x1) {
        l.blocks.push(ivec2(x, sc(y)));
    }
}
fn wall_v(l: &mut Layout, x: i32, y0: i32, y1: i32) {
    for y in sc(y0)..=sc(y1) {
        l.blocks.push(ivec2(sc(x), y));
    }
}
fn blk(l: &mut Layout, x: i32, y: i32) {
    l.blocks.push(ivec2(sc(x), sc(y)));
}
/// a spike patch (2x2 cells)
fn spk(l: &mut Layout, x: i32, y: i32) {
    let (x, y) = (sc(x), sc(y));
    for d in [ivec2(0, 0), ivec2(1, 0), ivec2(0, 1), ivec2(1, 1)] {
        l.spikes.push(ivec2(x, y) + d);
    }
}
fn tun(l: &mut Layout, a: (i32, i32), b: (i32, i32)) {
    l.tunnels.push((ivec2(sc(a.0), sc(a.1)), ivec2(sc(b.0), sc(b.1))));
}
fn bld(l: &mut Layout, a: (i32, i32), b: (i32, i32)) {
    l.boulders.push((ivec2(sc(a.0), sc(a.1)), ivec2(sc(b.0), sc(b.1))));
}

fn make_layout(level: u32) -> Layout {
    let idx = ((level - 1) % 5) as usize;
    let (cols, rows, name) = [
        (sc(28), sc(20), "MOONLIT LIBRARY"),
        (sc(20), sc(20), "CRYSTAL GARDEN"),
        (sc(34), sc(22), "GRAND HALL"),
        (sc(24), sc(16), "WINDING CORRIDOR"),
        (sc(30), sc(26), "MOON COURT"),
    ][idx];
    let mut l = Layout { cols, rows, name, blocks: vec![], spikes: vec![], tunnels: vec![], boulders: vec![] };
    match idx {
        0 => {
            for p in [(6, 5), (6, 14), (21, 5), (21, 14), (13, 2), (13, 17)] {
                blk(&mut l, p.0, p.1);
            }
            wall_h(&mut l, 12, 15, 6);
            wall_h(&mut l, 12, 15, 13);
            wall_v(&mut l, 9, 2, 4);
            wall_v(&mut l, 18, 15, 17);
        }
        1 => {
            wall_v(&mut l, 10, 1, 6);
            wall_v(&mut l, 10, 13, 18);
            wall_h(&mut l, 13, 17, 10);
            for p in [(4, 4), (15, 4), (4, 15), (15, 15)] {
                blk(&mut l, p.0, p.1);
            }
            for p in [(8, 8), (11, 8), (8, 12), (11, 12)] {
                spk(&mut l, p.0, p.1);
            }
            tun(&mut l, (2, 2), (17, 17));
            tun(&mut l, (2, 17), (17, 2));
        }
        2 => {
            wall_h(&mut l, 6, 14, 6);
            wall_h(&mut l, 19, 27, 6);
            wall_h(&mut l, 6, 14, 16);
            wall_h(&mut l, 19, 27, 16);
            for p in [(16, 9), (17, 9), (16, 13), (17, 13)] {
                blk(&mut l, p.0, p.1);
            }
            for p in [(15, 11), (17, 11)] {
                spk(&mut l, p.0, p.1);
            }
            tun(&mut l, (2, 2), (31, 19));
            tun(&mut l, (2, 19), (31, 2));
            bld(&mut l, (3, 8), (30, 8));
            bld(&mut l, (3, 14), (30, 14));
            bld(&mut l, (24, 1), (24, 20));
        }
        3 => {
            wall_v(&mut l, 15, 0, 10);
            wall_v(&mut l, 19, 5, 15);
            for p in [(4, 3), (4, 13), (8, 3), (8, 13)] {
                blk(&mut l, p.0, p.1);
            }
            for p in [(21, 2), (21, 12)] {
                spk(&mut l, p.0, p.1);
            }
            tun(&mut l, (1, 1), (22, 14));
            tun(&mut l, (1, 14), (22, 1));
            bld(&mut l, (17, 1), (17, 14));
            bld(&mut l, (3, 1), (3, 6));
        }
        _ => {
            wall_h(&mut l, 11, 20, 8);
            wall_h(&mut l, 11, 20, 17);
            wall_v(&mut l, 11, 8, 17);
            wall_v(&mut l, 20, 8, 17);
            let (gx0, gx1) = (sc(15), sc(16) + 1);
            let (gy0, gy1) = (sc(12), sc(13) + 1);
            let (ry0, ry1) = (sc(8), sc(17));
            let (rx0, rx1) = (sc(11), sc(20));
            l.blocks.retain(|b| !((b.y == ry0 || b.y == ry1) && b.x >= gx0 && b.x <= gx1) && !((b.x == rx0 || b.x == rx1) && b.y >= gy0 && b.y <= gy1));
            for p in [(14, 11), (17, 11), (14, 14), (17, 14)] {
                spk(&mut l, p.0, p.1);
            }
            for p in [(5, 6), (5, 19), (24, 6), (24, 19)] {
                blk(&mut l, p.0, p.1);
            }
            tun(&mut l, (2, 2), (15, 13));
            tun(&mut l, (27, 23), (16, 12));
            bld(&mut l, (3, 4), (27, 4));
            bld(&mut l, (3, 22), (27, 22));
            bld(&mut l, (4, 2), (4, 23));
            bld(&mut l, (25, 2), (25, 23));
        }
    }
    // a few scattered pillars to fill the bigger arena (never touching other blocks)
    let extra = (cols * rows / 220) as usize;
    for _ in 0..extra {
        for _try in 0..20 {
            let c = ivec2(rand::gen_range(2, cols - 2), rand::gen_range(2, rows - 2));
            let near = l.blocks.iter().any(|b| (b.x - c.x).abs() <= 1 && (b.y - c.y).abs() <= 1);
            if !near {
                l.blocks.push(c);
                break;
            }
        }
    }
    if level > 5 {
        let extra = ((level - 5) * 2).min(24);
        for _ in 0..extra {
            l.blocks.push(ivec2(rand::gen_range(1, cols - 1), rand::gen_range(1, rows - 1)));
        }
        for _ in 0..((level - 5).min(8)) {
            l.spikes.push(ivec2(rand::gen_range(1, cols - 1), rand::gen_range(1, rows - 1)));
        }
    }
    let sx = cols / 4 + 2;
    let sy = rows / 2;
    let in_zone = |c: &IVec2| (c.y - sy).abs() <= 1 && c.x <= sx + 3;
    l.blocks.retain(|c| !in_zone(c));
    l.spikes.retain(|c| !in_zone(c));
    let blocks = l.blocks.clone();
    l.spikes.retain(|c| !blocks.contains(c));
    let tun: Vec<IVec2> = l.tunnels.iter().flat_map(|(a, b)| [*a, *b]).collect();
    l.blocks.retain(|c| !tun.contains(c));
    l.spikes.retain(|c| !tun.contains(c));
    l
}

fn spike_ext(t: f32, c: IVec2) -> f32 {
    let ph = (t + hash(c.x * 5 + 1, c.y * 3 + 2) * 3.2) % 3.2;
    if ph < 1.6 {
        0.0
    } else if ph < 1.9 {
        (ph - 1.6) / 0.3
    } else if ph < 2.9 {
        1.0
    } else {
        1.0 - (ph - 2.9) / 0.3
    }
}
fn spike_warn(t: f32, c: IVec2) -> bool {
    let ph = (t + hash(c.x * 5 + 1, c.y * 3 + 2) * 3.2) % 3.2;
    ph > 1.0 && ph < 1.6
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

#[derive(PartialEq, Clone, Copy)]
enum Perk {
    NineLives,
    ThickFur,
    QuickClaws,
    DeepPockets,
    SweetTooth,
    Stamina,
    Aura,
    Lucky,
}
impl Perk {
    fn all() -> [Perk; 8] {
        [Perk::NineLives, Perk::ThickFur, Perk::QuickClaws, Perk::DeepPockets, Perk::SweetTooth, Perk::Stamina, Perk::Aura, Perk::Lucky]
    }
    fn name(self) -> &'static str {
        match self {
            Perk::NineLives => "NINE LIVES",
            Perk::ThickFur => "THICK FUR",
            Perk::QuickClaws => "QUICK CLAWS",
            Perk::DeepPockets => "DEEP POCKETS",
            Perk::SweetTooth => "SWEET TOOTH",
            Perk::Stamina => "ENDLESS ZOOM",
            Perk::Aura => "MOUSE MAGNET",
            Perk::Lucky => "LUCKY PAWS",
        }
    }
    fn desc(self) -> &'static str {
        match self {
            Perk::NineLives => "+1 life right now",
            Perk::ThickFur => "Hits only cost 2 tail segments",
            Perk::QuickClaws => "Weapons fire 40% faster",
            Perk::DeepPockets => "Weapon pickups hold 50% more ammo",
            Perk::SweetTooth => "Mice are worth 50% more points",
            Perk::Stamina => "Bigger, faster-refilling sprint bar",
            Perk::Aura => "Nearby mice drift toward you",
            Perk::Lucky => "Power-ups last 50% longer",
        }
    }
    fn hue(self) -> f32 {
        match self {
            Perk::NineLives => 0.97,
            Perk::ThickFur => 0.08,
            Perk::QuickClaws => 0.78,
            Perk::DeepPockets => 0.55,
            Perk::SweetTooth => 0.13,
            Perk::Stamina => 0.35,
            Perk::Aura => 0.88,
            Perk::Lucky => 0.3,
        }
    }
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
    spores: Vec<Spore>,
    cols: i32,
    rows: i32,
    blocked: Vec<bool>,
    blocks: Vec<IVec2>,
    spikes: Vec<IVec2>,
    tunnels: Vec<(IVec2, IVec2)>,
    boulders: Vec<Boulder>,
    reach: Vec<bool>,
    level_name: &'static str,
    freeze: f32,
    pending_level: bool,
    start_level: u32,
    lives: i32,
    perks: Vec<Perk>,
    perk_choices: Vec<Perk>,
    perk_sel: usize,
    stamina: f32,
    sprinting: bool,
    regen_delay: f32,
    level_mice: u32,
    exit: Option<IVec2>,
    exit_t: f32,
    level_time: f32,
    mouse_prev: IVec2,
    mouse_mv: f32,
    mouse_iv: f32,
    slowmo: f32,
    hitstop: f32,
    fov_kick: f32,
    danger: f32,
    heart_t: f32,
    minimap: bool,
    scores: Vec<u32>,
    rank: Option<usize>,
    clear_bonus: u32,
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
    fn new(scores: Vec<u32>) -> Self {
        let high = scores.first().copied().unwrap_or(0);
        let motes = (0..140)
            .map(|_| Mote {
                pos: vec3(rnd(-6.0, 60.0), rnd(0.3, 4.0), rnd(-6.0, 48.0)),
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
            spores: vec![],
            cols: 28,
            rows: 20,
            blocked: vec![],
            blocks: vec![],
            spikes: vec![],
            tunnels: vec![],
            boulders: vec![],
            reach: vec![],
            level_name: "",
            freeze: 0.0,
            pending_level: false,
            start_level: std::env::var("LONGCAT_LEVEL").ok().and_then(|v| v.parse().ok()).unwrap_or(1),
            lives: 3,
            perks: vec![],
            perk_choices: vec![],
            perk_sel: 0,
            stamina: 100.0,
            sprinting: false,
            regen_delay: 0.0,
            level_mice: 0,
            exit: None,
            exit_t: 0.0,
            level_time: 0.0,
            mouse_prev: ivec2(0, 0),
            mouse_mv: 0.4,
            mouse_iv: 0.44,
            slowmo: 0.0,
            hitstop: 0.0,
            fov_kick: 0.0,
            danger: 0.0,
            heart_t: 0.0,
            minimap: true,
            scores,
            rank: None,
            clear_bonus: 0,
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
            last_head: vec2(14.0, 10.0),
            music_on: true,
            cam: Cam { pos: vec3(14.0, 19.0, 28.0), target: vec3(14.0, 0.0, 11.0), up: Vec3::Y, fovy: 58f32.to_radians() },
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
        self.level = self.start_level.max(1);
        self.lives = 3;
        self.perks.clear();
        self.stamina = 100.0;
        self.sprinting = false;
        self.regen_delay = 0.0;
        self.rank = None;
        self.slowmo = 0.0;
        self.hitstop = 0.0;
        self.danger = 0.0;
        self.clear_bonus = 0;
        self.step = step_for(self.level);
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
        self.spores.clear();
        self.freeze = 0.0;
        self.pending_level = false;
        self.build_level(4);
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
                if self.inb(c) && !self.is_blocked(c) && !self.is_tunnel(c) {
                    self.pickups.push(Pickup { cell: c, prev: c, left: 60.0, age: 0.0, kind: k, mv: 0.4 });
                }
            }
            for (c, k) in [(ivec2(23, 10), EKind::Wisp), (ivec2(21, 14), EKind::Bat), (ivec2(24, 6), EKind::Golem), (ivec2(25, 15), EKind::Turret)] {
                if self.inb(c) && !self.is_blocked(c) && !self.is_tunnel(c) {
                    let hp = match k {
                        EKind::Golem => 4,
                        EKind::Turret => 3,
                        _ => 1,
                    };
                    self.enemies.push(Enemy { cell: c, prev: c, mv: 0.5, age: 1.0, kind: k, hp, stun: 0.0, shoot: 2.0, flash: 0.0 });
                }
            }
            if std::env::var("LONGCAT_DEMO").map_or(false, |v| v == "3") {
                self.pickups.clear();
                self.enemies.clear();
                self.level_mice = self.quota();
                self.exit = Some(ivec2(self.cols / 4 + 2 + 5, self.rows / 2));
            }
            if std::env::var("LONGCAT_DEMO").map_or(false, |v| v == "2") {
                self.pickups.clear();
                self.enemies.clear();
                self.eaten = 4;
                self.mouse = ivec2(self.cols / 4 + 5, self.rows / 2);
                self.level_mice = self.quota() - 1;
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
        self.step * if self.slow > 0.0 { 1.7 } else { 1.0 } / if self.sprinting { 1.55 } else { 1.0 }
    }

    fn has(&self, p: Perk) -> bool {
        self.perks.contains(&p)
    }
    fn stamina_max(&self) -> f32 {
        if self.has(Perk::Stamina) {
            150.0
        } else {
            100.0
        }
    }
    fn quota(&self) -> u32 {
        (4 + self.level).min(10)
    }
    fn mouse_world(&self) -> Vec2 {
        let k = 1.0 - (self.mouse_mv / self.mouse_iv.max(0.01)).clamp(0.0, 1.0);
        cc(self.mouse_prev) + (cc(self.mouse) - cc(self.mouse_prev)) * k
    }
    fn time_scale(&self) -> f32 {
        if self.slowmo > 0.0 {
            0.3
        } else if self.hitstop > 0.0 {
            0.05
        } else {
            1.0
        }
    }
    fn real_tick(&mut self, rdt: f32) {
        self.slowmo = (self.slowmo - rdt).max(0.0);
        self.hitstop = (self.hitstop - rdt).max(0.0);
    }
    fn apply_audio(&self, snd: &Sounds) {
        let mv = if self.music_on { mus_vol() } else { 0.0 };
        let calm = if self.state == State::Paused || self.state == State::Perk { 0.45 } else { 1.0 };
        set_sound_volume(&snd.music, mv * calm * (1.0 - 0.25 * self.danger));
        set_sound_volume(&snd.layer, mv * calm * self.danger * 1.1);
        set_sound_volume(&snd.amb, mv * calm * 0.55);
    }
    fn update_danger(&mut self, dt: f32) {
        let head = cc(self.snake[0]);
        let near = self.enemies.iter().filter(|e| (cc(e.cell) - head).length() < 6.0).count().min(3) as f32;
        let mut d = near * 0.18 + self.combo as f32 / 8.0 * 0.45;
        if self.sprinting {
            d += 0.25;
        }
        if self.exit.is_some() {
            d += 0.3;
        }
        if self.lives == 1 {
            d += 0.2;
        }
        if self.zoomies > 0.0 {
            d += 0.3;
        }
        if !self.spores.is_empty() {
            d += 0.15;
        }
        self.danger = lerpf(self.danger, d.clamp(0.0, 1.0), 1.0 - (-dt * 1.2).exp());
    }

    fn open_exit(&mut self, snd: &Sounds) {
        let head = self.snake[0];
        for _ in 0..80 {
            let c = self.free_cell();
            if (c - head).as_vec2().length() > 8.0 {
                self.exit = Some(c);
                break;
            }
        }
        if self.exit.is_none() {
            self.exit = Some(self.free_cell());
        }
        let c = self.exit.unwrap();
        let p = w3(cc(c), 0.05);
        self.ring(p, 1.2, 8.0, col(0.13, 0.9, 0.7, 1.0), 1);
        self.burst(p + vec3(0.0, 0.5, 0.0), 0.13, 40, 6.0, 0.0, 2);
        self.popups.push(Popup { pos: vec3(self.fcx(), 2.4, self.fcz()), text: "EXIT OPEN!".to_string(), age: 0.0, color: col(0.13, 0.9, 0.75, 1.0), size: 64.0 });
        self.popups.push(Popup { pos: vec3(self.fcx(), 1.3, self.fcz()), text: "reach the golden gate".to_string(), age: 0.0, color: col(0.13, 0.6, 0.85, 1.0), size: 28.0 });
        self.flash = 0.3;
        self.aurora = 2.0;
        play(&snd.exitg, 0.9);
    }

    fn begin_perk(&mut self, snd: &Sounds) {
        let fast = (45i32 - self.level_time as i32).max(0) as u32;
        let bonus = (100 * self.level + fast * 5) * self.smul();
        self.score += bonus;
        self.clear_bonus = bonus;
        self.score_pop = 1.0;
        let mut pool: Vec<Perk> = Perk::all().into_iter().filter(|p| *p == Perk::NineLives || !self.perks.contains(p)).collect();
        let mut ch = vec![];
        while ch.len() < 3 && !pool.is_empty() {
            let i = rand::gen_range(0, pool.len() as i32) as usize;
            ch.push(pool.remove(i));
        }
        self.perk_choices = ch;
        self.perk_sel = 0;
        self.state = State::Perk;
        self.sprinting = false;
        self.exit = None;
        self.flash = 0.4;
        self.aurora = 3.0;
        let hp = w3(cc(self.snake[0]), 1.0);
        self.burst(hp, 0.13, 60, 7.0, 4.0, 2);
        self.burst(hp, 0.9, 30, 6.0, 4.0, 1);
        play(&snd.clear, 0.9);
    }

    fn choose_perk(&mut self, i: usize, snd: &Sounds) {
        let p = self.perk_choices[i];
        match p {
            Perk::NineLives => self.lives = (self.lives + 1).min(9),
            _ => self.perks.push(p),
        }
        play(&snd.select, 0.9);
        self.level += 1;
        self.state = State::Playing;
        self.next_level(snd);
        self.stamina = self.stamina_max();
    }

    fn fcx(&self) -> f32 {
        self.cols as f32 / 2.0
    }
    fn fcz(&self) -> f32 {
        self.rows as f32 / 2.0
    }
    fn idx(&self, c: IVec2) -> usize {
        (c.y * self.cols + c.x) as usize
    }
    fn inb(&self, c: IVec2) -> bool {
        c.x >= 0 && c.y >= 0 && c.x < self.cols && c.y < self.rows
    }
    fn is_blocked(&self, c: IVec2) -> bool {
        self.inb(c) && self.blocked.get(self.idx(c)).copied().unwrap_or(false)
    }
    fn is_tunnel(&self, c: IVec2) -> bool {
        self.tunnels.iter().any(|(a, b)| *a == c || *b == c)
    }
    fn tunnel_exit(&self, c: IVec2) -> Option<IVec2> {
        for (a, b) in &self.tunnels {
            if *a == c {
                return Some(*b);
            }
            if *b == c {
                return Some(*a);
            }
        }
        None
    }

    fn free_cell(&self) -> IVec2 {
        loop {
            let c = ivec2(rand::gen_range(0, self.cols), rand::gen_range(0, self.rows));
            if self.is_blocked(c)
                || !self.reach.get(self.idx(c)).copied().unwrap_or(true)
                || self.is_blocked(c + ivec2(0, 1))
                || self.exit == Some(c)
                || self.is_tunnel(c)
                || self.spikes.contains(&c)
                || self.snake.contains(&c)
                || c == self.mouse
                || self.pickups.iter().any(|p| p.cell == c)
                || self.enemies.iter().any(|e| e.cell == c)
            {
                continue;
            }
            return c;
        }
    }

    fn build_level(&mut self, len: usize) {
        let lay = make_layout(self.level);
        self.cols = lay.cols;
        self.rows = lay.rows;
        self.level_name = lay.name;
        self.blocked = vec![false; (lay.cols * lay.rows) as usize];
        let mut blocks = vec![];
        for b in lay.blocks {
            if self.inb(b) {
                let i = self.idx(b);
                if !self.blocked[i] {
                    self.blocked[i] = true;
                    blocks.push(b);
                }
            }
        }
        self.blocks = blocks;
        self.spikes = lay.spikes;
        self.tunnels = lay.tunnels;
        let lvl = self.level.min(12) as f32;
        self.boulders = lay.boulders.iter().map(|(a, b)| Boulder { a: *a, b: *b, t: rnd(0.0, 1.0), dir: 1.0, spd: 2.6 + 0.25 * lvl }).collect();
        let sx = self.cols / 4 + 2;
        let sy = self.rows / 2;
        // flood-fill from the start so nothing ever spawns in a sealed-off pocket
        let mut reach = vec![false; (self.cols * self.rows) as usize];
        let start = ivec2(sx, sy);
        let si = self.idx(start);
        reach[si] = true;
        let mut stack = vec![start];
        while let Some(c) = stack.pop() {
            let mut nb = vec![c + ivec2(1, 0), c + ivec2(-1, 0), c + ivec2(0, 1), c + ivec2(0, -1)];
            if let Some(ex) = self.tunnel_exit(c) {
                nb.push(ex);
            }
            for n2 in nb {
                if self.inb(n2) {
                    let i = self.idx(n2);
                    if !self.blocked[i] && !reach[i] {
                        reach[i] = true;
                        stack.push(n2);
                    }
                }
            }
        }
        self.reach = reach;
        let n = len.min((sx + 1) as usize).max(4);
        self.snake = (0..n as i32).map(|i| ivec2(sx - i, sy)).collect();
        self.prev = self.snake.clone();
        self.dir = ivec2(1, 0);
        self.queue.clear();
        self.timer = 0.0;
        self.enemies.clear();
        self.pickups.clear();
        self.bolts.clear();
        self.spores.clear();
        self.zaps.clear();
        self.paws.clear();
        self.mouse = ivec2(-1, -1);
        self.mouse = self.free_cell();
        self.mouse_age = 0.0;
        self.last_head = cc(self.snake[0]);
        self.bulges.clear();
        self.mouse_prev = self.mouse;
        self.mouse_mv = 0.4;
        self.exit = None;
        self.exit_t = 0.0;
        self.level_mice = 0;
        self.level_time = 0.0;
    }

    fn next_level(&mut self, snd: &Sounds) {
        self.step = step_for(self.level);
        let len = self.snake.len();
        self.build_level(len);
        self.freeze = 1.6;
        self.flash = 0.6;
        self.aurora = 3.5;
        play(&snd.level, 0.8);
        let c = vec3(self.fcx(), 0.05, self.fcz());
        let m2 = self.magic();
        self.ring(c, 1.5, 17.0, col(m2, 0.9, 0.65, 1.0), 1);
        self.ring(c, 1.1, 13.0, col(m2, 0.9, 0.75, 1.0), 0);
        self.burst(c + vec3(0.0, 1.0, 0.0), m2, 60, 9.0, 0.0, 2);
        self.popups.push(Popup { pos: vec3(self.fcx(), 2.4, self.fcz()), text: format!("LEVEL {}", self.level), age: 0.0, color: WHITE, size: 80.0 });
        self.popups.push(Popup { pos: vec3(self.fcx(), 1.2, self.fcz()), text: self.level_name.to_string(), age: 0.0, color: col(m2, 0.7, 0.8, 1.0), size: 36.0 });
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
                if (b - a).length() > 1.6 {
                    b
                } else {
                    a + (b - a) * tt
                }
            })
            .collect()
    }

    fn die(&mut self, snd: &Sounds) {
        self.lives -= 1;
        if self.lives > 0 {
            self.lose_life(snd);
        } else {
            self.final_death(snd);
        }
    }

    fn lose_life(&mut self, snd: &Sounds) {
        let p = w3(cc(self.snake[0]), 0.5);
        for k in 0..self.snake.len() {
            let sp = w3(cc(self.snake[k]), 0.5);
            self.burst(sp, 0.08, 3, 4.0, 5.0, 3);
            self.burst(sp, 0.12, 2, 5.0, 5.0, 2);
        }
        self.ring(vec3(p.x, 0.05, p.z), 0.9, 7.0, col(0.0, 0.9, 0.6, 1.0), 0);
        self.shake = 1.0;
        self.flash = 0.5;
        self.hurt_flash = 0.8;
        self.combo = 0;
        self.slowmo = 0.7;
        play(&snd.die, 0.7);
        self.popups.push(Popup { pos: p + vec3(0.0, 1.5, 0.0), text: format!("LIFE LOST!  {} left", self.lives), age: 0.0, color: col(0.0, 0.9, 0.7, 1.0), size: 42.0 });
        let sx = self.cols / 4 + 2;
        let sy = self.rows / 2;
        let n = (self.snake.len() * 2 / 3).max(4).min((sx + 1) as usize);
        self.snake = (0..n as i32).map(|i| ivec2(sx - i, sy)).collect();
        self.prev = self.snake.clone();
        self.dir = ivec2(1, 0);
        self.queue.clear();
        self.timer = 0.0;
        let start = ivec2(sx, sy);
        self.enemies.retain(|e| (e.cell - start).as_vec2().length() > 7.0);
        self.spores.clear();
        self.bolts.clear();
        self.invuln = 3.0;
        self.freeze = 1.2;
        self.sprinting = false;
        self.grow = 0;
        self.bulges.clear();
        self.last_head = cc(start);
    }

    fn final_death(&mut self, snd: &Sounds) {
        self.state = State::Dead;
        self.prev = self.snake.clone();
        self.shake = 1.2;
        self.flash = 0.7;
        self.pop_t = 0.0;
        self.pop_n = 0;
        self.combo = 0;
        self.slowmo = 1.0;
        play(&snd.die, 0.9);
        let hp = cc(self.snake[0]);
        self.last_head = hp;
        let p = w3(hp, 0.05);
        self.ring(p, 0.9, 8.0, col(0.0, 0.9, 0.6, 1.0), 0);
        self.ring(p, 1.2, 6.0, col(self.magic(), 0.9, 0.6, 1.0), 1);
        let rank = self.scores.iter().position(|&s| self.score > s).unwrap_or(self.scores.len());
        self.rank = None;
        if self.score > 0 && rank < 5 {
            self.scores.insert(rank, self.score);
            self.scores.truncate(5);
            self.rank = Some(rank);
            let txt = self.scores.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("\n");
            let _ = std::fs::write("longcat3d_scores.txt", txt);
        }
        self.new_high = self.rank == Some(0);
        self.high = self.scores.first().copied().unwrap_or(0);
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
            Eat::Mouse => if self.has(Perk::SweetTooth) { 15 } else { 10 },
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
                self.level_mice += 1;
                self.mouse = self.free_cell();
                self.mouse_prev = self.mouse;
                self.mouse_age = 0.0;
                self.stamina = (self.stamina + 28.0).min(self.stamina_max());
                play(&snd.eat[(mult - 1) as usize], 0.7);
                if self.level_mice >= self.quota() && self.exit.is_none() {
                    self.open_exit(snd);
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

    fn pull(&self, c: IVec2, h: IVec2) -> IVec2 {
        let d = h - c;
        if d.x.abs() + d.y.abs() <= 1 {
            return c;
        }
        let st = if d.x.abs() >= d.y.abs() { ivec2(d.x.signum(), 0) } else { ivec2(0, d.y.signum()) };
        let n = c + st;
        if self.snake.contains(&n) || self.is_blocked(n) || self.is_tunnel(n) || self.spikes.contains(&n) {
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
            (Pick::Life, 3),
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
        let left = kind.life() * if self.has(Perk::Lucky) { 1.5 } else { 1.0 };
        self.pickups.push(Pickup { cell, prev: cell, left, age: 0.0, kind, mv: 0.4 });
        let p = w3(cc(cell), 0.5);
        self.ring(vec3(p.x, 0.05, p.z), 0.8, 2.0, col(kind.hue(), 0.9, 0.7, 1.0), 1);
    }

    fn give_weapon(&mut self, w: Weapon) {
        let mut add = w.ammo();
        if self.has(Perk::DeepPockets) {
            add = add * 3 / 2;
        }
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
                self.shield = 10.0 * if self.has(Perk::Lucky) { 1.5 } else { 1.0 };
                self.pickup_fx(pos, kind.hue(), "SHIELD!", snd, false);
            }
            Pick::Magnet => {
                self.magnet = 10.0 * if self.has(Perk::Lucky) { 1.5 } else { 1.0 };
                self.pickup_fx(pos, kind.hue(), "MAGNET!", snd, false);
            }
            Pick::Ghost => {
                self.ghost = 8.0 * if self.has(Perk::Lucky) { 1.5 } else { 1.0 };
                self.pickup_fx(pos, kind.hue(), "GHOST PAWS!", snd, false);
            }
            Pick::Double => {
                self.double = 12.0 * if self.has(Perk::Lucky) { 1.5 } else { 1.0 };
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
            Pick::Life => {
                self.lives = (self.lives + 1).min(9);
                self.pickup_fx(pos, kind.hue(), "EXTRA LIFE!", snd, false);
                play(&snd.life, 0.9);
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

    fn enemy_interval(&self, kind: EKind) -> f32 {
        match kind {
            EKind::Wisp => (0.55 - 0.03 * self.level as f32).max(0.28),
            EKind::Bat => 0.22,
            EKind::Golem => (0.85 - 0.02 * self.level as f32).max(0.5),
            EKind::Turret => 1.0,
        }
    }

    fn enemy_world(&self, e: &Enemy) -> Vec2 {
        if e.kind == EKind::Turret {
            return cc(e.cell);
        }
        let interval = self.enemy_interval(e.kind);
        let k = 1.0 - (e.mv / interval).clamp(0.0, 1.0);
        cc(e.prev) + (cc(e.cell) - cc(e.prev)) * k
    }

    fn kill_fx(&mut self, p: Vec3) {
        self.burst(p, 0.78, 14, 4.0, 4.0, 3);
        self.burst(p, 0.9, 12, 5.0, 2.0, 2);
        self.burst(p, 0.8, 6, 1.5, 0.0, 4);
        self.ring(vec3(p.x, 0.05, p.z), 0.5, 2.4, col(0.9, 0.9, 0.6, 1.0), 0);
    }

    fn kill_enemy(&mut self, i: usize, snd: &Sounds) {
        let e = self.enemies.remove(i);
        let p = w3(cc(e.cell), 0.6);
        self.kill_fx(p);
        let base = match e.kind {
            EKind::Wisp => 20,
            EKind::Bat => 30,
            EKind::Golem => 80,
            EKind::Turret => 60,
        };
        let pts = base * self.smul();
        self.score += pts;
        self.score_pop = 1.0;
        self.popups.push(Popup { pos: p + vec3(0.0, 0.8, 0.0), text: format!("+{}", pts), age: 0.0, color: col(0.85, 0.8, 0.75, 1.0), size: 26.0 });
        if e.kind == EKind::Golem || e.kind == EKind::Turret {
            self.burst(p, 0.08, 30, 6.0, 6.0, 3);
            self.shake = self.shake.max(0.3);
            self.hitstop = 0.08;
        }
        play(&snd.enemy, 0.7);
        let prob = if e.kind == EKind::Golem { 1.0 } else { 0.6 };
        if rnd(0.0, 1.0) < prob && self.pickups.len() < 6 {
            let c = e.cell;
            if !self.pickups.iter().any(|q| q.cell == c) && !self.snake.contains(&c) && !self.is_blocked(c) {
                self.pickups.push(Pickup { cell: c, prev: c, left: Pick::Gem.life(), age: 0.0, kind: Pick::Gem, mv: 0.4 });
            }
        }
    }

    fn damage_enemy(&mut self, i: usize, dmg: i32, snd: &Sounds) {
        self.enemies[i].hp -= dmg;
        self.enemies[i].flash = 0.25;
        if self.enemies[i].hp <= 0 {
            self.kill_enemy(i, snd);
        } else {
            let p = w3(self.enemy_world(&self.enemies[i]), 0.8);
            self.burst(p, 0.12, 10, 3.5, 2.0, 2);
            self.enemies[i].stun = self.enemies[i].stun.max(0.4);
            play(&snd.enemy, 0.35);
        }
    }

    /// the cat gets hurt: lose 3 tail segments (shield / ghost paws / i-frames protect)
    fn damage_cat(&mut self, p: Vec3, snd: &Sounds) {
        if self.ghost > 0.0 || self.invuln > 0.0 {
            return;
        }
        if self.shield > 0.0 {
            self.burst(p, 0.52, 10, 4.0, 2.0, 2);
            return;
        }
        let cut = if self.has(Perk::ThickFur) { 2 } else { 3 };
        let new_len = self.snake.len().saturating_sub(cut).max(4);
        self.hitstop = 0.08;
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
        self.popups.push(Popup { pos: p + vec3(0.0, 1.0, 0.0), text: format!("OUCH! -{}", cut), age: 0.0, color: col(0.0, 0.9, 0.65, 1.0), size: 34.0 });
    }

    fn enemy_hit(&mut self, i: usize, snd: &Sounds) {
        let kind = self.enemies[i].kind;
        let p = w3(cc(self.enemies[i].cell), 0.6);
        match kind {
            EKind::Wisp | EKind::Bat => {
                if self.shield > 0.0 {
                    self.kill_enemy(i, snd);
                } else {
                    self.damage_cat(p, snd);
                    self.enemies.remove(i);
                    self.kill_fx(p);
                }
            }
            _ => {
                if self.shield > 0.0 {
                    let n = self.enemies.len();
                    self.damage_enemy(i, 1, snd);
                    if self.enemies.len() == n {
                        self.enemies[i].stun = 1.0;
                    }
                } else {
                    self.damage_cat(p, snd);
                    self.enemies[i].stun = 0.8;
                }
            }
        }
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
            if i < self.enemies.len() {
                self.enemy_hit(i, snd);
            }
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
                        self.damage_enemy(i, 2, snd);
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
                    self.damage_enemy(i, 2, snd);
                }
                self.shake = self.shake.max(0.3);
                self.flash = 0.15;
                self.fire_cd = 0.4;
                play(&snd.zap, 0.8);
            }
        }
        if self.has(Perk::QuickClaws) {
            self.fire_cd *= 0.6;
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
        let (cols, rows) = (self.cols, self.rows);
        let head = self.snake[0];
        self.level_time += dt;
        if self.exit.is_some() {
            self.exit_t += dt;
        }
        self.mouse_mv -= edt;
        if self.mouse_mv <= 0.0 {
            let iv = (0.44 - 0.015 * self.level as f32).max(0.22);
            self.mouse_mv += iv;
            self.mouse_iv = iv;
            self.mouse_prev = self.mouse;
            if (cc(self.mouse) - cc(head)).length() < 5.0 && rnd(0.0, 1.0) < 0.75 {
                let mut best = self.mouse;
                let mut bd = (self.mouse - head).as_vec2().length();
                for d in [ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1)] {
                    let n = self.mouse + d;
                    if !self.inb(n)
                        || self.is_blocked(n)
                        || self.is_tunnel(n)
                        || self.spikes.contains(&n)
                        || self.snake.contains(&n)
                        || self.exit == Some(n)
                        || self.pickups.iter().any(|p| p.cell == n)
                        || self.enemies.iter().any(|e| e.cell == n)
                    {
                        continue;
                    }
                    let dd = (n - head).as_vec2().length() + rnd(0.0, 0.6);
                    if dd > bd {
                        bd = dd;
                        best = n;
                    }
                }
                self.mouse = best;
            }
        }

        // pickups
        let occupied: Vec<IVec2> = self.pickups.iter().map(|p| p.cell).collect();
        let mut expired = vec![];
        {
            let blocked = &self.blocked;
            let snake = &self.snake;
            let tunnels = &self.tunnels;
            let spikes = &self.spikes;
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
                            if n.x < 0 || n.y < 0 || n.x >= cols || n.y >= rows {
                                continue;
                            }
                            if blocked[(n.y * cols + n.x) as usize]
                                || snake.contains(&n)
                                || occupied.contains(&n)
                                || spikes.contains(&n)
                                || tunnels.iter().any(|(a, b)| *a == n || *b == n)
                            {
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
        }
        for i in expired.into_iter().rev() {
            let p = self.pickups.remove(i);
            let pos = w3(cc(p.cell), 0.5);
            self.burst(pos, p.kind.hue(), 12, 3.0, 2.0, 2);
            self.burst(pos, p.kind.hue(), 5, 1.5, 0.0, 4);
        }

        self.pick_t -= dt;
        if self.pick_t <= 0.0 {
            self.pick_t = rnd(9.0, 15.0);
            self.spawn_pickup(None);
        }

        // enemy spawning
        self.spawn_t -= dt;
        let target = (((((self.eaten + 1) / 3).min(6) as usize + self.level as usize / 3).min(9) + (self.exit_t / 12.0) as usize) * 3 / 2).min(16);
        if self.enemies.len() < target && self.spawn_t <= 0.0 {
            self.spawn_t = rnd(3.0, 5.0);
            let turrets = self.enemies.iter().filter(|e| e.kind == EKind::Turret).count();
            let mut table = vec![(EKind::Wisp, 10)];
            if self.level >= 2 {
                table.push((EKind::Bat, 6));
            }
            if self.level >= 3 {
                table.push((EKind::Golem, 3));
            }
            if self.level >= 4 && turrets < 2 + self.level as usize / 5 {
                table.push((EKind::Turret, 3));
            }
            let total: i32 = table.iter().map(|t| t.1).sum();
            let mut r = rand::gen_range(0, total);
            let mut kind = EKind::Wisp;
            for (k, w) in &table {
                if r < *w {
                    kind = *k;
                    break;
                }
                r -= *w;
            }
            for _ in 0..40 {
                let c = ivec2(rand::gen_range(0, cols), rand::gen_range(0, rows));
                if (c - head).as_vec2().length() > 8.0
                    && !self.snake.contains(&c)
                    && c != self.mouse
                    && !self.is_blocked(c)
                    && !self.is_tunnel(c)
                    && !self.spikes.contains(&c)
                    && !self.enemies.iter().any(|e| e.cell == c)
                {
                    let hp = match kind {
                        EKind::Golem => 4,
                        EKind::Turret => 3,
                        _ => 1,
                    };
                    let iv = self.enemy_interval(kind);
                    self.enemies.push(Enemy { cell: c, prev: c, mv: iv, age: 0.0, kind, hp, stun: 0.0, shoot: rnd(1.5, 3.0), flash: 0.0 });
                    let p = w3(cc(c), 0.05);
                    self.ring(p, 0.9, 2.6, col(0.78, 0.9, 0.55, 1.0), 1);
                    break;
                }
            }
        }

        // enemy behaviour
        let ivs = [self.enemy_interval(EKind::Wisp), self.enemy_interval(EKind::Bat), self.enemy_interval(EKind::Golem)];
        let mut new_spores: Vec<(Vec3, Vec3)> = vec![];
        {
            let blocked = &self.blocked;
            for e in &mut self.enemies {
                e.age += edt;
                e.flash = (e.flash - dt).max(0.0);
                if e.stun > 0.0 {
                    e.stun -= edt;
                    continue;
                }
                match e.kind {
                    EKind::Turret => {
                        e.shoot -= edt;
                        let dist = (cc(e.cell) - cc(head)).length();
                        if e.shoot <= 0.0 && e.age > 1.0 && dist < 16.0 {
                            e.shoot = rnd(2.2, 3.2);
                            let from = w3(cc(e.cell), 0.95);
                            let to = w3(cc(head), 0.6);
                            let d = (to - from).normalize_or_zero();
                            new_spores.push((from + d * 0.5, d));
                        }
                    }
                    k => {
                        let iv = match k {
                            EKind::Wisp => ivs[0],
                            EKind::Bat => ivs[1],
                            _ => ivs[2],
                        };
                        e.mv -= edt;
                        if e.mv <= 0.0 {
                            e.mv += iv;
                            e.prev = e.cell;
                            let d = head - e.cell;
                            let toward_p = match k {
                                EKind::Wisp => 0.6,
                                EKind::Bat => 0.35,
                                _ => 1.0,
                            };
                            let mut step = if rnd(0.0, 1.0) < toward_p {
                                if d.x.abs() > d.y.abs() {
                                    ivec2(d.x.signum(), 0)
                                } else {
                                    ivec2(0, d.y.signum())
                                }
                            } else {
                                [ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1)][rand::gen_range(0, 4) as usize]
                            };
                            let ok = |n: IVec2| {
                                n.x >= 0 && n.y >= 0 && n.x < cols && n.y < rows && (k != EKind::Golem || !blocked[(n.y * cols + n.x) as usize])
                            };
                            let mut n = e.cell + step;
                            if !ok(n) && k == EKind::Golem {
                                step = if step.x != 0 { ivec2(0, d.y.signum()) } else { ivec2(d.x.signum(), 0) };
                                n = e.cell + step;
                            }
                            if ok(n) && n != e.cell {
                                e.cell = n;
                            }
                        }
                    }
                }
            }
        }
        for (p, d) in new_spores {
            self.spores.push(Spore { pos: p, dir: d, life: 4.0 });
            self.burst(p, 0.3, 6, 2.0, 0.0, 2);
            play(&snd.spit, 0.5);
        }
        self.check_enemy_hits(snd);

        // rolling boulders
        for b in &mut self.boulders {
            let len = (b.b - b.a).as_vec2().length().max(1.0);
            b.t += b.dir * b.spd / len * edt;
            if b.t > 1.0 {
                b.t = 1.0;
                b.dir = -1.0;
            } else if b.t < 0.0 {
                b.t = 0.0;
                b.dir = 1.0;
            }
        }
        let mut hit_at: Option<Vec3> = None;
        for b in &self.boulders {
            let p = boulder_pos(b);
            let c = ivec2(p.x.floor() as i32, p.y.floor() as i32);
            if self.snake.contains(&c) {
                hit_at = Some(w3(p, 0.5));
                break;
            }
        }
        if let Some(p) = hit_at {
            self.damage_cat(p, snd);
        }

        // spores
        let mut spore_hit: Option<Vec3> = None;
        let mut spore_dead: Vec<Vec3> = vec![];
        {
            let blocked = &self.blocked;
            let snake = &self.snake;
            for s in &mut self.spores {
                s.pos += s.dir * 5.5 * dt;
                s.life -= dt;
                let c = ivec2(s.pos.x.floor() as i32, s.pos.z.floor() as i32);
                let out = c.x < 0 || c.y < 0 || c.x >= cols || c.y >= rows;
                if out || blocked[(c.y * cols + c.x) as usize] {
                    s.life = 0.0;
                    spore_dead.push(s.pos);
                } else if snake.contains(&c) {
                    s.life = 0.0;
                    spore_hit = Some(s.pos);
                }
            }
        }
        self.spores.retain(|s| s.life > 0.0);
        for p in spore_dead {
            self.burst(p, 0.3, 8, 2.5, 2.0, 2);
        }
        if let Some(p) = spore_hit {
            self.burst(p, 0.3, 14, 3.5, 2.0, 2);
            self.damage_cat(p, snd);
        }

        // projectiles
        let epos: Vec<Vec2> = self.enemies.iter().map(|e| self.enemy_world(e)).collect();
        let mut hits: Vec<usize> = vec![];
        {
            let blocked = &self.blocked;
            for b in &mut self.bolts {
                b.pos += b.dir * 16.0 * dt;
                b.life -= dt;
                let c = ivec2(b.pos.x.floor() as i32, b.pos.z.floor() as i32);
                if c.x < 0 || c.y < 0 || c.x >= cols || c.y >= rows || blocked[(c.y * cols + c.x) as usize] {
                    b.life = 0.0;
                    continue;
                }
                for i in 0..epos.len() {
                    if !hits.contains(&i) && (epos[i] - vec2(b.pos.x, b.pos.z)).length() < 0.8 {
                        hits.push(i);
                        b.life = 0.0;
                        break;
                    }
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
        hits.sort_unstable_by(|a, b| b.cmp(a));
        for i in hits {
            if i < self.enemies.len() {
                self.damage_enemy(i, 1, snd);
            }
        }
        for z in &mut self.zaps {
            z.age += dt;
        }
        self.zaps.retain(|z| z.age < 0.35);

        // portal sparks
        let mut sparks: Vec<(Vec3, f32)> = vec![];
        for (i, (a, b)) in self.tunnels.iter().enumerate() {
            let hue = [0.5, 0.1, 0.85, 0.3][i % 4];
            for e in [a, b] {
                if rnd(0.0, 1.0) < 0.3 {
                    sparks.push((w3(cc(*e), 0.1), hue));
                }
            }
        }
        for (p, h) in sparks {
            self.burst(p, h, 1, 0.8, 0.0, 4);
        }
        if let Some(e) = self.exit {
            if rnd(0.0, 1.0) < 0.6 {
                let c = cc(e);
                let a = rnd(0.0, TAU);
                self.burst(vec3(c.x + a.cos() * 0.8, 0.1, c.y + a.sin() * 0.8), 0.13, 1, 1.0, 0.0, 4);
            }
        }
    }

    fn step_once(&mut self, snd: &Sounds) {
        if !self.queue.is_empty() {
            self.dir = self.queue.remove(0);
        }
        if self.magnet > 0.0 {
            let h = self.snake[0];
            self.mouse = self.pull(self.mouse, h);
            self.mouse_prev = self.mouse;
            for i in 0..self.pickups.len() {
                if self.pickups[i].kind == Pick::Gem {
                    let c = self.pickups[i].cell;
                    let nc = self.pull(c, h);
                    self.pickups[i].cell = nc;
                    self.pickups[i].prev = nc;
                }
            }
        }
        if self.has(Perk::Aura) && self.magnet <= 0.0 {
            let h = self.snake[0];
            if (self.mouse - h).as_vec2().length() <= 3.5 {
                self.mouse = self.pull(self.mouse, h);
                self.mouse_prev = self.mouse;
            }
        }
        let old = self.snake.clone();
        let mut head = self.snake[0] + self.dir;
        if self.ghost > 0.0 && !self.inb(head) {
            let l = ivec2(self.dir.y, -self.dir.x);
            let r = ivec2(-self.dir.y, self.dir.x);
            for d in [l, r] {
                if self.inb(self.snake[0] + d) {
                    self.dir = d;
                    head = self.snake[0] + d;
                    break;
                }
            }
        }
        let mut tele: Option<(IVec2, IVec2)> = None;
        if self.inb(head) {
            if let Some(ex) = self.tunnel_exit(head) {
                tele = Some((head, ex));
                head = ex;
            }
        }
        let ate = head == self.mouse;
        let pidx = self.pickups.iter().position(|p| p.cell == head);
        let pkind = pidx.map(|i| self.pickups[i].kind);
        let grows = ate || pkind.map_or(false, |k| k.grows()) || self.grow > 0;
        let check_len = if grows { self.snake.len() } else { self.snake.len() - 1 };
        let hit_wall = !self.inb(head);
        let hit_block = self.ghost <= 0.0 && self.is_blocked(head);
        let hit_spike = self.ghost <= 0.0 && self.shield <= 0.0 && self.invuln <= 0.0 && self.spikes.contains(&head) && spike_ext(self.t, head) > 0.6;
        let hit_self = self.ghost <= 0.0 && self.snake[..check_len].contains(&head);
        if hit_wall || hit_block || hit_spike || hit_self {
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
        if let Some((a, b)) = tele {
            let hue = self.tunnels.iter().position(|(x, y)| *x == a || *y == a || *x == b || *y == b).map_or(0.5, |i| [0.5, 0.1, 0.85, 0.3][i % 4]);
            for e in [a, b] {
                let p = w3(cc(e), 0.6);
                self.burst(p, hue, 20, 4.0, 1.0, 2);
                self.burst(p, hue, 10, 2.0, 0.0, 4);
                self.ring(vec3(p.x, 0.05, p.z), 0.6, 2.4, col(hue, 0.9, 0.7, 1.0), 1);
            }
            self.shake = self.shake.max(0.2);
            play(&snd.portal, 0.8);
        }
        let hp = w3(cc(head), 0.5);
        if ate {
            self.on_eat(hp, Eat::Mouse, snd);
        }
        if let Some(i) = pidx {
            let pk = self.pickups.remove(i);
            self.collect(pk.kind, hp, snd);
        }
        self.check_enemy_hits(snd);
        if self.exit == Some(head) {
            self.pending_level = true;
        }
        if self.pending_level {
            self.pending_level = false;
            self.begin_perk(snd);
        }
    }

    fn update_camera(&mut self, dt: f32) {
        let head = w3(self.last_head, 0.3);
        let (cx, cz) = (self.fcx(), self.fcz());
        let f = (self.cols as f32 / 28.0).max(self.rows as f32 / 20.0);
        let (pos, target, up, fov) = if self.state == State::Menu {
            let a = self.t * 0.12;
            (vec3(cx + a.cos() * 24.0 * f, 12.0 * f, cz + a.sin() * 18.0 * f), vec3(cx, 0.0, cz), Vec3::Y, 55f32.to_radians())
        } else {
            match self.cam_mode {
                0 => {
                    let target_yaw = (self.dir.y as f32).atan2(self.dir.x as f32);
                    self.cam_yaw += angdiff(self.cam_yaw, target_yaw) * (1.0 - (-dt * 3.0).exp());
                    let fw = vec3(self.cam_yaw.cos(), 0.0, self.cam_yaw.sin());
                    (head - fw * 5.2 + vec3(0.0, 4.2, 0.0), head + fw * 3.5, Vec3::Y, 64f32.to_radians())
                }
                1 => (vec3(cx, 19.0 * f, cz + 18.0 * f), vec3(cx, 0.0, cz + 1.0), Vec3::Y, 58f32.to_radians()),
                _ => (vec3(cx, 27.0 * f, cz + 0.01), vec3(cx, 0.0, cz), vec3(0.0, 0.0, -1.0), 52f32.to_radians()),
            }
        };
        let k = 1.0 - (-dt * if self.cam_mode == 0 && self.state != State::Menu { 8.0 } else { 3.5 }).exp();
        self.cam.pos = self.cam.pos.lerp(pos, k);
        self.cam.target = self.cam.target.lerp(target, k);
        self.cam.up = up;
        let kick_t = if self.sprinting && self.state == State::Playing { 7.0 } else { 0.0 };
        self.fov_kick = lerpf(self.fov_kick, kick_t, 1.0 - (-dt * 6.0).exp());
        self.cam.fovy = lerpf(self.cam.fovy, fov + self.fov_kick.to_radians(), k);
    }

    fn update(&mut self, dt: f32, snd: &Sounds) {
        self.t += dt;
        if self.state != State::Playing {
            self.danger = lerpf(self.danger, 0.0, 1.0 - (-dt * 1.5).exp());
        }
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
        let (mx, mz) = (self.cols as f32 + 6.0, self.rows as f32 + 6.0);
        for m in &mut self.motes {
            m.pos += m.vel * dt;
            m.pos.x += (self.t * 0.6 + m.ph).sin() * 0.4 * dt;
            m.pos.y += (self.t * 0.8 + m.ph * 2.0).cos() * 0.25 * dt;
            m.pos.y = m.pos.y.clamp(0.25, 4.5);
            if m.pos.x < -6.0 {
                m.pos.x = mx;
            }
            if m.pos.x > mx {
                m.pos.x = -6.0;
            }
            if m.pos.z < -6.0 {
                m.pos.z = mz;
            }
            if m.pos.z > mz {
                m.pos.z = -6.0;
            }
        }

        if is_key_pressed(KeyCode::M) {
            self.music_on = !self.music_on;
        }
        if is_key_pressed(KeyCode::Minus) {
            set_mus_vol((mus_vol() - 0.1).max(0.0));
        }
        if is_key_pressed(KeyCode::Equal) {
            set_mus_vol((mus_vol() + 0.1).min(1.0));
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            set_sfx_vol((sfx_vol() - 0.1).max(0.0));
        }
        if is_key_pressed(KeyCode::RightBracket) {
            set_sfx_vol((sfx_vol() + 0.1).min(1.0));
        }
        if is_key_pressed(KeyCode::Tab) {
            self.minimap = !self.minimap;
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
                let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                let want = shift && self.stamina > 4.0 && self.freeze <= 0.0;
                if want && !self.sprinting {
                    play(&snd.sprint, 0.5);
                }
                self.sprinting = want;
                let smax = self.stamina_max();
                if self.sprinting {
                    self.stamina = (self.stamina - 45.0 * dt).max(0.0);
                    self.regen_delay = 0.8;
                    if self.stamina <= 0.0 {
                        self.sprinting = false;
                    }
                } else {
                    self.regen_delay -= dt;
                    if self.regen_delay <= 0.0 {
                        let rate = if self.has(Perk::Stamina) { 28.0 } else { 17.0 };
                        self.stamina = (self.stamina + rate * dt).min(smax);
                    }
                }
                self.update_danger(dt);
                if self.lives == 1 {
                    self.heart_t -= dt;
                    if self.heart_t <= 0.0 {
                        self.heart_t = 1.1;
                        play(&snd.heart, 0.55);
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
                if self.freeze > 0.0 {
                    self.freeze -= dt;
                } else {
                    if is_key_pressed(KeyCode::Space) {
                        self.fire(snd);
                    }
                    self.update_world(dt, snd);
                    self.timer += dt;
                    while self.timer >= self.cur_step() && self.state == State::Playing {
                        self.timer -= self.cur_step();
                        self.step_once(snd);
                    }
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
            State::Perk => {
                let n = self.perk_choices.len();
                if n > 0 {
                    if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                        self.perk_sel = (self.perk_sel + n - 1) % n;
                        play(&snd.tick, 0.6);
                    }
                    if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                        self.perk_sel = (self.perk_sel + 1) % n;
                        play(&snd.tick, 0.6);
                    }
                    for (k, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].iter().enumerate() {
                        if is_key_pressed(*key) && k < n {
                            self.choose_perk(k, snd);
                            return;
                        }
                    }
                    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                        let i = self.perk_sel;
                        self.choose_perk(i, snd);
                        return;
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
            self.last_head = vec2(self.fcx(), self.fcz());
        }
        self.update_camera(dt);
    }

    // ---------- drawing ----------
    fn menu_points(&self) -> Vec<Vec2> {
        (0..34)
            .map(|i| {
                let tt = self.t * 0.8 - i as f32 * 0.15;
                vec2(self.fcx() + (tt * 0.7).cos() * 10.5, self.fcz() + (tt * 1.1).sin() * 7.0)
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
        let light = Light { cam_pos: cam.pos, point_pos: head3 + vec3(0.0, 1.6, 0.0), point_col: c3(mgc), magic_col: c3(mgc), fog_col: c3(col(theme, 0.5, 0.03, 1.0)) };

        // ---- pass A: lit world ----
        g.use_lit(&light);
        g.plain_quad(vec3(self.fcx(), -0.03, self.fcz()), 120.0, col(theme, 0.4, 0.035, 1.0));
        g.floor_quad(self.cols as f32, self.rows as f32, col(theme, 0.38, 0.62, 1.0));
        let wall = col(theme, 0.3, 0.22, 1.0);
        let (cw, rw) = (self.cols as f32, self.rows as f32);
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
        for b in &self.blocks {
            let hh = 0.55 + 0.35 * hash(b.x * 3, b.y * 7);
            let c = cc(*b);
            g.cuboid(vec3(c.x, hh * 0.5, c.y), vec3(0.94, hh, 0.94), col(theme + 0.02 * hash(b.x, b.y), 0.28, 0.17 + 0.08 * hash(b.x * 2, b.y), 1.0));
            g.cuboid(vec3(c.x, hh + 0.05, c.y), vec3(1.0, 0.1, 1.0), col(theme, 0.3, 0.3, 1.0));
            if hash(b.x * 5, b.y * 11) > 0.5 {
                g.crystal(vec3(c.x, hh + 0.38 + 0.05 * (t * 2.0 + c.x).sin(), c.y), 0.16, t + c.x, col(mg, 0.8, 0.6, 1.0));
            }
        }
        for sp in &self.spikes {
            let e = spike_ext(t, *sp);
            let c = cc(*sp);
            g.cuboid(vec3(c.x, 0.03, c.y), vec3(0.92, 0.06, 0.92), col(0.0, 0.1, 0.12, 1.0));
            let hh = 0.8 * e + 0.05;
            for (dx, dz) in [(-0.25f32, -0.25f32), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25), (0.0, 0.0)] {
                let base = vec3(c.x + dx, 0.06, c.y + dz);
                let r = 0.12;
                let (a, b2, c2, d) = (base + vec3(-r, 0.0, -r), base + vec3(r, 0.0, -r), base + vec3(r, 0.0, r), base + vec3(-r, 0.0, r));
                let tip = base + vec3(0.0, hh, 0.0);
                g.tris(&[[a, b2, tip], [b2, c2, tip], [c2, d, tip], [d, a, tip]], col(0.0, 0.1, 0.72, 1.0));
            }
        }
        for (i, (a, b)) in self.tunnels.iter().enumerate() {
            let hue = [0.5, 0.1, 0.85, 0.3][i % 4];
            for end in [a, b] {
                let c = cc(*end);
                for k in 0..10 {
                    let ang = k as f32 * TAU / 10.0;
                    g.cuboid(vec3(c.x + ang.cos() * 0.56, 0.14, c.y + ang.sin() * 0.56), vec3(0.2, 0.28, 0.2), col(theme, 0.3, 0.3, 1.0));
                }
                g.crystal(vec3(c.x - 0.45, 0.8, c.y), 0.12, t * 1.5, col(hue, 0.9, 0.6, 1.0));
                g.crystal(vec3(c.x + 0.45, 0.8, c.y), 0.12, -t * 1.5, col(hue, 0.9, 0.6, 1.0));
            }
        }
        if let Some(e) = self.exit {
            let c = cc(e);
            let gold = col(0.12, 0.85, 0.5, 1.0);
            g.cuboid(vec3(c.x - 0.75, 1.0, c.y), vec3(0.34, 2.0, 0.34), gold);
            g.cuboid(vec3(c.x + 0.75, 1.0, c.y), vec3(0.34, 2.0, 0.34), gold);
            g.cuboid(vec3(c.x, 2.1, c.y), vec3(1.84, 0.3, 0.38), gold);
            g.crystal(vec3(c.x, 2.65 + 0.1 * (t * 2.0).sin(), c.y), 0.22, t, col(0.13, 0.9, 0.65, 1.0));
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
            g.decal(&g.glow, w3(self.mouse_world(), 0.02), 0.5, 0.0, shadow);
            for p in &self.pickups {
                g.decal(&g.glow, w3(pickup_pos(p), 0.02), 0.5, 0.0, shadow);
            }
            for e in &self.enemies {
                g.decal(&g.glow, w3(self.enemy_world(e), 0.02), 0.6, 0.0, shadow);
            }
            for b in &self.boulders {
                g.decal(&g.glow, w3(boulder_pos(b), 0.02), 0.8, 0.0, shadow);
            }
        }

        // ---- pass C: lit objects ----
        g.use_lit(&light);
        if self.state != State::Menu {
            let mc = self.mouse_world();
            let away = mc - head2;
            let fear = ((6.0 - away.length()) / 6.0).clamp(0.0, 1.0);
            draw_mouse(g, mc, t, self.mouse_age, away, fear, false);
            for p in &self.pickups {
                draw_pickup(g, p, t, pickup_pos(p), head2);
            }
            for e in &self.enemies {
                let ep = self.enemy_world(e);
                let sp = ease_out_back((e.age / 0.8).min(1.0));
                draw_enemy(g, e, ep, t, sp, head2);
            }
            for b in &self.boulders {
                draw_boulder(g, b);
            }
            for s in &self.spores {
                g.ball(s.pos, 0.17, col(0.3, 0.85, 0.55, 1.0));
            }
        }
        let look = if self.state == State::Menu { vec2(self.fcx(), self.fcz()) } else { self.mouse_world() };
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
        g.sprite(&g.glow, &cam, vec3(self.fcx() - 6.0, 16.0, -40.0), 26.0, 26.0, col(0.6, 0.5, 0.85, 0.30));
        for i in 0..110 {
            let a = hash(i, 11) * TAU;
            let e = 0.15 + hash(i, 12) * 1.2;
            let p = vec3(self.fcx() + a.cos() * e.cos() * 80.0, 8.0 + e.sin() * 60.0, self.fcz() + a.sin() * e.cos() * 80.0 - 20.0);
            let tw = ((t * 2.0 + hash(i, 13) * 20.0).sin() * 0.5 + 0.5).powi(2);
            g.sprite(&g.star, &cam, p, 1.3, 1.3, Color::new(1.0, 1.0, 1.0, 0.25 + 0.7 * tw));
        }
        let ak = 0.5 + (self.aurora / 1.0).min(1.5) * 1.2;
        let n_aur = ((self.cols as f32 + 30.0) / 1.5) as i32;
        for i in 0..n_aur {
            let x = -14.0 + i as f32 * 1.5;
            let h = 7.0 + (x * 0.2 + t * 0.7).sin() * 2.5 + (x * 0.5 - t).sin();
            let hue = 0.35 + i as f32 / n_aur as f32 * 0.45 + t * 0.02;
            g.beam(&g.glow, &cam, vec3(x, 1.0 + (x * 0.15 + t * 0.5).sin(), -13.0 + (x * 0.3 + t * 0.4).sin() * 1.5), 3.2, h, col(hue, 0.9, 0.55, 0.10 * ak));
        }
        // floor magic
        let center = vec3(self.fcx(), 0.03, self.fcz());
        let near = 1.0 - ((head2 - vec2(self.fcx(), self.fcz())).length() / 12.0).min(1.0);
        let a = 0.14 + 0.18 * near + 0.45 * self.border_pulse;
        g.decal(&g.rune, center, 9.2, t * 0.12, col(mg, 0.8, 0.62, a));
        g.decal(&g.rune, center + vec3(0.0, 0.002, 0.0), 5.2, -t * 0.2, col(mg, 0.8, 0.68, a * 0.9));
        g.decal(&g.glow, center + vec3(0.0, 0.004, 0.0), 11.0, 0.0, col(mg, 0.8, 0.5, 0.05 + 0.08 * self.border_pulse));
        g.decal(&g.glow, head3 + vec3(0.0, 0.02, 0.0), 3.6, 0.0, col(mg, 0.7, 0.6, 0.22));
        for k in 0..7 {
            let kf = k as f32;
            let p = vec3(self.cols as f32 * (0.5 + 0.5 * (t * 0.05 + kf * 1.7).sin()), 0.5, self.rows as f32 * (0.5 + 0.5 * (t * 0.04 + kf * 2.3).cos()));
            g.decal(&g.glow, p, 4.5 + kf * 0.8, 0.0, col(mg + kf * 0.02, 0.7, 0.5, 0.05));
        }
        for cy in 0..self.rows {
            for cx in 0..self.cols {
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
        let nstud = 2 * (self.cols + self.rows);
        for k in 0..nstud {
            let f = k as f32;
            let (x, z) = if k < self.cols {
                (f + 0.5, 0.0)
            } else if k < self.cols + self.rows {
                (cw, (f - self.cols as f32) + 0.5)
            } else if k < 2 * self.cols + self.rows {
                (cw - (f - (self.cols + self.rows) as f32) - 0.5, rw)
            } else {
                (0.0, rw - (f - (2 * self.cols + self.rows) as f32) - 0.5)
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
            let mc = self.mouse_world();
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
            enemy_glow(g, &cam, e, ep, t, sp, head2);
        }
        for s in &self.spores {
            g.sprite(&g.glow, &cam, s.pos, 0.9, 0.9, col(0.3, 0.9, 0.55, 0.6));
            g.sprite(&g.star, &cam, s.pos, 0.35, 0.35, Color::new(0.9, 1.0, 0.9, 0.9));
        }
        for b in &self.boulders {
            g.decal(&g.glow, w3(boulder_pos(b), 0.03), 1.0, 0.0, col(0.05, 0.6, 0.5, 0.25));
        }
        for sp in &self.spikes {
            let e = spike_ext(t, *sp);
            let c = cc(*sp);
            let warn = spike_warn(t, *sp);
            let a = if e > 0.05 {
                0.35 * e
            } else if warn {
                0.18 + 0.15 * (t * 14.0).sin().abs()
            } else {
                0.05
            };
            g.decal(&g.glow, w3(c, 0.04), 0.9, 0.0, col(0.0, 0.9, 0.5, a));
            if e > 0.5 {
                g.sprite(&g.glow, &cam, w3(c, 0.5), 1.2, 1.2, col(0.0, 0.9, 0.55, 0.25));
            }
        }
        for (i, (a, b)) in self.tunnels.iter().enumerate() {
            let hue = [0.5, 0.1, 0.85, 0.3][i % 4];
            let (pa, pb) = (cc(*a), cc(*b));
            let n = ((pb - pa).length() / 0.9) as i32;
            for k in 0..n {
                let f = (k as f32 + (t * 0.8) % 1.0) / n.max(1) as f32;
                let p = pa + (pb - pa) * f;
                g.sprite(&g.glow, &cam, w3(p, 0.08), 0.3, 0.3, col(hue, 0.8, 0.65, 0.18));
            }
            for end in [a, b] {
                let c = cc(*end);
                g.decal(&g.rune, w3(c, 0.035), 0.85, t * 2.5, col(hue, 0.9, 0.65, 0.8));
                g.decal(&g.rune, w3(c, 0.036), 0.55, -t * 3.5, col(hue, 0.9, 0.75, 0.7));
                g.decal(&g.glow, w3(c, 0.04), 1.4, 0.0, col(hue, 0.9, 0.55, 0.35));
                g.beam(&g.glow, &cam, w3(c, 0.0), 0.9, 3.5, col(hue, 0.8, 0.65, 0.16));
                g.sprite(&g.glow, &cam, w3(c, 0.7), 1.4, 1.4, col(hue, 0.8, 0.7, 0.3));
            }
        }
        if let Some(e) = self.exit {
            let c = cc(e);
            let pulse = 0.5 + 0.5 * (t * 3.0).sin();
            g.beam(&g.glow, &cam, w3(c, 0.0), 1.8, 10.0, col(0.13, 0.8, 0.7, 0.18 + 0.1 * pulse));
            g.decal(&g.rune, w3(c, 0.04), 1.7, t * 1.2, col(0.13, 0.9, 0.7, 0.9));
            g.decal(&g.rune, w3(c, 0.045), 1.0, -t * 2.0, col(0.13, 0.9, 0.85, 0.8));
            g.decal(&g.glow, w3(c, 0.05), 3.2, 0.0, col(0.13, 0.9, 0.55, 0.3 + 0.2 * pulse));
            g.sprite(&g.glow, &cam, w3(c, 1.2), 4.5, 4.5, col(0.13, 0.9, 0.7, 0.25 + 0.15 * pulse));
            g.sprite(&g.star, &cam, w3(c, 1.2), 1.8 + 0.5 * pulse, 1.8 + 0.5 * pulse, Color::new(1.0, 1.0, 0.85, 0.85));
        }
        for b in &self.blocks {
            if hash(b.x * 5, b.y * 11) > 0.5 {
                let hh = 0.55 + 0.35 * hash(b.x * 3, b.y * 7);
                g.sprite(&g.glow, &cam, w3(cc(*b), hh + 0.4), 0.8, 0.8, col(mg, 0.8, 0.65, 0.4));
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
        if self.state == State::Playing {
            let mp = self.mouse_world();
            let sp = cam.project(w3(mp, 1.1));
            let a = 0.6 + 0.4 * (t * 6.0).sin();
            let c = Color::new(1.0, 1.0, 1.0, a);
            match sp {
                Some(sp) if sp.x > 50.0 && sp.x < SW - 50.0 && sp.y > HUD + 30.0 && sp.y < SH - 70.0 => {
                    draw_triangle(vec2(sp.x - 9.0, sp.y - 34.0), vec2(sp.x + 9.0, sp.y - 34.0), vec2(sp.x, sp.y - 16.0), Color::new(0.0, 0.0, 0.0, 0.5));
                    draw_triangle(vec2(sp.x - 7.0, sp.y - 32.0), vec2(sp.x + 7.0, sp.y - 32.0), vec2(sp.x, sp.y - 18.0), c);
                }
                other => {
                    let center = vec2(SW / 2.0, SH / 2.0 + 20.0);
                    let target = other.unwrap_or(center + vec2(0.0, 300.0));
                    let d = (target - center).try_normalize().unwrap_or(vec2(0.0, 1.0));
                    let sx = (SW / 2.0 - 60.0) / d.x.abs().max(0.001);
                    let sy = (SH / 2.0 - 110.0) / d.y.abs().max(0.001);
                    let pos = center + d * sx.min(sy);
                    let perp = vec2(-d.y, d.x);
                    draw_triangle(pos + d * 20.0, pos - d * 10.0 + perp * 12.0, pos - d * 10.0 - perp * 12.0, c);
                    text_c("MOUSE", pos.x, pos.y + 34.0, 18.0, c);
                }
            }
        }
        if let Some(e) = self.exit {
            let wp = w3(cc(e), 3.0);
            let gold = col(0.13, 0.9, 0.75, 0.6 + 0.4 * (t * 5.0).sin().abs());
            let center = vec2(SW / 2.0, SH / 2.0 + 20.0);
            match cam.project(wp) {
                Some(sp) if sp.x > 50.0 && sp.x < SW - 50.0 && sp.y > HUD + 30.0 && sp.y < SH - 70.0 => {
                    text_c("EXIT", sp.x + 2.0, sp.y + 2.0, 30.0, Color::new(0.0, 0.0, 0.0, 0.6));
                    text_c("EXIT", sp.x, sp.y, 30.0, gold);
                }
                other => {
                    let target = other.unwrap_or(center + vec2(0.0, -300.0));
                    let d = (target - center).try_normalize().unwrap_or(vec2(0.0, -1.0));
                    let sx = (SW / 2.0 - 60.0) / d.x.abs().max(0.001);
                    let sy = (SH / 2.0 - 110.0) / d.y.abs().max(0.001);
                    let pos = center + d * sx.min(sy);
                    let perp = vec2(-d.y, d.x);
                    draw_triangle(pos + d * 22.0, pos - d * 10.0 + perp * 14.0, pos - d * 10.0 - perp * 14.0, gold);
                    text_c("EXIT", pos.x, pos.y + 36.0, 20.0, gold);
                }
            }
        }
        if self.sprinting && self.state == State::Playing {
            let center = vec2(SW / 2.0, SH / 2.0);
            for _ in 0..18 {
                let a = rnd(0.0, TAU);
                let d = vec2(a.cos(), a.sin());
                let r0 = rnd(260.0, 480.0);
                draw_line(center.x + d.x * r0, center.y + d.y * r0, center.x + d.x * (r0 + rnd(40.0, 120.0)), center.y + d.y * (r0 + rnd(40.0, 120.0)), 2.0, Color::new(1.0, 1.0, 1.0, 0.12));
            }
        }
        for e in &self.enemies {
            if e.kind == EKind::Golem || e.kind == EKind::Turret {
                let maxhp: i32 = if e.kind == EKind::Golem { 4 } else { 3 };
                if let Some(sp) = cam.project(w3(self.enemy_world(e), if e.kind == EKind::Golem { 2.1 } else { 1.7 })) {
                    for i in 0..maxhp {
                        let x = sp.x - maxhp as f32 * 7.0 + i as f32 * 14.0;
                        draw_rectangle(x, sp.y, 10.0, 6.0, if i < e.hp { col(0.0, 0.8, 0.55, 1.0) } else { Color::new(0.2, 0.2, 0.2, 0.6) });
                    }
                }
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
        if self.lives == 1 && self.state == State::Playing {
            let a = 0.10 + 0.10 * (t * 6.0).sin().abs();
            g.use_add();
            for i in 0..6 {
                let inset = i as f32 * 10.0;
                draw_rectangle_lines(inset, inset, SW - inset * 2.0, SH - inset * 2.0, 12.0, Color::new(1.0, 0.1, 0.1, a * (1.0 - i as f32 / 6.0)));
            }
            g.use_plain();
        }
        self.draw_hud(g);
        self.draw_overlays(g);
    }

    fn draw_hud(&self, g: &Gfx) {
        if self.minimap && matches!(self.state, State::Playing | State::Paused | State::Perk) {
            self.draw_minimap();
        }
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
        draw_text("LIVES", x0 + 345.0, 24.0, 16.0, lab);
        for i in 0..self.lives.max(0) {
            draw_paw_icon(x0 + 352.0 + i as f32 * 17.0, 40.0, 6.5, col(0.97, 0.8, 0.65, 1.0));
        }
        for i in 0..self.quota() {
            let done = i < self.level_mice;
            draw_rectangle(x0 + 345.0 + i as f32 * 9.0, 52.0, 7.0, 5.0, if done { col(0.13, 0.9, 0.65, 1.0) } else { Color::new(1.0, 1.0, 1.0, 0.2) });
        }
        draw_text("BEST", x0 + 250.0, 24.0, 18.0, lab);
        draw_text(&format!("{}", self.high.max(self.score)), x0 + 250.0, 54.0, 34.0, col(mg + 0.1, 0.7, 0.78, 1.0));
        let cx = SW - 170.0;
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
            let sm = self.stamina_max();
            draw_rectangle(20.0, SH - 88.0, 320.0, 14.0, Color::new(0.0, 0.0, 0.06, 0.6));
            draw_rectangle(20.0, SH - 88.0, 320.0 * (self.stamina / sm).clamp(0.0, 1.0), 14.0, if self.sprinting { col(0.13, 0.9, 0.6, 1.0) } else { col(0.4, 0.6, 0.55, 0.9) });
            draw_text("SPRINT  (SHIFT)", 26.0, SH - 77.0, 14.0, WHITE);
            text_c(&format!("LEVEL {}  -  {}", self.level, self.level_name), SW / 2.0, SH - 56.0, 20.0, Color::new(1.0, 1.0, 1.0, 0.4));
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

    fn draw_minimap(&self) {
        let s = (170.0 / self.cols as f32).min(120.0 / self.rows as f32);
        let (w, h) = (self.cols as f32 * s, self.rows as f32 * s);
        let (x0, y0) = (SW - w - 16.0, HUD + 12.0);
        draw_rectangle(x0 - 5.0, y0 - 5.0, w + 10.0, h + 10.0, Color::new(0.0, 0.0, 0.06, 0.6));
        draw_rectangle_lines(x0 - 5.0, y0 - 5.0, w + 10.0, h + 10.0, 2.0, col(self.magic(), 0.7, 0.6, 0.8));
        let dot = |c: Vec2, r: f32, color: Color| draw_circle(x0 + c.x * s, y0 + c.y * s, r.max(1.2), color);
        for b in &self.blocks {
            draw_rectangle(x0 + b.x as f32 * s, y0 + b.y as f32 * s, s.max(1.5), s.max(1.5), col(self.theme(), 0.3, 0.45, 1.0));
        }
        for sp in &self.spikes {
            let on = spike_ext(self.t, *sp) > 0.5;
            dot(cc(*sp), s * 0.45, if on { col(0.0, 0.9, 0.55, 1.0) } else { col(0.0, 0.5, 0.3, 0.7) });
        }
        for (i, (a, b)) in self.tunnels.iter().enumerate() {
            let hue = [0.5, 0.1, 0.85, 0.3][i % 4];
            dot(cc(*a), s * 0.6, col(hue, 0.9, 0.6, 1.0));
            dot(cc(*b), s * 0.6, col(hue, 0.9, 0.6, 1.0));
        }
        for b in &self.boulders {
            dot(boulder_pos(b), s * 0.7, Color::new(0.7, 0.6, 0.5, 1.0));
        }
        for p in &self.pickups {
            dot(pickup_pos(p), s * 0.55, col(p.kind.hue(), 0.9, 0.65, 1.0));
        }
        if let Some(e) = self.exit {
            let c = cc(e);
            let pr = s * (1.6 + 0.6 * (self.t * 4.0).sin().abs());
            draw_circle_lines(x0 + c.x * s, y0 + c.y * s, pr, 2.0, col(0.13, 0.9, 0.7, 1.0));
            dot(c, s * 0.8, col(0.13, 0.9, 0.7, 1.0));
        }
        dot(self.mouse_world(), s * 0.6, WHITE);
        for e in &self.enemies {
            dot(self.enemy_world(e), s * if e.kind == EKind::Golem { 1.0 } else { 0.7 }, col(0.0, 0.9, 0.55, 1.0));
        }
        for (i, c) in self.snake.iter().enumerate() {
            dot(cc(*c), if i == 0 { s * 0.9 } else { s * 0.5 }, if i == 0 { col(0.08, 0.95, 0.7, 1.0) } else { col(0.08, 0.9, 0.55, 0.9) });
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
                text_c("Arrows / WASD: steer   SHIFT: sprint   SPACE: fire   C: camera   TAB: minimap   P: pause", cx, cy + 105.0, 22.0, Color::new(1.0, 1.0, 1.0, 0.65));
                text_c(
                    "Catch the fleeing mice  |  fill the quota to open the exit  |  3 lives, a perk every level",
                    cx,
                    cy + 135.0,
                    20.0,
                    col(mg, 0.6, 0.8, 0.9),
                );
                if !self.scores.is_empty() {
                    text_c("HIGH SCORES", cx, cy + 185.0, 22.0, col(mg, 0.6, 0.8, 0.9));
                    for (i, sc) in self.scores.iter().enumerate() {
                        text_c(&format!("{}.   {}", i + 1, sc), cx, cy + 210.0 + i as f32 * 22.0, 20.0, Color::new(1.0, 1.0, 1.0, 0.75));
                    }
                }
            }
            State::Paused => {
                draw_rectangle(0.0, HUD, SW, SH, Color::new(0.0, 0.0, 0.05, 0.6));
                text_c("TIME STOPS", cx, cy, 80.0, WHITE);
                text_c("press P to resume the spell", cx, cy + 45.0, 26.0, Color::new(1.0, 1.0, 1.0, 0.7));
                text_c(
                    &format!("music {}%  ( - / = )      sfx {}%  ( [ / ] )      M: mute music      TAB: minimap", (mus_vol() * 100.0).round() as i32, (sfx_vol() * 100.0).round() as i32),
                    cx,
                    cy + 95.0,
                    20.0,
                    Color::new(1.0, 1.0, 1.0, 0.6),
                );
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
                    if let Some(r) = self.rank {
                        if !self.new_high {
                            text_c(&format!("HIGH SCORE RANK #{}", r + 1), cx, cy + 100.0, 26.0, col(self.t * 2.0, 0.9, 0.7, k));
                        }
                    }
                    if self.over_t > 0.7 {
                        let a = 0.55 + 0.45 * (self.t * 4.0).sin();
                        text_c("PRESS SPACE TO CAST AGAIN", cx, cy + 125.0, 28.0, Color::new(1.0, 1.0, 1.0, a));
                    }
                }
            }
            State::Perk => {
                draw_rectangle(0.0, HUD, SW, SH, Color::new(0.0, 0.0, 0.06, 0.72));
                g.use_add();
                glow2(g, cx, cy - 150.0, 420.0, col(0.13, 0.8, 0.5, 0.18));
                g.use_plain();
                text_c("LEVEL CLEAR!", cx, cy - 190.0, 80.0, col(0.13, 0.9, 0.75, 1.0));
                text_c(&format!("bonus +{}", self.clear_bonus), cx, cy - 150.0, 30.0, WHITE);
                text_c("choose a perk", cx, cy - 115.0, 26.0, Color::new(1.0, 1.0, 1.0, 0.7));
                let n = self.perk_choices.len();
                let (cw, gap) = (270.0, 30.0);
                let total = n as f32 * cw + (n as f32 - 1.0) * gap;
                for (i, p) in self.perk_choices.iter().enumerate() {
                    let x = cx - total / 2.0 + i as f32 * (cw + gap);
                    let sel = i == self.perk_sel;
                    let lift = if sel { -10.0 + (self.t * 4.0).sin() * 3.0 } else { 0.0 };
                    let y = cy - 90.0 + lift;
                    let hue = p.hue();
                    if sel {
                        g.use_add();
                        glow2(g, x + cw / 2.0, y + 110.0, 230.0, col(hue, 0.9, 0.55, 0.35));
                        g.use_plain();
                    }
                    draw_rectangle(x, y, cw, 230.0, Color::new(0.02, 0.02, 0.1, 0.88));
                    draw_rectangle_lines(x, y, cw, 230.0, if sel { 4.0 } else { 2.0 }, col(hue, 0.9, 0.6, if sel { 1.0 } else { 0.5 }));
                    g.use_add();
                    glow2(g, x + cw / 2.0, y + 60.0, 55.0, col(hue, 0.9, 0.6, 0.6));
                    g.use_plain();
                    draw_circle(x + cw / 2.0, y + 60.0, 24.0, col(hue, 0.9, 0.65, 1.0));
                    text_c(&format!("{}", i + 1), x + cw / 2.0, y + 70.0, 32.0, BLACK);
                    text_c(p.name(), x + cw / 2.0, y + 135.0, 30.0, col(hue, 0.8, 0.8, 1.0));
                    text_c(p.desc(), x + cw / 2.0, y + 175.0, 16.0, Color::new(1.0, 1.0, 1.0, 0.85));
                }
                text_c("press 1 / 2 / 3   or   LEFT / RIGHT + ENTER", cx, cy + 175.0, 22.0, Color::new(1.0, 1.0, 1.0, 0.55 + 0.3 * (self.t * 4.0).sin()));
            }
            State::Playing => {
                if self.freeze > 0.0 {
                    let a = (self.freeze / 0.4).min(1.0);
                    text_c("GET READY", cx, cy + 120.0, 44.0, Color::new(1.0, 1.0, 1.0, 0.6 * a + 0.2));
                }
            }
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

fn boulder_pos(b: &Boulder) -> Vec2 {
    cc(b.a) + (cc(b.b) - cc(b.a)) * b.t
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

fn face(p: Vec2, head: Vec2) -> (Vec3, Vec3) {
    let toward = (head - p).try_normalize().unwrap_or(vec2(1.0, 0.0));
    let fw = vec3(toward.x, 0.0, toward.y);
    (fw, fw.cross(Vec3::Y).normalize_or_zero())
}

fn draw_enemy(g: &Gfx, e: &Enemy, p: Vec2, t: f32, sp: f32, head: Vec2) {
    let flash = e.flash > 0.0;
    match e.kind {
        EKind::Wisp => draw_wisp(g, p, t, sp, head, flash),
        EKind::Bat => draw_bat(g, p, t, sp, head, flash),
        EKind::Golem => draw_golem(g, p, t, sp, head, flash, e.stun),
        EKind::Turret => draw_turret(g, p, t, sp, head, flash, e.shoot),
    }
}

fn draw_wisp(g: &Gfx, p: Vec2, t: f32, sp: f32, head: Vec2, flash: bool) {
    let y = 0.65 + 0.12 * (t * 2.0 + p.x).sin();
    let (fw, rt) = face(p, head);
    let body = if flash { Color::new(1.0, 0.9, 0.9, 1.0) } else { col(0.76, 0.55, 0.22, 1.0) };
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

fn draw_bat(g: &Gfx, p: Vec2, t: f32, sp: f32, head: Vec2, flash: bool) {
    let y = 1.0 + 0.2 * (t * 7.0 + p.x).sin();
    let (fw, rt) = face(p, head);
    let body = if flash { Color::new(1.0, 0.9, 0.9, 1.0) } else { col(0.72, 0.5, 0.25, 1.0) };
    let wing = col(0.74, 0.45, 0.18, 1.0);
    let c = w3(p, y);
    g.ell(c, [rt, Vec3::Y, fw], vec3(0.14, 0.13, 0.2) * sp, body);
    let flap = (t * 20.0).sin() * 0.7;
    for s in [-1.0f32, 1.0] {
        let w = (rt * s * flap.cos() + Vec3::Y * flap.sin()).normalize();
        let nrm = fw.cross(w).normalize_or_zero();
        g.ell(c + w * 0.3 * sp, [w, nrm, fw], vec3(0.32, 0.025, 0.2) * sp, wing);
        g.ell(c + w * 0.55 * sp - fw * 0.05, [w, nrm, fw], vec3(0.2, 0.02, 0.14) * sp, wing);
        g.ball(c + fw * 0.17 * sp + rt * s * 0.06 * sp + Vec3::Y * 0.04, 0.03 * sp, col(0.0, 1.0, 0.6, 1.0));
        g.tris(
            &[[c + Vec3::Y * 0.1 * sp + rt * s * 0.05 * sp + fw * 0.05, c + Vec3::Y * 0.1 * sp + rt * s * 0.1 * sp, c + Vec3::Y * 0.25 * sp + rt * s * 0.08 * sp]],
            body,
        );
    }
}

fn draw_golem(g: &Gfx, p: Vec2, t: f32, sp: f32, head: Vec2, flash: bool, stun: f32) {
    let shake = if stun > 0.0 { (t * 40.0).sin() * 0.03 } else { 0.0 };
    let stone = if flash { Color::new(1.0, 0.9, 0.9, 1.0) } else { col(0.62, 0.1, 0.4, 1.0) };
    let dark = col(0.62, 0.12, 0.28, 1.0);
    let (fw, rt) = face(p, head);
    let c = w3(p, 0.0) + vec3(shake, 0.0, 0.0);
    let walk = (t * 4.0).sin() * 0.08;
    g.cuboid(c + vec3(0.0, 0.75, 0.0) * sp, vec3(0.8, 0.9, 0.6) * sp, stone);
    g.cuboid(c + vec3(0.0, 1.42, 0.0) * sp + fw * 0.05, vec3(0.46, 0.4, 0.46) * sp, stone);
    for s in [-1.0f32, 1.0] {
        g.cuboid(c + (rt * s * 0.55 + vec3(0.0, 0.75, 0.0) + fw * walk * s) * sp, vec3(0.24, 0.75, 0.26) * sp, dark);
        g.cuboid(c + (rt * s * 0.2 + vec3(0.0, 0.2, 0.0) - fw * walk * s) * sp, vec3(0.28, 0.4, 0.3) * sp, dark);
    }
}

fn draw_turret(g: &Gfx, p: Vec2, t: f32, sp: f32, head: Vec2, flash: bool, shoot: f32) {
    let (fw, _) = face(p, head);
    let c = w3(p, 0.0);
    let charge = if shoot < 0.6 { 1.0 - shoot / 0.6 } else { 0.0 };
    g.cylinder(c, 0.2 * sp, 0.7 * sp, col(0.32, 0.6, 0.28, 1.0));
    g.cylinder(c, 0.38 * sp, 0.12 * sp, col(0.32, 0.4, 0.2, 1.0));
    let bulb = if flash { Color::new(1.0, 0.9, 0.9, 1.0) } else { col(0.85, 0.6, 0.4 + 0.1 * charge, 1.0) };
    let bc = c + vec3(0.0, 0.98, 0.0) * sp;
    g.ball(bc, 0.38 * sp * (1.0 + 0.12 * charge), bulb);
    for k in 0..5 {
        let a = t * 0.5 + k as f32 * TAU / 5.0;
        let pd = vec3(a.cos(), 0.0, a.sin());
        g.ell(bc + pd * 0.36 * sp + Vec3::Y * 0.1 * sp, [pd, Vec3::Y, pd.cross(Vec3::Y).normalize_or_zero()], vec3(0.2, 0.08, 0.1) * sp, col(0.3, 0.7, 0.35, 1.0));
    }
    g.ball(bc + fw * 0.33 * sp, 0.15 * sp * (1.0 + charge * 0.5), col(0.3, 0.5, 0.1 + 0.3 * charge, 1.0));
}

fn draw_boulder(g: &Gfx, b: &Boulder) {
    let p = boulder_pos(b);
    let c = w3(p, 0.46);
    g.ball(c, 0.46, col(0.08, 0.2, 0.34, 1.0));
    let d = (cc(b.b) - cc(b.a)).try_normalize().unwrap_or(vec2(1.0, 0.0));
    let fwd = vec3(d.x, 0.0, d.y);
    let len = (b.b - b.a).as_vec2().length().max(1.0);
    let roll = b.t * len / 0.46;
    for k in 0..5 {
        let a = roll + k as f32 * TAU / 5.0;
        let off = (fwd * a.cos() + Vec3::Y * a.sin()) * 0.46;
        g.ball(c + off, 0.1, col(0.08, 0.3, 0.2, 1.0));
    }
}

fn enemy_glow(g: &Gfx, cam: &Cam, e: &Enemy, ep: Vec2, t: f32, sp: f32, head: Vec2) {
    let (fw, rt) = face(ep, head);
    match e.kind {
        EKind::Wisp => {
            let ey = 0.65 + 0.12 * (t * 2.0 + ep.x).sin();
            g.sprite(&g.glow, cam, w3(ep, ey), 1.8 * sp, 1.8 * sp, col(0.0, 0.8, 0.4, 0.28));
            for sd in [-1.0f32, 1.0] {
                let epos = w3(ep, ey + 0.05) + fw * 0.26 * sp + rt * sd * 0.12 * sp;
                g.sprite(&g.glow, cam, epos, 0.34 * sp, 0.34 * sp, col(0.0, 1.0, 0.55, 0.95));
                g.sprite(&g.star, cam, epos, 0.16 * sp, 0.16 * sp, Color::new(1.0, 0.9, 0.9, 0.9));
            }
        }
        EKind::Bat => {
            let y = 1.0 + 0.2 * (t * 7.0 + ep.x).sin();
            let c = w3(ep, y);
            g.sprite(&g.glow, cam, c, 1.3 * sp, 1.3 * sp, col(0.72, 0.8, 0.4, 0.2));
            for sd in [-1.0f32, 1.0] {
                let epos = c + fw * 0.18 * sp + rt * sd * 0.06 * sp + Vec3::Y * 0.04;
                g.sprite(&g.glow, cam, epos, 0.25 * sp, 0.25 * sp, col(0.0, 1.0, 0.55, 0.95));
            }
        }
        EKind::Golem => {
            let hc = w3(ep, 1.45) + fw * 0.26 * sp;
            for sd in [-1.0f32, 1.0] {
                let epos = hc + rt * sd * 0.12 * sp;
                g.sprite(&g.glow, cam, epos, 0.4 * sp, 0.4 * sp, col(0.08, 1.0, 0.6, 0.95));
                g.sprite(&g.star, cam, epos, 0.2 * sp, 0.2 * sp, Color::new(1.0, 1.0, 0.9, 0.9));
            }
            g.sprite(&g.glow, cam, w3(ep, 0.85) + fw * 0.34 * sp, 0.9 * sp, 0.9 * sp, col(0.62, 0.9, 0.6, 0.5 + 0.2 * (t * 3.0).sin()));
            if e.stun > 0.0 {
                for j in 0..3 {
                    let a = t * 6.0 + j as f32 * TAU / 3.0;
                    g.sprite(&g.star, cam, w3(ep, 1.95) + vec3(a.cos() * 0.35, 0.0, a.sin() * 0.35), 0.3, 0.3, col(0.13, 0.8, 0.8, 0.9));
                }
            }
        }
        EKind::Turret => {
            let ch = if e.shoot < 0.6 { 1.0 - e.shoot / 0.6 } else { 0.0 };
            let bc = w3(ep, 0.98) + fw * 0.35 * sp;
            g.sprite(&g.glow, cam, bc, (0.6 + 0.9 * ch) * sp, (0.6 + 0.9 * ch) * sp, col(0.3, 1.0, 0.5, 0.25 + 0.7 * ch));
            g.sprite(&g.glow, cam, w3(ep, 0.9), 1.6 * sp, 1.6 * sp, col(0.3, 0.8, 0.4, 0.12));
        }
    }
    if e.age < 0.8 {
        g.decal(&g.rune, w3(ep, 0.03), 1.2, t * 2.0, col(0.78, 0.9, 0.6, 1.0 - e.age / 0.8));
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
    // split the body into contiguous runs (a tunnel teleport leaves a gap)
    let mut runs: Vec<Vec<Vec2>> = vec![];
    let mut cur = vec![raw[0]];
    for w in raw.windows(2) {
        if (w[1] - w[0]).length() > 1.8 {
            runs.push(cur);
            cur = vec![];
        }
        cur.push(w[1]);
    }
    runs.push(cur);
    let mut sm: Vec<Vec2> = vec![];
    let mut joined: Vec<bool> = vec![];
    let mut run0 = 0;
    for (ri, r) in runs.iter().enumerate() {
        let sr = chaikin(&chaikin(r));
        if ri == 0 {
            run0 = sr.len();
        }
        for (k, p) in sr.iter().enumerate() {
            sm.push(*p);
            joined.push(k > 0);
        }
    }
    let n = sm.len();
    let tan: Vec<Vec2> = (0..n)
        .map(|i| {
            let a = if joined[i] { sm[i - 1] } else { sm[i] };
            let b = if i + 1 < n && joined[i + 1] { sm[i + 1] } else { sm[i] };
            (a - b).try_normalize().unwrap_or(vec2(1.0, 0.0))
        })
        .collect();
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
    if run0 > 12 {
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
    let d2 = (head - sm[3.min(run0 - 1)]).try_normalize().unwrap_or(vec2(1.0, 0.0));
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
    let gfx = Gfx::new(MAXC, MAXR);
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
        portal: load(audio::sfx_portal(), 1.0).await,
        spit: load(audio::sfx_spit(), 1.0).await,
        select: load(audio::sfx_select(), 1.0).await,
        tick: load(audio::sfx_tick(), 1.0).await,
        exitg: load(audio::sfx_exit(), 1.0).await,
        clear: load(audio::sfx_clear(), 1.0).await,
        life: load(audio::sfx_life(), 1.0).await,
        sprint: load(audio::sfx_sprint(), 1.0).await,
        heart: load(audio::sfx_heart(), 1.0).await,
        layer: load(audio::music_layer(), 1.6).await,
        amb: load(audio::ambient(), 1.4).await,
    };
    // base music + action layer start together so they stay in sync; ambience loops underneath
    play_sound(&snd.music, PlaySoundParams { looped: true, volume: mus_vol() });
    play_sound(&snd.layer, PlaySoundParams { looped: true, volume: 0.0 });
    play_sound(&snd.amb, PlaySoundParams { looped: true, volume: mus_vol() * 0.55 });

    let mut scores: Vec<u32> = std::fs::read_to_string("longcat3d_scores.txt")
        .map(|t| t.lines().filter_map(|l| l.trim().parse().ok()).collect())
        .unwrap_or_default();
    if scores.is_empty() {
        if let Some(h) = std::fs::read_to_string("longcat3d_highscore.txt").ok().and_then(|s| s.trim().parse::<u32>().ok()) {
            if h > 0 {
                scores.push(h);
            }
        }
    }
    scores.sort_by(|a, b| b.cmp(a));
    scores.truncate(5);
    let mut game = Game::new(scores);

    loop {
        let rdt = get_frame_time().min(0.05);
        game.real_tick(rdt);
        let dt = rdt * game.time_scale();
        game.update(dt, &snd);
        game.apply_audio(&snd);
        game.draw(&gfx);
        next_frame().await;
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn layouts_are_playable() {
        for level in 1..=12u32 {
            for _ in 0..5 {
                let l = make_layout(level);
                let (w, h) = (l.cols, l.rows);
                let mut blocked = vec![false; (w * h) as usize];
                for b in &l.blocks {
                    assert!(b.x >= 0 && b.y >= 0 && b.x < w && b.y < h, "block outside arena");
                    blocked[(b.y * w + b.x) as usize] = true;
                }
                let start = ivec2(w / 4 + 2, h / 2);
                assert!(!blocked[(start.y * w + start.x) as usize], "start blocked");
                let mut seen = vec![false; blocked.len()];
                let mut stack = vec![start];
                seen[(start.y * w + start.x) as usize] = true;
                while let Some(c) = stack.pop() {
                    let mut nb = vec![c + ivec2(1, 0), c + ivec2(-1, 0), c + ivec2(0, 1), c + ivec2(0, -1)];
                    for (a, b) in &l.tunnels {
                        if *a == c {
                            nb.push(*b);
                        }
                        if *b == c {
                            nb.push(*a);
                        }
                    }
                    for n in nb {
                        if n.x >= 0 && n.y >= 0 && n.x < w && n.y < h {
                            let i = (n.y * w + n.x) as usize;
                            if !blocked[i] && !seen[i] {
                                seen[i] = true;
                                stack.push(n);
                            }
                        }
                    }
                }
                let free = blocked.iter().filter(|b| !**b).count();
                let reach = seen.iter().filter(|s| **s).count();
                assert!(reach * 100 >= free * 90, "level {} only {}/{} reachable", level, reach, free);
            }
        }
    }
}
