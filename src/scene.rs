use chrono::{Datelike, Local, Timelike};
use crossterm::{
    cursor, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use rand::{Rng, RngExt};
use std::io::{self, Write};

use crate::{
    art::Season,
    config::Units,
    original_art,
    weather::{self, Weather},
};

#[derive(Clone)]
struct Entity {
    kind: &'static str,
    x: f64,
    y: f64,
    dx: f64,
    motion: Motion,
    art: &'static [&'static [&'static str]],
    masks: Option<&'static [&'static [&'static str]]>,
    frame: usize,
    frame_rate: f64,
    frame_accum: f64,
    color: Color,
    z: i32,
    alive: bool,
    primary: bool,
}

#[derive(Clone)]
enum Motion {
    Linear,
    Rocket { step: usize, repeat: u8 },
    Snail { step: usize },
    Path { steps: Vec<PathStep>, step: usize },
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PathStep {
    dx: f64,
    dy: f64,
    frame: usize,
}

pub struct Scene {
    width: u16,
    height: u16,
    tick: u64,
    entities: Vec<Entity>,
    entity_target: u8,
    color: bool,
    previous: Vec<Cell>,
    layout_seed: u64,
}

impl Scene {
    pub fn new(width: u16, height: u16, entity_target: u8, color: bool) -> Self {
        Self {
            width,
            height,
            tick: 0,
            entities: vec![],
            entity_target,
            color,
            previous: Vec::new(),
            layout_seed: rand::random(),
        }
    }
    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.entities.clear();
        self.previous.clear();
        self.layout_seed = rand::random();
    }
    pub fn reset(&mut self) {
        self.entities.clear();
        self.tick = 0;
        self.layout_seed = rand::random();
    }

    pub fn advance(&mut self, _weather: &Weather) {
        self.tick += 1;
        for e in &mut self.entities {
            match &mut e.motion {
                Motion::Linear => e.x += e.dx,
                Motion::Rocket { step, repeat } => {
                    // Original @launch: idle, ignite, then accelerate vertically.
                    const LAUNCH: &[(f64, usize, u8)] = &[
                        (0.0, 0, 10),
                        (0.0, 1, 3),
                        (-0.25, 1, 10),
                        (-0.5, 2, 10),
                        (-1.0, 2, 30),
                    ];
                    let (dy, frame, duration) = LAUNCH[*step];
                    e.y += dy;
                    e.frame = frame;
                    *repeat += 1;
                    if *repeat >= duration {
                        *repeat = 0;
                        *step = (*step + 1).min(LAUNCH.len() - 1);
                    }
                }
                Motion::Snail { step } => {
                    // Exact seven-step stretch/crawl sequence from @crawl.
                    const CRAWL: &[(f64, usize)] = &[
                        (0.0, 0),
                        (0.0, 1),
                        (0.0, 2),
                        (0.0, 3),
                        (2.0, 2),
                        (2.0, 1),
                        (2.0, 0),
                    ];
                    let (dx, frame) = CRAWL[*step];
                    e.x += dx;
                    e.frame = frame;
                    *step = (*step + 1) % CRAWL.len();
                }
                Motion::Path { steps, step } => {
                    if let Some(next) = next_path_step(steps, step) {
                        e.x += next.dx;
                        e.y += next.dy;
                        e.frame = next.frame % e.art.len();
                    } else {
                        e.alive = false;
                    }
                }
            }
            if matches!(e.motion, Motion::Linear) && e.frame_rate > 0.0 && e.art.len() > 1 {
                e.frame_accum += e.frame_rate;
                while e.frame_accum >= 1.0 {
                    e.frame = (e.frame + 1) % e.art.len();
                    e.frame_accum -= 1.0;
                }
            }
        }
        let turkey_count = self
            .entities
            .iter()
            .filter(|entity| entity.kind == "turkey" && entity.alive)
            .count();
        let turkeys: Vec<_> = self
            .entities
            .iter()
            .filter(|entity| entity.kind == "turkey" && entity.alive)
            .map(|entity| (entity.x, entity.y, entity.dx))
            .collect();
        for pumpkin in self
            .entities
            .iter_mut()
            .filter(|entity| entity.kind == "pumpkin" && entity.alive)
        {
            if let Some((tx, ty, speed)) = turkeys.iter().copied().find(|(tx, ty, _)| {
                (pumpkin.x - (tx + 6.0)).abs() < 6.0 && (pumpkin.y - ty).abs() < 8.0
            }) {
                pumpkin.x = tx + 6.0;
                pumpkin.y = ty - 2.0;
                pumpkin.dx = speed;
                pumpkin.motion = Motion::Linear;
                pumpkin.frame = 0;
            }
        }
        let mut effects = rand::rng();
        for _ in 0..turkey_count {
            if effects.random_range(0..100) > 90 {
                self.spawn_pumpkin(&mut effects);
            }
        }
        self.entities.retain(|e| {
            should_keep_entity(
                e.kind,
                e.alive,
                e.x,
                e.y,
                self.width,
                art_width(e.art[0]),
                e.art[e.frame].len(),
            )
        });
        let mut rng = rand::rng();
        while self.entities.iter().filter(|entity| entity.primary).count()
            < self.entity_target as usize
        {
            let mario_scene_active = self
                .entities
                .iter()
                .any(|entity| matches!(entity.kind, "mario" | "barrel") && entity.alive);
            let chosen = *weighted_sprite(&mut rng, self.entity_target, !mario_scene_active)
                .expect("art catalog has positive weights");
            let mut artwork = original_art::find(chosen.art).expect("generated original artwork");
            let mut masks = chosen
                .mask
                .and_then(original_art::find)
                .map(|group| group.frames);
            let airborne = matches!(
                chosen.name,
                "plane" | "helicopter" | "rocket" | "bird" | "satellite"
            );
            let entity_height = artwork.frames[0].len() as i32;
            let y = if airborne {
                rng.random_range(0..(self.horizon() - entity_height).max(1))
            } else {
                let min = self.horizon() + 5 - entity_height;
                let max = (self.height as i32 - 5 - entity_height).max(min + 1);
                rng.random_range(min..max)
            };
            let mut direction = sprite_direction(chosen.art);
            let mut speed = original_speed(chosen.name) * direction as f64;
            let mut motion = match chosen.name {
                "rocket" => Motion::Rocket { step: 0, repeat: 0 },
                "snail" => Motion::Snail { step: 0 },
                _ => Motion::Linear,
            };
            let mut frame = 0;
            let mut x = match chosen.name {
                "rocket" => 20.0,
                _ if direction > 0 => -(art_width(artwork.frames[0]) as f64),
                _ => self.width as f64 - 1.0,
            };
            let mut y = if chosen.name == "rocket" {
                (self.horizon() + 3 - entity_height).max(0) as f64
            } else {
                y as f64
            };
            match chosen.name {
                "satellite" => {
                    direction = if rng.random_bool(0.5) { -1 } else { 1 };
                    speed = 2.0 * direction as f64;
                    x = if direction > 0 {
                        -6.0
                    } else {
                        self.width as f64 - 1.0
                    };
                    y = 0.0;
                }
                "plane" => {
                    x = if direction > 0 {
                        -22.0
                    } else {
                        self.width as f64 - 1.0
                    };
                    y = 0.0;
                }
                "helicopter" => {
                    x = -28.0;
                    y = 0.0;
                }
                "chicken" => {
                    x = if direction > 0 {
                        -10.0
                    } else {
                        self.width as f64 - 1.0
                    }
                }
                "dog" => {
                    x = if direction > 0 {
                        -12.0
                    } else {
                        self.width as f64 - 1.0
                    }
                }
                "segway" => {
                    x = if direction > 0 {
                        -8.0
                    } else {
                        self.width as f64 - 1.0
                    }
                }
                "knight" => {
                    x = if direction > 0 {
                        -20.0
                    } else {
                        self.width as f64 - 1.0
                    }
                }
                "elephant" => {
                    x = if direction > 0 {
                        -20.0
                    } else {
                        self.width as f64 - 1.0
                    };
                    y = (self.horizon() + 3 - 7).max(0) as f64;
                }
                "ducks" => x = -36.0,
                "snail" => x = -18.0,
                "ghost" => {
                    x = if direction > 0 {
                        -12.0
                    } else {
                        self.width as f64 - 1.0
                    }
                }
                "turkey" => {
                    x = -22.0;
                    y = self.height as f64 - 12.0;
                }
                "pacman" => {
                    x = -20.0;
                    y = self.height as f64 - 5.0;
                    let duration = (self.width as usize / 4).max(1);
                    let mut steps = interpolate_path(
                        -20.0,
                        self.width as f64 - 1.0,
                        0.0,
                        0.0,
                        &[0, 1],
                        duration,
                    );
                    steps.extend(interpolate_path(
                        self.width as f64 - 1.0,
                        -30.0,
                        0.0,
                        0.0,
                        &[2, 3],
                        duration,
                    ));
                    motion = Motion::Path { steps, step: 0 };
                    speed = 0.0;
                }
                "rabbit" => {
                    x = -10.0;
                    y = self.height as f64 - 9.0;
                    let mut steps = Vec::new();
                    let hop = [
                        PathStep {
                            dx: 0.0,
                            dy: 0.0,
                            frame: 1,
                        },
                        PathStep {
                            dx: 1.0,
                            dy: -1.0,
                            frame: 1,
                        },
                        PathStep {
                            dx: 1.0,
                            dy: -1.0,
                            frame: 1,
                        },
                        PathStep {
                            dx: 1.0,
                            dy: 0.0,
                            frame: 1,
                        },
                        PathStep {
                            dx: 1.0,
                            dy: 1.0,
                            frame: 1,
                        },
                        PathStep {
                            dx: 1.0,
                            dy: 1.0,
                            frame: 1,
                        },
                    ];
                    for _ in 0..=(self.width as usize / 10 + 1) {
                        steps.extend(hop);
                    }
                    let jump_height = self.height.saturating_sub(9) as f64;
                    let jump_ticks = (jump_height as usize / 2).max(1);
                    steps.extend(interpolate_path(
                        0.0,
                        0.0,
                        0.0,
                        -jump_height,
                        &[0, 1, 2, 3],
                        jump_ticks,
                    ));
                    steps.extend(interpolate_path(
                        0.0,
                        0.0,
                        -jump_height,
                        0.0,
                        &[0, 1, 2, 3],
                        jump_ticks,
                    ));
                    motion = Motion::Path { steps, step: 0 };
                    speed = 0.0;
                }
                "turtle" => {
                    x = -20.0;
                    let dance_x = self.width as f64 * 0.45;
                    let end = self.width as f64 + 1.0;
                    let mut steps = interpolate_path(
                        x,
                        dance_x,
                        0.0,
                        0.0,
                        &[1, 0, 0, 1],
                        (2.0 * (dance_x - x)) as usize,
                    );
                    steps.extend(interpolate_path(
                        dance_x,
                        dance_x,
                        0.0,
                        0.0,
                        &[2, 2, 3, 3, 2, 2, 4, 4],
                        24,
                    ));
                    steps.extend(interpolate_path(
                        dance_x,
                        end,
                        0.0,
                        0.0,
                        &[1, 0, 0, 1],
                        (2.0 * (end - dance_x)) as usize,
                    ));
                    motion = Motion::Path { steps, step: 0 };
                    speed = 0.0;
                }
                "bird" => {
                    x = -12.0;
                    y = 0.0;
                    let land_x = self.width.saturating_sub(29) as f64;
                    let land_y = self.height.saturating_sub(13) as f64;
                    let duration = ((land_x + 12.0).abs().max(land_y.abs())) as usize;
                    let mut steps = interpolate_path(x, land_x, y, land_y, &[0, 1, 2, 1], duration);
                    steps.extend(interpolate_path(land_x, land_x, land_y, land_y, &[3], 20));
                    let leave_duration =
                        ((self.width as f64 + 1.0 - land_x).abs().max(land_y.abs())) as usize;
                    steps.extend(interpolate_path(
                        land_x,
                        self.width as f64 + 1.0,
                        land_y,
                        0.0,
                        &[0, 1, 2, 1],
                        leave_duration,
                    ));
                    motion = Motion::Path { steps, step: 0 };
                    speed = 0.0;
                }
                "scooter" => {
                    let frames = [1, 1, 0, 1, 0, 1, 1];
                    let end = x + direction as f64 * 7.0;
                    motion = Motion::Path {
                        steps: interpolate_path(x, end, 0.0, 0.0, &frames, 7),
                        step: 0,
                    };
                    // Repeat the seven-step authored path until off screen.
                    if let Motion::Path { steps, .. } = &mut motion {
                        let cycle = steps.clone();
                        let repeats = (self.width as usize / 7) + 8;
                        for _ in 1..repeats {
                            steps.extend_from_slice(&cycle);
                        }
                    }
                    speed = 0.0;
                }
                "mario" => {
                    x = -10.0;
                    y = self.height as f64 - 10.0;
                    let barrels = self.width as usize / 40 + 1;
                    let first = (self.width as usize / 2).saturating_sub(3);
                    let mut steps = interpolate_path(
                        0.0,
                        first as f64,
                        0.0,
                        0.0,
                        &[0, 1, 0, 2],
                        (first / 2).max(1),
                    );
                    for _ in 0..barrels {
                        steps.extend(interpolate_path(0.0, 8.0, 0.0, -8.0, &[2], 4));
                        steps.extend(interpolate_path(0.0, 8.0, -8.0, 0.0, &[2], 4));
                        steps.extend(interpolate_path(0.0, 4.0, 0.0, 0.0, &[0, 1], 2));
                    }
                    steps.extend(interpolate_path(
                        0.0,
                        first as f64,
                        0.0,
                        0.0,
                        &[0, 1, 0, 2],
                        (first / 2).max(1),
                    ));
                    motion = Motion::Path { steps, step: 0 };
                    speed = 0.0;
                }
                "car" => {
                    let car = rng.random_range(0..3usize);
                    direction = if rng.random_bool(0.5) { -1 } else { 1 };
                    frame = car * 2 + usize::from(direction < 0);
                    speed = [5.0, 4.0, 3.0][car] * direction as f64;
                    x = if direction > 0 {
                        -[13.0, 17.0, 29.0][car]
                    } else {
                        self.width as f64 - 1.0
                    };
                    y = (self.horizon() + 3 - [4, 4, 6][car]).max(0) as f64;
                }
                "santa" => {
                    let left = direction < 0;
                    artwork = original_art::find(if left {
                        "add_santa.sleigh_left_resolved"
                    } else {
                        "add_santa.sleigh_right_resolved"
                    })
                    .expect("Santa sleigh");
                    masks = Some(
                        original_art::find(if left {
                            "add_santa.sleigh_color_left_resolved"
                        } else {
                            "add_santa.sleigh_color_right_resolved"
                        })
                        .expect("Santa sleigh colors")
                        .frames,
                    );
                    x = if left { self.width as f64 - 1.0 } else { -45.0 };
                    y = 0.0;
                    speed = direction as f64;
                }
                _ => {}
            }
            let z = match chosen.name {
                "satellite" => 600,
                "plane" => 410,
                "helicopter" | "elephant" | "rocket" | "car" => 300,
                "pacman" | "rabbit" | "mario" | "turkey" => 20,
                "bird" => 29,
                "santa" => 40,
                _ => forest_depth(self.height, y, entity_height),
            };
            self.entities.push(Entity {
                kind: chosen.name,
                x,
                y,
                dx: speed,
                motion,
                art: artwork.frames,
                masks,
                frame,
                frame_rate: original_frame_rate(chosen.name),
                frame_accum: 0.0,
                color: if chosen.name == "flames" {
                    Color::Red
                } else {
                    Color::White
                },
                z,
                alive: true,
                primary: true,
            });
            if chosen.name == "mario" {
                let barrels = self.width as usize / 40 + 1;
                let art = original_art::find("add_mario.barrel_image").expect("barrels");
                let masks = original_art::find("add_mario.barrel_mask").expect("barrel masks");
                for index in 0..barrels {
                    self.entities.push(Entity {
                        kind: "barrel",
                        x: self.width as f64 + index as f64 * 40.0,
                        y: self.height as f64 - 5.0,
                        dx: -2.0,
                        motion: Motion::Linear,
                        art: art.frames,
                        masks: Some(masks.frames),
                        frame: 0,
                        frame_rate: 1.0,
                        frame_accum: 0.0,
                        color: Color::White,
                        z: 0,
                        alive: true,
                        primary: false,
                    });
                }
            } else if chosen.name == "santa" {
                let santa = original_art::find("add_santa.santa_image").expect("Santa");
                let colors = original_art::find("add_santa.santa_colors").expect("Santa colors");
                self.entities.push(Entity {
                    kind: "santa-companion",
                    x: if direction < 0 { x + 28.0 } else { x + 1.0 },
                    y: 1.0,
                    dx: speed,
                    motion: Motion::Linear,
                    art: santa.frames,
                    masks: Some(colors.frames),
                    frame: 0,
                    frame_rate: 0.25,
                    frame_accum: 0.0,
                    color: Color::Yellow,
                    z: 40,
                    alive: true,
                    primary: false,
                });
            }
        }
    }

    fn spawn_pumpkin(&mut self, rng: &mut impl Rng) {
        let art = original_art::find("add_pumpkin.image").expect("pumpkin");
        let masks = original_art::find("add_pumpkin.color").expect("pumpkin colors");
        let x = rng.random_range(5..self.width.saturating_sub(5).max(6)) as f64;
        let start_y = -8.0;
        let end_y = self.height as f64 - 9.0;
        let duration = (self.height as usize / 3).max(1);
        let mut steps = interpolate_path(x, x, start_y, end_y, &[0], duration);
        steps.extend(interpolate_path(x, x, end_y, end_y, &[1], 10));
        self.entities.push(Entity {
            kind: "pumpkin",
            x,
            y: start_y,
            dx: 0.0,
            motion: Motion::Path { steps, step: 0 },
            art: art.frames,
            masks: Some(masks.frames),
            frame: 0,
            frame_rate: 0.0,
            frame_accum: 0.0,
            color: Color::DarkYellow,
            z: 19,
            alive: true,
            primary: false,
        });
    }

    fn horizon(&self) -> i32 {
        (self.height as i32 / 4).max(8)
    }

    pub fn render(
        &mut self,
        out: &mut impl Write,
        w: &Weather,
        units: Units,
        overlay: Overlay,
        status: Option<&str>,
    ) -> io::Result<()> {
        let mut cells = Screen::new(self.width, self.height);
        self.draw_sky(&mut cells, w);
        self.draw_ground(&mut cells);
        self.draw_weather(&mut cells, w);
        self.draw_forest_and_entities(&mut cells);
        self.draw_sign(&mut cells, w, units);
        self.draw_front_entities(&mut cells);
        match overlay {
            Overlay::Help => draw_box(
                &mut cells,
                &[
                    "WeatherSpect controls",
                    "q / Esc   quit",
                    "h         toggle help",
                    "w         weather details",
                    "u         refresh weather",
                    "r         rebuild scene",
                    "p / Space pause",
                ],
                Color::Yellow,
            ),
            Overlay::Weather => self.draw_report(&mut cells, w),
            Overlay::None => {}
        }
        if let Some(message) = status {
            cells.text(
                1,
                self.height.saturating_sub(1) as i32,
                message,
                Color::Yellow,
            );
        }
        cells.flush(out, self.color, &mut self.previous)
    }

    fn draw_sky(&self, s: &mut Screen, w: &Weather) {
        if self.color {
            let sky = ":".repeat(self.width as usize);
            for y in 0..self.horizon() {
                s.text(0, y, &sky, Color::DarkBlue);
            }
        }
        let progress = if w.is_day {
            weather::celestial_progress(Local::now().time(), &w.sunrise, &w.sunset)
        } else {
            Local::now().hour() as f64 / 24.0
        };
        // The original coordinate system moves from the right edge at rise to
        // the left edge at set.
        let x = self.width as i32 - 10 - (progress * (self.width as f64 + 10.0)) as i32;
        let arc = (1.0 - (2.0 * progress - 1.0).powi(2)).max(0.0);
        let y =
            (self.horizon() as f64 - 5.0 - arc * (self.horizon() as f64 - 10.0)).max(1.0) as i32;
        if w.is_day {
            let sun = original_art::find("add_environment.sun").expect("original sun");
            s.blit(x, y, sun.frames[0], None, Color::Yellow);
        } else {
            let moon = original_art::find("add_environment.moon").expect("original moon");
            let phase = match w.moon_phase() {
                weather::MoonPhase::Full => 0,
                weather::MoonPhase::WaxingGibbous => 1,
                weather::MoonPhase::FirstQuarter | weather::MoonPhase::WaxingCrescent => 2,
                weather::MoonPhase::New => 3,
                weather::MoonPhase::LastQuarter | weather::MoonPhase::WaningCrescent => 4,
                weather::MoonPhase::WaningGibbous => 5,
            };
            s.blit(x, y, moon.frames[phase], None, Color::White);
        }
        let cover_level = match w.cloud_cover {
            0..=10 => 2,
            11..=30 => 3,
            31..=55 => 4,
            56..=85 => 5,
            _ => 6,
        };
        let sky_size = ((self.horizon() as usize + 1) * self.width as usize / 640).max(1);
        let count = sky_size * cover_level;
        let cloud_speed = w.wind_mph() / 20.0
            * if w.wind_compass().contains('E') {
                -1.0
            } else {
                1.0
            };
        for i in 0..count {
            let clouds = original_art::find("add_cloud.cloud_shapes").expect("original clouds");
            let cloud = clouds.frames[i % clouds.frames.len()];
            let hash = self.layout_seed.wrapping_add(i as u64 * 104_729);
            let variance = 0.9 + (hash % 200) as f64 / 1000.0;
            let range = f64::from(self.width + 18);
            let cx = ((hash >> 8) as f64 + self.tick as f64 * cloud_speed * variance)
                .rem_euclid(range) as i32
                - 9;
            s.blit(
                cx,
                (hash as i32).rem_euclid((self.horizon() - 4).max(1)),
                cloud,
                None,
                if w.weather_code >= 51 {
                    Color::DarkGrey
                } else {
                    Color::White
                },
            );
        }
    }

    fn draw_ground(&self, s: &mut Screen) {
        let h = self.horizon();
        s.text(0, h, &"-".repeat(self.width as usize), Color::DarkGrey);
    }

    fn draw_forest_and_entities(&self, s: &mut Screen) {
        enum Item<'a> {
            Tree {
                x: i32,
                y: i32,
                frame: usize,
                fruit: usize,
            },
            Entity(&'a Entity),
        }
        let h = self.horizon();
        let mut items = Vec::new();
        let tree_count = self.width as usize * self.height as usize / 400;
        for i in 0..tree_count {
            let trees = original_art::find("add_tree.tree_apple").expect("original trees");
            let lineage = self
                .layout_seed
                .wrapping_add((i as u64).wrapping_mul(0x9E37_79B9));
            let lifetime = lineage % 80 + self.tick / 180;
            let generation = lifetime / 100;
            let age_percent = lifetime % 100;
            let hash = lineage.wrapping_add(generation.wrapping_mul(0xD1B5_4A32_D192_ED03));
            let tree_frame = tree_life_frame(age_percent);
            let tree = trees.frames[tree_frame];
            let height = tree.len() as i32;
            let min_y = h + 5 - height;
            let max_y = (self.height as i32 - 5 - height).max(min_y + 1);
            let range = (max_y - min_y) as usize;
            let y = min_y + ((i * 17 + hash as usize) % range) as i32;
            let x = ((i * 43 + (hash >> 16) as usize) % (self.width as usize + 10)) as i32 - 5;
            items.push((
                forest_depth(self.height, f64::from(y), height),
                Item::Tree {
                    x,
                    y,
                    frame: tree_frame,
                    fruit: (hash as usize >> 8) % 4,
                },
            ));
        }
        items.extend(
            self.entities
                .iter()
                .filter(|entity| entity.z >= 30)
                .map(|entity| (entity.z, Item::Entity(entity))),
        );
        items.sort_by_key(|(z, _)| std::cmp::Reverse(*z));
        for (_, item) in items {
            match item {
                Item::Tree { x, y, frame, fruit } => {
                    let name = ["apple", "cherry", "lemon", "orange"][fruit];
                    let trees = original_art::find(&format!("add_tree.tree_{name}"))
                        .expect("original fruit tree");
                    let masks = original_art::find(&format!("add_tree.tree_mask_{name}"))
                        .expect("original fruit tree mask");
                    s.blit(
                        x,
                        y,
                        trees.frames[frame],
                        Some(masks.frames[frame]),
                        Color::Green,
                    );
                }
                Item::Entity(entity) => s.blit(
                    entity.x.round() as i32,
                    entity.y.round() as i32,
                    entity.art[entity.frame],
                    entity
                        .masks
                        .map(|frames| frames[entity.frame % frames.len()]),
                    entity.color,
                ),
            }
        }
    }

    fn draw_front_entities(&self, s: &mut Screen) {
        let mut entities: Vec<_> = self
            .entities
            .iter()
            .filter(|entity| entity.z < 30)
            .collect();
        entities.sort_by_key(|entity| std::cmp::Reverse(entity.z));
        for entity in entities {
            s.blit(
                entity.x.round() as i32,
                entity.y.round() as i32,
                entity.art[entity.frame],
                entity
                    .masks
                    .map(|frames| frames[entity.frame % frames.len()]),
                entity.color,
            );
        }
    }

    fn draw_weather(&self, s: &mut Screen, w: &Weather) {
        let symbol = match w.weather_code {
            51..=55 => Some(('.', Color::Cyan)),
            56..=65 | 80..=82 => Some(('\'', Color::Cyan)),
            66 | 67 => Some(('o', Color::White)),
            71..=77 | 85 | 86 => Some(('*', Color::White)),
            95 => Some((
                if w.wind_compass().contains('E') {
                    '/'
                } else {
                    '\\'
                },
                Color::Cyan,
            )),
            96 | 99 => Some(('o', Color::White)),
            _ => None,
        };
        if let Some((ch, color)) = symbol {
            let cloud = original_art::find("update_precip.precip_cloud").expect("precip cloud");
            let cloud_y = (self.horizon() + 3 - 11).max(0);
            let speed = w.wind_kph / 20.0
                * if w.wind_compass().contains('E') {
                    -1.0
                } else {
                    1.0
                };
            let span = f64::from(self.width + 14);
            let cloud_x = (3.0 + self.tick as f64 * speed).rem_euclid(span) as i32 - 14;
            s.blit(
                cloud_x,
                cloud_y,
                cloud.frames[0],
                None,
                if w.precipitation_mm > 5.0 {
                    Color::DarkGrey
                } else {
                    Color::Grey
                },
            );
            let base = original_art::find("update_precip.precip").expect("precip pattern");
            let rows = base.frames[0];
            let offset = self.tick as usize % rows.len();
            let animated: Vec<String> = (0..rows.len())
                .map(|row| rows[(row + offset) % rows.len()].replace('|', &ch.to_string()))
                .collect();
            let refs: Vec<_> = animated.iter().map(String::as_str).collect();
            s.blit(cloud_x, cloud_y + 4, &refs, None, color);
            if matches!(w.weather_code, 95 | 96 | 99) && matches!(self.tick % 14, 0 | 2 | 3) {
                let lightning = original_art::find("update_precip.lightning").expect("lightning");
                s.blit(
                    cloud_x,
                    cloud_y + 4,
                    lightning.frames[0],
                    None,
                    Color::Yellow,
                );
            }
        }
        if matches!(w.weather_code, 71..=77 | 85 | 86) {
            let flakes = original_art::find("add_snowflake.flakes").expect("original snowflakes");
            let mut flake_count = (self.width as usize * self.height as usize / 640).max(1);
            if w.precipitation_mm > 5.0 {
                flake_count *= 2;
            }
            for i in 0..flake_count {
                let hash = self.layout_seed.wrapping_add(i as u64 * 7919);
                let frame = flakes.frames[hash as usize % flakes.frames.len()];
                let x = ((hash >> 12) as usize % self.width as usize) as i32 - 4;
                let fall_range = (self.height as i32 - frame.len() as i32).max(1) as usize;
                let speed = 0.5 + (hash % 100) as f64 / 100.0;
                let y = (-3.0 + self.tick as f64 * speed).rem_euclid(fall_range as f64) as i32;
                s.blit(x, y, frame, None, Color::White);
            }
            let size = ["tiny", "small", "large"][(self.layout_seed as usize >> 24) % 3];
            let snowman = original_art::find(&format!("add_snowman.{size}_snowman"))
                .expect("original snowman");
            let snowman_mask = original_art::find(&format!("add_snowman.{size}_mask"))
                .expect("original snowman mask");
            let snowman_width = art_width(snowman.frames[0]);
            let x_range = self.width.saturating_sub(snowman_width as u16).max(1);
            let snowman_x = ((self.layout_seed >> 32) % u64::from(x_range)) as i32;
            let snowman_y = if size == "large" {
                self.height.saturating_sub(12) as i32
            } else {
                let height = if size == "tiny" { 4 } else { 6 };
                (self.horizon() + 3 - height).max(0)
            };
            s.blit(
                snowman_x,
                snowman_y,
                snowman.frames[0],
                Some(snowman_mask.frames[0]),
                Color::White,
            );
        }
    }

    fn draw_sign(&self, s: &mut Screen, w: &Weather, units: Units) {
        let panel = (self.tick / 25) % 4;
        let metric_first = units != Units::Imperial;
        let metric =
            units == Units::Metric || (units == Units::Both && (panel % 2 == 0) == metric_first);
        let temp = if metric {
            format!("{:.0} C", w.temperature_c)
        } else {
            format!("{:.0} F", w.temperature_f())
        };
        let wind = if metric {
            format!("{:.0} KPH", w.wind_kph)
        } else {
            format!("{:.0} MPH", w.wind_mph())
        };
        let width = 28;
        let fourth = match panel {
            0 => sign_place(&w.place),
            1 => format!(
                "Retrieved: {}",
                w.fetched_at.with_timezone(&Local).format("%-I:%M %p")
            ),
            2 => format!(
                "Updated: {}",
                w.fetched_at.with_timezone(&Local).format("%-I:%M %p")
            ),
            _ => "h for help, w for weather".to_owned(),
        };
        let third = if panel < 2 {
            format!("{} % Humidity", w.humidity)
        } else {
            format!("{:.0} hPa", w.pressure_hpa)
        };
        let lines = [
            format!("{temp} : {} {wind}", w.wind_compass()),
            w.condition().to_owned(),
            third,
            fourth,
        ];
        let x = self.width.saturating_sub(31) as i32;
        let y = self.height.saturating_sub(10) as i32;
        s.text(x, y, &format!(" {}", "_".repeat(width)), Color::DarkYellow);
        for (n, line) in lines.iter().enumerate() {
            let centered = center(line, width);
            s.text(
                x,
                y + 1 + n as i32,
                &format!("|{centered}|"),
                Color::DarkYellow,
            );
        }
        s.text(
            x,
            y + 5,
            &format!("|{}|", "_".repeat(width)),
            Color::DarkYellow,
        );
        s.text(
            x,
            y + 6,
            "`------------.  ,-------------'",
            Color::DarkYellow,
        );
        s.text(x + 13, y + 7, "|  |", Color::DarkYellow);
        s.text(x + 13, y + 8, "|  |", Color::DarkYellow);
    }
    fn draw_report(&self, s: &mut Screen, w: &Weather) {
        let fetched = w
            .fetched_at
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();
        let lines = vec![
            "Detailed weather".into(),
            format!("Place: {}", w.place),
            format!("Coordinates: {:.4}, {:.4}", w.latitude, w.longitude),
            format!("Timezone: {}", w.timezone),
            format!("Condition: {} (WMO {})", w.condition(), w.weather_code),
            format!("Cloud cover: {}%", w.cloud_cover),
            format!("Precipitation: {:.1} mm", w.precipitation_mm),
            format!("Sunrise: {}  Sunset: {}", w.sunrise, w.sunset),
            format!("Updated: {fetched}"),
        ];
        let refs: Vec<_> = lines.iter().map(String::as_str).collect();
        draw_box(s, &refs, Color::Cyan);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Overlay {
    None,
    Help,
    Weather,
}

#[derive(Clone, Copy)]
struct OriginalSprite {
    name: &'static str,
    art: &'static str,
    mask: Option<&'static str>,
    seasonal: Option<Season>,
}

/// Direction is encoded by the original artist's selected image.  A right-facing
/// image enters at the left and moves right; a left-facing image does the inverse.
fn sprite_direction(art: &str) -> i32 {
    if art.contains("_left") || art.contains(".left_") || art.ends_with(".left") {
        -1
    } else {
        1
    }
}

fn original_speed(name: &str) -> f64 {
    match name {
        "plane" | "satellite" | "helicopter" => 2.0,
        // The rocket and snail are driven by their explicit Perl paths.
        "rocket" | "snail" | "flames" => 0.0,
        _ => 1.0,
    }
}

fn original_frame_rate(name: &str) -> f64 {
    match name {
        "plane" | "car" | "rocket" | "snail" | "pacman" | "rabbit" | "turtle" | "bird"
        | "scooter" => 0.0,
        "satellite" | "santa" => 0.25,
        _ => 1.0,
    }
}

fn forest_depth(screen_height: u16, y: f64, entity_height: i32) -> i32 {
    // Same relative formula as forest_position(): nearer entities have lower Z.
    100 + i32::from(screen_height) - (y.round() as i32 + entity_height)
}

fn tree_life_frame(percent: u64) -> usize {
    match percent {
        0..=4 => 0,
        5..=9 => 1,
        10..=14 => 2,
        15..=19 => 3,
        20..=29 => 4,
        30..=49 => 5,
        50..=64 => 6,
        65..=79 => 7,
        80..=89 => 8,
        _ => 9,
    }
}

fn interpolate_path(
    start_x: f64,
    end_x: f64,
    start_y: f64,
    end_y: f64,
    frames: &[usize],
    duration: usize,
) -> Vec<PathStep> {
    if duration == 0 {
        return Vec::new();
    }
    let dx = (end_x - start_x) / duration as f64;
    let dy = (end_y - start_y) / duration as f64;
    (0..duration)
        .map(|tick| PathStep {
            dx,
            dy,
            frame: frames[tick % frames.len()],
        })
        .collect()
}

fn next_path_step(steps: &[PathStep], cursor: &mut usize) -> Option<PathStep> {
    if steps.is_empty() {
        return None;
    }
    if *cursor >= steps.len() {
        *cursor = 0;
    }
    let step = steps[*cursor];
    *cursor += 1;
    Some(step)
}

macro_rules! sprite {
    ($name:literal, $art:literal, $mask:literal) => {
        OriginalSprite {
            name: $name,
            art: $art,
            mask: Some($mask),
            seasonal: None,
        }
    };
}

const ORIGINAL_SPRITES: &[OriginalSprite] = &[
    sprite!("satellite", "add_satellite.satellite", "add_satellite.mask"),
    sprite!("plane", "add_plane.plane_right", "add_plane.mask_right"),
    sprite!("plane", "add_plane.plane_left", "add_plane.mask_left"),
    sprite!("pacman", "add_pacman.pacman", "add_pacman.pacman_mask"),
    sprite!(
        "chicken",
        "add_chicken.right_chicken",
        "add_chicken.right_mask"
    ),
    sprite!(
        "chicken",
        "add_chicken.left_chicken",
        "add_chicken.left_mask"
    ),
    sprite!("dog", "add_dog.dog_left", "add_dog.left_mask"),
    sprite!("dog", "add_dog.dog_right", "add_dog.right_mask"),
    sprite!("mario", "add_mario.mario_image", "add_mario.mario_mask"),
    sprite!(
        "segway",
        "add_segway.composite_right",
        "add_segway.composite_mask_right"
    ),
    sprite!(
        "segway",
        "add_segway.composite_left",
        "add_segway.composite_mask_left"
    ),
    sprite!(
        "helicopter",
        "add_copter.helicopter_right",
        "add_copter.mask_right"
    ),
    sprite!(
        "scooter",
        "add_scooter.scooter_right",
        "add_scooter.mask_right"
    ),
    sprite!(
        "scooter",
        "add_scooter.scooter_left",
        "add_scooter.mask_left"
    ),
    sprite!(
        "knight",
        "add_knight.composite_left",
        "add_knight.composite_mask_left"
    ),
    sprite!(
        "knight",
        "add_knight.composite_right",
        "add_knight.composite_mask_right"
    ),
    sprite!(
        "elephant",
        "add_elephant.composite_left",
        "add_elephant.composite_mask_left"
    ),
    sprite!(
        "elephant",
        "add_elephant.composite_right",
        "add_elephant.composite_mask_right"
    ),
    sprite!("snail", "add_snail.snail", "add_snail.mask"),
    sprite!("rocket", "add_rocket.rocket", "add_rocket.mask"),
    sprite!("car", "add_car.cars", "add_car.mask"),
    sprite!(
        "ducks",
        "add_ducks.ducks_resolved",
        "add_ducks.mask_resolved"
    ),
    sprite!("rabbit", "add_rabbit.rabbit", "add_rabbit.mask"),
    sprite!("turtle", "add_turtle.turtle", "add_turtle.turtle_mask"),
    sprite!("bird", "add_bird.bird", "add_bird.bird_mask"),
    OriginalSprite {
        name: "turkey",
        art: "add_turkey.image",
        mask: Some("add_turkey.color"),
        seasonal: Some(Season::Thanksgiving),
    },
    OriginalSprite {
        name: "ghost",
        art: "add_ghost.ghost_right",
        mask: Some("add_ghost.color_right"),
        seasonal: Some(Season::Halloween),
    },
    OriginalSprite {
        name: "ghost",
        art: "add_ghost.ghost_left",
        mask: Some("add_ghost.color_left"),
        seasonal: Some(Season::Halloween),
    },
    OriginalSprite {
        name: "santa",
        art: "add_santa.composite_right",
        mask: Some("add_santa.composite_mask_right"),
        seasonal: Some(Season::Christmas),
    },
    OriginalSprite {
        name: "santa",
        art: "add_santa.composite_left",
        mask: Some("add_santa.composite_mask_left"),
        seasonal: Some(Season::Christmas),
    },
];

fn seasonal_weight(season: Option<Season>, entity_types: u8) -> f64 {
    let now = Local::now();
    let max = f64::from(entity_types.max(1)) * 100.0;
    match season {
        None => 100.0,
        Some(Season::Halloween) if now.month() == 10 => {
            100.0 + (max - 100.0) * (f64::from(now.day()).powi(4) / 31_f64.powi(4))
        }
        Some(Season::Christmas) if now.month() == 12 && now.day() < 26 => {
            100.0 + (max - 100.0) * (f64::from(now.day()).powi(4) / 25_f64.powi(4))
        }
        Some(Season::Thanksgiving) if now.month() == 11 => {
            100.0 + (max - 100.0) * (f64::from(now.day()).powi(4) / 30_f64.powi(4))
        }
        Some(_) => 1.0,
    }
}

fn weighted_sprite<'a>(
    rng: &mut impl Rng,
    entity_types: u8,
    allow_mario: bool,
) -> Option<&'a OriginalSprite> {
    let mut total = 0.0;
    let weights: Vec<_> = ORIGINAL_SPRITES
        .iter()
        .map(|sprite| {
            if sprite.name == "mario" && !allow_mario {
                return 0.0;
            }
            let variants = ORIGINAL_SPRITES
                .iter()
                .filter(|other| other.name == sprite.name)
                .count();
            let weight = seasonal_weight(sprite.seasonal, entity_types) / variants as f64;
            total += weight;
            weight
        })
        .collect();
    let mut fate = rng.random_range(0.0..total);
    for (sprite, weight) in ORIGINAL_SPRITES.iter().zip(weights) {
        if fate < weight {
            return Some(sprite);
        }
        fate -= weight;
    }
    ORIGINAL_SPRITES.last()
}
fn original_mask_color(code: char) -> Option<Color> {
    Some(match code {
        'c' => Color::DarkCyan,
        'C' => Color::Cyan,
        'r' => Color::DarkRed,
        'R' => Color::Red,
        'y' => Color::DarkYellow,
        'Y' => Color::Yellow,
        'b' => Color::DarkBlue,
        'B' => Color::Blue,
        'g' => Color::DarkGreen,
        'G' => Color::Green,
        'm' => Color::DarkMagenta,
        'M' => Color::Magenta,
        'w' => Color::Grey,
        'W' => Color::White,
        'K' | 'k' => Color::DarkGrey,
        _ => return None,
    })
}
fn art_width(a: &[&str]) -> usize {
    a.iter().map(|l| l.chars().count()).max().unwrap_or(0)
}
#[allow(clippy::too_many_arguments)]
fn should_keep_entity(
    kind: &str,
    alive: bool,
    x: f64,
    y: f64,
    screen_width: u16,
    width: usize,
    height: usize,
) -> bool {
    if kind == "barrel" {
        // Barrels begin beyond the right edge, so keep them until they have
        // crossed the whole screen and exited on the left.
        return alive && x > -(width as f64);
    }
    alive && x > -(width as f64) && x < f64::from(screen_width) + 2.0 && y > -(height as f64)
}
fn center(value: &str, width: usize) -> String {
    let length = value.chars().count();
    let value = if length > width {
        if width <= 3 {
            ".".repeat(width)
        } else {
            format!("{}...", value.chars().take(width - 3).collect::<String>())
        }
    } else {
        value.to_owned()
    };
    let padding = width.saturating_sub(value.chars().count());
    format!(
        "{}{}{}",
        " ".repeat(padding / 2),
        value,
        " ".repeat(padding - padding / 2)
    )
}
fn sign_place(place: &str) -> String {
    let parts: Vec<_> = place.split(',').map(str::trim).collect();
    let coordinates = parts.len() == 2 && parts.iter().all(|part| part.parse::<f64>().is_ok());
    if parts.len() >= 2 && !coordinates {
        parts[..parts.len() - 1].join(", ")
    } else {
        place.to_owned()
    }
}
fn draw_box(s: &mut Screen, lines: &[&str], color: Color) {
    let width = lines.iter().map(|l| l.len()).max().unwrap_or(0) + 4;
    let x = ((s.w as usize).saturating_sub(width) / 2) as i32;
    let y = ((s.h as usize).saturating_sub(lines.len() + 2) / 2) as i32;
    s.text(x, y, &format!("+{}+", "-".repeat(width - 2)), color);
    for (i, l) in lines.iter().enumerate() {
        s.text(
            x,
            y + 1 + i as i32,
            &format!("| {:width$} |", l, width = width - 4),
            color,
        );
    }
    s.text(
        x,
        y + lines.len() as i32 + 1,
        &format!("+{}+", "-".repeat(width - 2)),
        color,
    );
}

#[derive(Clone, Copy, PartialEq)]
struct Cell {
    ch: char,
    color: Color,
}
struct Screen {
    w: u16,
    h: u16,
    cells: Vec<Cell>,
}
impl Screen {
    fn new(w: u16, h: u16) -> Self {
        Self {
            w,
            h,
            cells: vec![
                Cell {
                    ch: ' ',
                    color: Color::Reset
                };
                w as usize * h as usize
            ],
        }
    }
    fn put(&mut self, x: i32, y: i32, ch: char, color: Color) {
        if x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32 && ch != ' ' {
            self.cells[y as usize * self.w as usize + x as usize] = Cell { ch, color };
        }
    }
    fn text(&mut self, x: i32, y: i32, text: &str, color: Color) {
        for (i, ch) in text.chars().enumerate() {
            self.put(x + i as i32, y, ch, color)
        }
    }
    fn blit(&mut self, x: i32, y: i32, art: &[&str], mask: Option<&[&str]>, color: Color) {
        for (row, line) in art.iter().enumerate() {
            for (column, ch) in line.chars().enumerate() {
                if ch == ' ' || ch == '?' {
                    continue;
                }
                let cell_color = mask
                    .and_then(|rows| rows.get(row))
                    .and_then(|line| line.chars().nth(column))
                    .and_then(original_mask_color)
                    .unwrap_or(color);
                self.put(x + column as i32, y + row as i32, ch, cell_color);
            }
        }
    }
    fn flush(&self, out: &mut impl Write, color: bool, previous: &mut Vec<Cell>) -> io::Result<()> {
        let full_redraw = previous.len() != self.cells.len();
        if full_redraw {
            queue!(out, Clear(ClearType::All))?;
            previous.resize(
                self.cells.len(),
                Cell {
                    ch: '\0',
                    color: Color::Reset,
                },
            );
        }

        let mut last_color = Color::Reset;
        for y in 0..self.h {
            let mut x = 0;
            while x < self.w {
                let index = y as usize * self.w as usize + x as usize;
                let cell = self.cells[index];
                if !full_redraw && cell == previous[index] {
                    x += 1;
                    continue;
                }

                let run_color = if color { cell.color } else { Color::Reset };
                let start = x;
                let mut text = String::new();
                while x < self.w {
                    let i = y as usize * self.w as usize + x as usize;
                    let current = self.cells[i];
                    let current_color = if color { current.color } else { Color::Reset };
                    if current_color != run_color
                        || (!full_redraw && current == previous[i] && !text.is_empty())
                    {
                        break;
                    }
                    text.push(current.ch);
                    x += 1;
                }
                queue!(out, cursor::MoveTo(start, y))?;
                if run_color != last_color {
                    queue!(out, SetForegroundColor(run_color))?;
                    last_color = run_color;
                }
                queue!(out, Print(text))?;
            }
        }
        queue!(out, ResetColor)?;
        out.flush()?;
        previous.clone_from(&self.cells);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_frame_does_not_repaint_the_screen() {
        let mut screen = Screen::new(80, 24);
        screen.text(10, 10, "weather", Color::Cyan);
        let mut previous = Vec::new();
        let mut first = Vec::new();
        screen.flush(&mut first, true, &mut previous).unwrap();

        let mut second = Vec::new();
        screen.flush(&mut second, true, &mut previous).unwrap();
        assert!(second.len() < first.len() / 10);
    }

    #[test]
    fn changed_cell_is_erased_without_a_full_clear() {
        let mut previous = Vec::new();
        let mut first = Screen::new(10, 2);
        first.put(3, 0, 'X', Color::White);
        first.flush(&mut Vec::new(), true, &mut previous).unwrap();

        let second = Screen::new(10, 2);
        let mut output = Vec::new();
        second.flush(&mut output, true, &mut previous).unwrap();
        assert!(!output.windows(3).any(|bytes| bytes == b"[2J"));
        assert!(output.contains(&b' '));
    }

    #[test]
    fn every_spawnable_original_has_frames_and_color_masks() {
        for sprite in ORIGINAL_SPRITES {
            let art =
                original_art::find(sprite.art).unwrap_or_else(|| panic!("missing {}", sprite.art));
            assert!(!art.frames.is_empty(), "{} has no frames", sprite.art);
            if let Some(mask) = sprite.mask {
                let masks = original_art::find(mask).unwrap_or_else(|| panic!("missing {mask}"));
                assert!(!masks.frames.is_empty(), "{mask} has no frames");
            }
        }
    }

    #[test]
    fn directional_art_moves_in_the_direction_it_faces() {
        for (key, expected) in [
            ("add_plane.plane_right", 1),
            ("add_plane.plane_left", -1),
            ("add_chicken.right_chicken", 1),
            ("add_chicken.left_chicken", -1),
            ("add_dog.dog_right", 1),
            ("add_dog.dog_left", -1),
            ("add_segway.composite_right", 1),
            ("add_segway.composite_left", -1),
            ("add_scooter.scooter_right", 1),
            ("add_scooter.scooter_left", -1),
            ("add_knight.composite_right", 1),
            ("add_knight.composite_left", -1),
            ("add_elephant.composite_right", 1),
            ("add_elephant.composite_left", -1),
        ] {
            assert_eq!(sprite_direction(key), expected, "{key}");
        }
    }

    #[test]
    fn rocket_launch_profile_matches_the_original() {
        let profile = [
            (0.0, 0, 10),
            (0.0, 1, 3),
            (-0.25, 1, 10),
            (-0.5, 2, 10),
            (-1.0, 2, 30),
        ];
        assert_eq!(profile.iter().map(|(_, _, ticks)| ticks).sum::<i32>(), 63);
        let rise: f64 = profile
            .iter()
            .map(|(dy, _, ticks)| dy * f64::from(*ticks))
            .sum();
        assert_eq!(rise, -37.5);
    }

    #[test]
    fn interpolated_paths_reach_the_requested_delta() {
        let path = interpolate_path(-20.0, 80.0, 4.0, -6.0, &[0, 1], 25);
        assert_eq!(path.len(), 25);
        assert!((path.iter().map(|step| step.dx).sum::<f64>() - 100.0).abs() < 1e-9);
        assert!((path.iter().map(|step| step.dy).sum::<f64>() + 10.0).abs() < 1e-9);
        assert_eq!(
            path.iter()
                .map(|step| step.frame)
                .take(4)
                .collect::<Vec<_>>(),
            [0, 1, 0, 1]
        );
    }

    #[test]
    fn variant_sets_are_not_spawned_as_independent_actors() {
        for invalid in ["barrel", "pumpkin", "flames"] {
            assert!(!ORIGINAL_SPRITES.iter().any(|sprite| sprite.name == invalid));
        }
        assert_eq!(original_frame_rate("car"), 0.0);
        assert_eq!(original_art::find("add_car.cars").unwrap().frames.len(), 6);
    }

    #[test]
    fn tree_life_thresholds_match_perl() {
        assert_eq!(
            [0, 5, 10, 15, 20, 30, 50, 65, 80, 90].map(tree_life_frame),
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
        );
    }

    #[test]
    fn long_sign_values_are_ellipsized_inside_the_box() {
        let line = center("Raleigh, North Carolina, United States", 28);
        assert_eq!(line.chars().count(), 28);
        assert_eq!(line, "Raleigh, North Carolina, ...");
    }

    #[test]
    fn sign_omits_country_but_preserves_city_and_region() {
        assert_eq!(
            sign_place("Raleigh, North Carolina, United States"),
            "Raleigh, North Carolina"
        );
        assert_eq!(sign_place("Paris, France"), "Paris");
        assert_eq!(sign_place("35.780, -78.640"), "35.780, -78.640");
    }

    #[test]
    fn mario_barrels_finish_crossing_after_mario_exits() {
        assert!(should_keep_entity("barrel", true, 260.0, 40.0, 180, 9, 5));
        assert!(should_keep_entity("barrel", true, 20.0, 40.0, 180, 9, 5));
        assert!(!should_keep_entity("barrel", true, -10.0, 40.0, 180, 9, 5));
        assert!(!should_keep_entity("car", true, 260.0, 40.0, 180, 29, 6));
    }

    #[test]
    fn mario_can_be_excluded_while_a_previous_scene_is_active() {
        let mut rng = rand::rng();
        for _ in 0..1_000 {
            assert_ne!(weighted_sprite(&mut rng, 20, false).unwrap().name, "mario");
        }
    }

    #[test]
    fn authored_paths_cycle_after_the_last_step() {
        let steps = [
            PathStep {
                dx: 1.0,
                dy: -1.0,
                frame: 1,
            },
            PathStep {
                dx: 1.0,
                dy: 1.0,
                frame: 2,
            },
        ];
        let mut cursor = 0;
        assert_eq!(next_path_step(&steps, &mut cursor), Some(steps[0]));
        assert_eq!(next_path_step(&steps, &mut cursor), Some(steps[1]));
        assert_eq!(next_path_step(&steps, &mut cursor), Some(steps[0]));
        assert_eq!(cursor, 1);
    }
}
