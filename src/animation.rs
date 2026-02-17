use crate::git_engine::GitData;
use rand::Rng;
use ratatui::style::Color;

#[derive(Clone, Debug, PartialEq)]
pub enum ParticleKind {
    CommitRain,
    MergeLightning,
    ConflictStorm,
    Star,
    MatrixCode,
    Ember,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub ch: char,
    pub color: Color,
    pub kind: ParticleKind,
    pub lifetime: u32,
    pub max_lifetime: u32,
}

#[derive(Clone, Debug)]
pub struct LightningBolt {
    pub segments: Vec<(f64, f64)>,
    pub color: Color,
    pub lifetime: u8,
}

pub struct AnimationState {
    pub particles: Vec<Particle>,
    pub lightning_bolts: Vec<LightningBolt>,
    pub activity_level: f64,
    pub canvas_width: u16,
    pub canvas_height: u16,
    pub day_mode: bool,
    pub frame: u64,
    spawn_timer: u32,
    lightning_timer: u32,
    star_timer: u32,
}

impl AnimationState {
    pub fn new(git_data: &GitData) -> Self {
        let activity = normalize_activity(git_data.commit_rate);
        let mut state = Self {
            particles: Vec::with_capacity(300),
            lightning_bolts: Vec::new(),
            activity_level: activity,
            canvas_width: 80,
            canvas_height: 40,
            day_mode: activity > 0.2,
            frame: 0,
            spawn_timer: 0,
            lightning_timer: 0,
            star_timer: 0,
        };
        state.seed_particles(git_data);
        state
    }

    pub fn sync(&mut self, git_data: &GitData) {
        self.activity_level = normalize_activity(git_data.commit_rate);
        self.day_mode = self.activity_level > 0.2;
    }

    pub fn update(&mut self, git_data: &GitData, tick: u64) {
        self.frame = tick;
        let w = self.canvas_width as f64;
        let h = self.canvas_height as f64;
        let mut rng = rand::thread_rng();

        // Spawn commit rain
        self.spawn_timer += 1;
        let threshold = if self.activity_level > 0.6 {
            1
        } else if self.activity_level > 0.3 {
            2
        } else {
            4
        };
        if self.spawn_timer >= threshold {
            self.spawn_timer = 0;
            self.spawn_commit_rain(&mut rng, w);
        }

        // Matrix code drizzle every few frames
        if tick % 2 == 0 && rng.gen_bool(0.6) {
            self.spawn_matrix_code(&mut rng, w);
        }

        // Ember particles for active repos
        if self.activity_level > 0.4 && tick % 3 == 0 {
            self.spawn_ember(&mut rng, w, h);
        }

        // Merge lightning
        self.lightning_timer += 1;
        let lightning_interval = if git_data.merge_count > 5 {
            30u32
        } else if git_data.merge_count > 0 {
            60
        } else {
            120
        };
        if self.lightning_timer >= lightning_interval {
            self.lightning_timer = 0;
            self.spawn_lightning(&mut rng, w, h);
        }

        // Conflict storm
        if git_data.has_conflicts && tick % 3 == 0 {
            self.spawn_storm(&mut rng, w, h);
        }

        // Starfield for night mode
        if !self.day_mode {
            self.star_timer += 1;
            if self.star_timer >= 8 {
                self.star_timer = 0;
                self.spawn_star(&mut rng, w, h);
            }
        }

        // Update particles
        self.particles.retain_mut(|p| {
            p.x += p.vx;
            p.y += p.vy;

            match p.kind {
                ParticleKind::CommitRain | ParticleKind::MatrixCode => {
                    p.vy += 0.05; // gravity drip
                }
                ParticleKind::ConflictStorm => {
                    p.vx += rng.gen_range(-0.2..0.2);
                    p.vy += rng.gen_range(-0.15..0.15);
                    p.vx = p.vx.clamp(-1.2, 1.2);
                    p.vy = p.vy.clamp(-1.2, 1.2);
                }
                ParticleKind::Ember => {
                    p.vx += rng.gen_range(-0.05..0.05);
                    p.vy -= 0.02; // float upward
                }
                _ => {}
            }

            p.lifetime += 1;
            p.y >= 0.0 && p.y <= h + 2.0 && p.x >= 0.0 && p.x <= w + 2.0
                && p.lifetime < p.max_lifetime
        });

        // Update lightning bolts
        self.lightning_bolts.retain_mut(|bolt| {
            bolt.lifetime = bolt.lifetime.saturating_sub(1);
            bolt.lifetime > 0
        });

        // Cap particles
        if self.particles.len() > 450 {
            self.particles.drain(0..80);
        }
    }

    fn seed_particles(&mut self, git_data: &GitData) {
        let mut rng = rand::thread_rng();
        let w = self.canvas_width as f64;
        let h = self.canvas_height as f64;
        let count = (8 + (self.activity_level * 30.0) as usize).min(60);
        for i in 0..count {
            let mut p = make_commit_particle(&mut rng, w, &self.day_mode);
            // Spread seeds across the canvas vertically
            p.y = (i as f64 / count as f64) * h;
            self.particles.push(p);
        }
        // Pre-seed stars for night repos
        if !self.day_mode {
            for _ in 0..40 {
                self.spawn_star(&mut rng, w, h);
            }
        }
        let _ = git_data;
    }

    fn spawn_commit_rain(&mut self, rng: &mut impl Rng, w: f64) {
        let count = if self.activity_level > 0.7 { 3 } else { 1 };
        for _ in 0..count {
            self.particles.push(make_commit_particle(rng, w, &self.day_mode));
        }
    }

    fn spawn_matrix_code(&mut self, rng: &mut impl Rng, w: f64) {
        let matrix_chars = ['0', '1', '╎', '┊', '│', '▏'];
        let color = if self.day_mode {
            Color::Rgb(0, 220, 60)
        } else {
            Color::Rgb(0, 140, 35)
        };
        self.particles.push(Particle {
            x: rng.gen_range(0.0..w),
            y: 0.0,
            vx: 0.0,
            vy: rng.gen_range(0.4..1.2),
            ch: matrix_chars[rng.gen_range(0..matrix_chars.len())],
            color,
            kind: ParticleKind::MatrixCode,
            lifetime: 0,
            max_lifetime: rng.gen_range(25..70),
        });
    }

    fn spawn_ember(&mut self, rng: &mut impl Rng, w: f64, h: f64) {
        let ember_chars = ['·', '∙', '•', '◦', '˙'];
        let ember_colors = [
            Color::Rgb(255, 140, 0),
            Color::Rgb(255, 80, 0),
            Color::Rgb(255, 200, 50),
            Color::Rgb(255, 60, 60),
        ];
        self.particles.push(Particle {
            x: rng.gen_range(0.0..w),
            y: h,
            vx: rng.gen_range(-0.3..0.3),
            vy: -rng.gen_range(0.2..0.8),
            ch: ember_chars[rng.gen_range(0..ember_chars.len())],
            color: ember_colors[rng.gen_range(0..ember_colors.len())],
            kind: ParticleKind::Ember,
            lifetime: 0,
            max_lifetime: rng.gen_range(20..50),
        });
    }

    fn spawn_lightning(&mut self, rng: &mut impl Rng, w: f64, h: f64) {
        let start_x = rng.gen_range(w * 0.15..w * 0.85);
        let mut segments = vec![(start_x, 0.0)];
        let mut x = start_x;
        for _ in 0..rng.gen_range(6..14) {
            x += rng.gen_range(-5.0..5.0);
            x = x.clamp(1.0, w - 1.0);
            let y = segments.last().unwrap().1 + rng.gen_range(2.0..5.0);
            if y > h * 0.7 {
                break;
            }
            segments.push((x, y));
        }

        let color = [
            Color::Rgb(255, 255, 0),
            Color::Rgb(220, 220, 255),
            Color::Rgb(0, 255, 255),
            Color::Rgb(255, 180, 0),
        ][rng.gen_range(0..4)];

        self.lightning_bolts.push(LightningBolt {
            segments,
            color,
            lifetime: rng.gen_range(6..18),
        });

        // Burst particles at strike
        for _ in 0..10 {
            let angle = rng.gen_range(0.0f64..std::f64::consts::TAU);
            let speed = rng.gen_range(0.3..2.0);
            self.particles.push(Particle {
                x: start_x,
                y: 1.0,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed.abs() + 0.3,
                ch: ['⚡', '✦', '★', '·', '✧'][rng.gen_range(0..5)],
                color: Color::Rgb(255, 255, 120),
                kind: ParticleKind::MergeLightning,
                lifetime: 0,
                max_lifetime: rng.gen_range(10..25),
            });
        }
    }

    fn spawn_storm(&mut self, rng: &mut impl Rng, w: f64, h: f64) {
        let storm_chars = ['~', '*', '@', '#', '!', '×', '✕', '▒'];
        let storm_colors = [
            Color::Rgb(255, 50, 50),
            Color::Rgb(255, 80, 0),
            Color::Rgb(200, 0, 80),
            Color::Rgb(255, 0, 100),
        ];
        for _ in 0..4 {
            let angle = rng.gen_range(0.0f64..std::f64::consts::TAU);
            let speed = rng.gen_range(0.2..1.2);
            self.particles.push(Particle {
                x: rng.gen_range(0.0..w),
                y: rng.gen_range(0.0..h),
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                ch: storm_chars[rng.gen_range(0..storm_chars.len())],
                color: storm_colors[rng.gen_range(0..storm_colors.len())],
                kind: ParticleKind::ConflictStorm,
                lifetime: 0,
                max_lifetime: rng.gen_range(12..35),
            });
        }
    }

    fn spawn_star(&mut self, rng: &mut impl Rng, w: f64, h: f64) {
        let star_chars = ['·', '∙', '✦', '★', '✧', '⋆', '˙'];
        let star_colors = [
            Color::Rgb(180, 180, 255),
            Color::Rgb(255, 255, 200),
            Color::Rgb(200, 220, 255),
            Color::Rgb(255, 200, 200),
        ];
        self.particles.push(Particle {
            x: rng.gen_range(0.0..w),
            y: rng.gen_range(0.0..h),
            vx: 0.0,
            vy: 0.0,
            ch: star_chars[rng.gen_range(0..star_chars.len())],
            color: star_colors[rng.gen_range(0..star_colors.len())],
            kind: ParticleKind::Star,
            lifetime: 0,
            max_lifetime: rng.gen_range(60..200),
        });
    }
}

fn make_commit_particle(rng: &mut impl Rng, w: f64, day_mode: &bool) -> Particle {
    let rain_chars = ['|', ':', '.', '*', '▓', '░', '│', '╎', '┊', '⋮', '●', '○', '◉'];
    let day_colors = [
        Color::Rgb(0, 255, 65),
        Color::Rgb(57, 255, 20),
        Color::Rgb(0, 200, 100),
        Color::Rgb(255, 215, 0),
        Color::Rgb(30, 144, 255),
        Color::Rgb(0, 255, 255),
        Color::Rgb(255, 165, 0),
        Color::Rgb(255, 100, 150),
        Color::Rgb(180, 255, 180),
        Color::Rgb(255, 255, 100),
    ];
    let night_colors = [
        Color::Rgb(0, 100, 30),
        Color::Rgb(0, 80, 50),
        Color::Rgb(20, 60, 120),
        Color::Rgb(80, 60, 0),
        Color::Rgb(0, 80, 100),
    ];
    let colors = if *day_mode { &day_colors[..] } else { &night_colors[..] };
    let speed = rng.gen_range(0.3..1.5) * if *day_mode { 1.5 } else { 0.6 };

    Particle {
        x: rng.gen_range(0.0..w),
        y: 0.0,
        vx: rng.gen_range(-0.08..0.08),
        vy: speed,
        ch: rain_chars[rng.gen_range(0..rain_chars.len())],
        color: colors[rng.gen_range(0..colors.len())],
        kind: ParticleKind::CommitRain,
        lifetime: 0,
        max_lifetime: rng.gen_range(20..55),
    }
}

pub fn normalize_activity(commits_per_hour: f64) -> f64 {
    (commits_per_hour / 20.0).clamp(0.0, 1.0)
}
