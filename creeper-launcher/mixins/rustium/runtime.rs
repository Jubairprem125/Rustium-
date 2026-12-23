// Rustium v1.0.1 core runtime for Creeper Launcher v1.0.2 (Horizon 26.3, API 415).
// Injected as `crate::game::rustium`. Pure `std`, safe Rust only, lock-free hot paths
// except uncontended single-frame mutexes for the 60-sample p90 window, frame pacer, and UI draft.

use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
};

pub const ID: &str = "rustium";
pub const NAME: &str = "Rustium";
pub const VERSION: &str = "1.0.1";
pub const DESCRIPTION: &str = "Sodium-style graphics & Sodium Extra customizer with p90 FPS stabilizer, dynamic resolution, HUD overlay, and big-farm redstone/hopper/piston anti-freeze optimization.";

pub const INFINITE_PICKUP_DELAY: u32 = u32::MAX;
const MAX_SAMPLE_NS: u64 = 250_000_000;
const RING_LEN: usize = 60;
const FPS_RING_LEN: usize = 120;

const FPS_TIERS: [u32; 6] = [30, 40, 45, 60, 90, 120];
const STAB_DOWN_FRAMES: u32 = 45;
const STAB_UP_FRAMES: u32 = 300;
const STAB_COOLDOWN_FRAMES: u32 = 180;

const DYN_RES_DOWN_FRAMES: u32 = 40;
const DYN_RES_UP_FRAMES: u32 = 160;
const DYN_RES_COOLDOWN_FRAMES: u32 = 90;

const DIST_DOWN_FRAMES: u32 = 120;
const DIST_UP_FRAMES: u32 = 360;
const DIST_COOLDOWN_FRAMES: u32 = 240;

pub const TAB_NAMES: [&str; 7] = [
    "General",
    "Quality",
    "Performance",
    "Anim & Part.",
    "Details & Fog",
    "Redstone",
    "Stabilizer",
];
pub const PRESET_NAMES: [&str; 5] = ["Potato", "Ultra FPS", "Balanced", "Fancy", "Custom"];
pub const REDSTONE_MODES: [&str; 3] = ["Off", "Smart", "Farm Turbo"];
pub const HOPPER_MODES: [&str; 3] = ["Off", "Smart", "Aggressive"];
pub const PISTON_MODES: [&str; 4] = ["Off", "Cap 32", "Cap 16", "Skip Far"];
pub const HUD_CORNERS: [&str; 5] = ["Off", "Top-Left", "Top-Right", "Bot-Left", "Bot-Right"];

pub const RES_SCALE_STEPS: [u32; 9] = [35, 50, 60, 70, 75, 85, 90, 100, 125];
pub const MIN_RES_STEPS: [u32; 6] = [35, 45, 50, 60, 70, 85];
pub const MAX_FPS_STEPS: [u32; 7] = [30, 40, 45, 60, 90, 120, 260];
pub const TARGET_FPS_STEPS: [u32; 5] = [30, 45, 60, 90, 120];
pub const BIOME_BLEND_STEPS: [i32; 6] = [0, 1, 2, 3, 5, 7];
pub const CLOUD_RANGE_STEPS: [i32; 6] = [2, 4, 8, 12, 16, 32];
pub const WEATHER_RADIUS_STEPS: [i32; 5] = [0, 2, 4, 6, 10];
pub const ENTITY_DIST_STEPS: [u32; 5] = [50, 75, 100, 125, 150];
pub const CHUNK_UPDATE_STEPS: [u32; 8] = [0, 2, 4, 8, 12, 16, 24, 32];
pub const UPLOAD_BUDGET_STEPS: [u32; 7] = [0, 256, 512, 1024, 1536, 2048, 4096];
pub const CHUNK_FADE_STEPS: [u32; 3] = [0, 25, 75];
pub const PARTICLE_CAP_STEPS: [u32; 8] = [0, 100, 250, 500, 750, 1000, 1500, 2000];
pub const ITEM_CAP_STEPS: [u32; 5] = [0, 128, 256, 512, 1024];
pub const FOG_SCALE_STEPS: [u32; 8] = [0, 50, 75, 100, 125, 150, 200, 300];
pub const FLUID_FOG_STEPS: [u32; 6] = [50, 100, 150, 200, 300, 400];
pub const TICK_BUDGET_MS_STEPS: [u32; 6] = [6, 10, 15, 20, 30, 45];
pub const MAX_TICKS_STEPS: [u32; 7] = [512, 1024, 2048, 4096, 8192, 16384, 65536];
pub const RADIUS_STEPS: [u32; 5] = [16, 24, 32, 48, 0]; // 0 = unlimited

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Potato = 0,
    UltraFps = 1,
    Balanced = 2,
    Fancy = 3,
    Custom = 4,
}

impl Preset {
    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => Self::Potato,
            1 => Self::UltraFps,
            2 => Self::Balanced,
            3 => Self::Fancy,
            _ => Self::Custom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub preset: u32,
    // Stabilizer
    pub fps_stabilizer: bool,
    pub target_fps: u32,
    pub dynamic_resolution: bool,
    pub min_res_scale: u32,
    pub dynamic_distance: bool,
    pub min_render_distance: u32,
    pub max_distance_drop: u32,
    pub unfocused_fps: u32,
    pub idle_fps: u32,
    pub idle_seconds: u32,
    // Particles / Cleanup
    pub particle_cap: u32,
    pub rain_splashes: bool,
    pub max_dropped_items: u32,
    pub item_min_age_seconds: u32,
    // Sodium Extra Fog & Details
    pub overworld_fog_pct: u32,
    pub nether_fog_pct: u32,
    pub end_fog_pct: u32,
    pub water_fog_pct: u32,
    pub lava_fog_pct: u32,
    // Big-farm Redstone / Hopper / Piston anti-freeze
    pub redstone_mode: u32,        // 0=Off, 1=Smart, 2=Farm Turbo
    pub redstone_budget_ms: u32,   // 6..45 ms per game tick
    pub redstone_max_ticks: u32,   // 512..65536
    pub hopper_mode: u32,          // 0=Off, 1=Smart, 2=Aggressive
    pub hopper_radius: u32,        // 0=unlim, else blocks
    pub piston_mode: u32,          // 0=Off, 1=Cap 32, 2=Cap 16, 3=Skip Far
    pub piston_radius: u32,        // 0=unlim, else blocks
    // Sodium Extra HUD
    pub hud_corner: u32,           // 0=Off, 1=TL, 2=TR, 3=BL, 4=BR
    pub hud_fps: bool,
    pub hud_frametime: bool,
    pub hud_coords: bool,
    pub hud_redstone: bool,
    pub hud_scaler: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            preset: Preset::UltraFps as u32,
            fps_stabilizer: true,
            target_fps: 60,
            dynamic_resolution: true,
            min_res_scale: 50,
            dynamic_distance: true,
            min_render_distance: 4,
            max_distance_drop: 4,
            unfocused_fps: 10,
            idle_fps: 20,
            idle_seconds: 20,
            particle_cap: 500,
            rain_splashes: false,
            max_dropped_items: 256,
            item_min_age_seconds: 30,
            overworld_fog_pct: 100,
            nether_fog_pct: 100,
            end_fog_pct: 100,
            water_fog_pct: 150,
            lava_fog_pct: 150,
            redstone_mode: 1,
            redstone_budget_ms: 15,
            redstone_max_ticks: 4096,
            hopper_mode: 1,
            hopper_radius: 32,
            piston_mode: 1,
            piston_radius: 32,
            hud_corner: 1,
            hud_fps: true,
            hud_frametime: true,
            hud_coords: false,
            hud_redstone: true,
            hud_scaler: true,
        }
    }
}

/// Complete snapshot of both engine graphics/extras options and Rustium settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FullDraft {
    pub r: Settings,
    // Vanilla / Horizon engine options
    pub render_distance: i32,
    pub simulation_distance: i32,
    pub max_fps: u32,
    pub vsync: bool,
    pub smooth_lighting: bool,
    pub biome_blend: i32,
    pub cutout_leaves: bool,
    pub clouds_mode: u8, // 0=Off, 1=Fast, 2=Fancy
    pub cloud_range: i32,
    pub weather: bool,
    pub weather_radius: i32,
    pub fog: bool,
    pub sky: bool,
    pub animated_textures: bool,
    pub dither_cutout_mips: bool,
    pub vignette: bool,
    pub improved_transparency: bool,
    pub fxaa: bool,
    pub taa: bool,
    pub upscaling: u8, // 0=Native,1=Quality,2=Balanced,3=Performance,4=UltraPerf
    pub mipmap_levels: i32,
    pub cave_culling: bool,
    pub entity_culling: bool,
    pub entity_distance_pct: u32,
    pub entity_shadows: bool,
    pub chunk_updates: u32,
    pub upload_budget_kib: u32,
    pub chunk_fade_cs: u32, // hundredths of sec: 0, 25, 75
    pub particles: u8,      // 0=All,1=Decreased,2=Minimal
    pub resolution_scale: u32,
    pub present_mode: u8,   // 0=Auto,1=Fifo,2=Mailbox,3=Immediate
    pub pacing_precise: bool,
    pub battery: bool,
    pub overlay_idx: u8,    // 0=Off,1=Fps,2=Graph
    pub shadow_cache: bool,
    pub gamma_boost: bool,
    pub dynamic_lights: bool,
    pub view_bobbing: bool,
    pub reduced_debug_info: bool,
}

impl Default for FullDraft {
    fn default() -> Self {
        Self {
            r: Settings::default(),
            render_distance: 8,
            simulation_distance: 6,
            max_fps: 60,
            vsync: false,
            smooth_lighting: false,
            biome_blend: 1,
            cutout_leaves: false,
            clouds_mode: 1,
            cloud_range: 8,
            weather: true,
            weather_radius: 2,
            fog: true,
            sky: true,
            animated_textures: false,
            dither_cutout_mips: false,
            vignette: false,
            improved_transparency: false,
            fxaa: false,
            taa: false,
            upscaling: 0,
            mipmap_levels: 1,
            cave_culling: true,
            entity_culling: true,
            entity_distance_pct: 75,
            entity_shadows: false,
            chunk_updates: 8,
            upload_budget_kib: 1024,
            chunk_fade_cs: 0,
            particles: 1,
            resolution_scale: 70,
            present_mode: 1,
            pacing_precise: false,
            battery: false,
            overlay_idx: 0,
            shadow_cache: true,
            gamma_boost: false,
            dynamic_lights: false,
            view_bobbing: true,
            reduced_debug_info: false,
        }
    }
}

pub fn apply_preset_to_draft(d: &mut FullDraft, preset: Preset) {
    d.r.preset = preset as u32;
    match preset {
        Preset::Potato => {
            d.render_distance = 5;
            d.simulation_distance = 5;
            d.max_fps = 60;
            d.vsync = false;
            d.smooth_lighting = false;
            d.biome_blend = 0;
            d.cutout_leaves = false;
            d.clouds_mode = 0;
            d.cloud_range = 4;
            d.weather = false;
            d.weather_radius = 0;
            d.fog = false;
            d.sky = false;
            d.animated_textures = false;
            d.dither_cutout_mips = false;
            d.vignette = false;
            d.improved_transparency = false;
            d.fxaa = false;
            d.taa = false;
            d.upscaling = 0;
            d.mipmap_levels = 0;
            d.cave_culling = true;
            d.entity_culling = true;
            d.entity_distance_pct = 50;
            d.entity_shadows = false;
            d.chunk_updates = 6;
            d.upload_budget_kib = 512;
            d.chunk_fade_cs = 0;
            d.particles = 2;
            d.resolution_scale = 50;
            d.present_mode = 1;
            d.pacing_precise = false;
            d.battery = true;
            d.shadow_cache = true;
            d.dynamic_lights = false;
            d.r.fps_stabilizer = true;
            d.r.target_fps = 30;
            d.r.dynamic_resolution = true;
            d.r.min_res_scale = 35;
            d.r.dynamic_distance = true;
            d.r.min_render_distance = 3;
            d.r.max_distance_drop = 3;
            d.r.particle_cap = 150;
            d.r.rain_splashes = false;
            d.r.max_dropped_items = 128;
            d.r.overworld_fog_pct = 0;
            d.r.nether_fog_pct = 0;
            d.r.end_fog_pct = 0;
            d.r.redstone_mode = 2;
            d.r.redstone_budget_ms = 10;
            d.r.redstone_max_ticks = 2048;
            d.r.hopper_mode = 2;
            d.r.hopper_radius = 24;
            d.r.piston_mode = 2;
            d.r.piston_radius = 24;
        }
        Preset::UltraFps => {
            d.render_distance = 8;
            d.simulation_distance = 6;
            d.max_fps = 60;
            d.vsync = false;
            d.smooth_lighting = false;
            d.biome_blend = 1;
            d.cutout_leaves = false;
            d.clouds_mode = 1;
            d.cloud_range = 8;
            d.weather = true;
            d.weather_radius = 2;
            d.fog = true;
            d.sky = true;
            d.animated_textures = false;
            d.dither_cutout_mips = false;
            d.vignette = false;
            d.improved_transparency = false;
            d.fxaa = false;
            d.taa = false;
            d.upscaling = 0;
            d.mipmap_levels = 1;
            d.cave_culling = true;
            d.entity_culling = true;
            d.entity_distance_pct = 75;
            d.entity_shadows = false;
            d.chunk_updates = 8;
            d.upload_budget_kib = 1024;
            d.chunk_fade_cs = 0;
            d.particles = 1;
            d.resolution_scale = 70;
            d.present_mode = 1;
            d.pacing_precise = false;
            d.battery = false;
            d.shadow_cache = true;
            d.dynamic_lights = false;
            d.r.fps_stabilizer = true;
            d.r.target_fps = 60;
            d.r.dynamic_resolution = true;
            d.r.min_res_scale = 50;
            d.r.dynamic_distance = true;
            d.r.min_render_distance = 4;
            d.r.max_distance_drop = 4;
            d.r.particle_cap = 500;
            d.r.rain_splashes = false;
            d.r.max_dropped_items = 256;
            d.r.overworld_fog_pct = 100;
            d.r.nether_fog_pct = 100;
            d.r.end_fog_pct = 100;
            d.r.redstone_mode = 1;
            d.r.redstone_budget_ms = 15;
            d.r.redstone_max_ticks = 4096;
            d.r.hopper_mode = 1;
            d.r.hopper_radius = 32;
            d.r.piston_mode = 1;
            d.r.piston_radius = 32;
        }
        Preset::Balanced => {
            d.render_distance = 10;
            d.simulation_distance = 8;
            d.max_fps = 60;
            d.vsync = true;
            d.smooth_lighting = true;
            d.biome_blend = 2;
            d.cutout_leaves = false;
            d.clouds_mode = 1;
            d.cloud_range = 12;
            d.weather = true;
            d.weather_radius = 4;
            d.fog = true;
            d.sky = true;
            d.animated_textures = true;
            d.dither_cutout_mips = false;
            d.vignette = false;
            d.improved_transparency = false;
            d.fxaa = false;
            d.taa = false;
            d.upscaling = 0;
            d.mipmap_levels = 2;
            d.cave_culling = true;
            d.entity_culling = true;
            d.entity_distance_pct = 100;
            d.entity_shadows = true;
            d.chunk_updates = 12;
            d.upload_budget_kib = 1536;
            d.chunk_fade_cs = 25;
            d.particles = 1;
            d.resolution_scale = 85;
            d.present_mode = 1;
            d.pacing_precise = false;
            d.battery = false;
            d.shadow_cache = true;
            d.r.fps_stabilizer = true;
            d.r.target_fps = 60;
            d.r.dynamic_resolution = true;
            d.r.min_res_scale = 65;
            d.r.dynamic_distance = true;
            d.r.min_render_distance = 6;
            d.r.max_distance_drop = 4;
            d.r.particle_cap = 1000;
            d.r.rain_splashes = true;
            d.r.max_dropped_items = 256;
            d.r.overworld_fog_pct = 100;
            d.r.nether_fog_pct = 100;
            d.r.end_fog_pct = 100;
            d.r.redstone_mode = 1;
            d.r.redstone_budget_ms = 20;
            d.r.redstone_max_ticks = 8192;
            d.r.hopper_mode = 1;
            d.r.hopper_radius = 48;
            d.r.piston_mode = 1;
            d.r.piston_radius = 48;
        }
        Preset::Fancy => {
            d.render_distance = 12;
            d.simulation_distance = 10;
            d.max_fps = 60;
            d.vsync = true;
            d.smooth_lighting = true;
            d.biome_blend = 5;
            d.cutout_leaves = true;
            d.clouds_mode = 2;
            d.cloud_range = 32;
            d.weather = true;
            d.weather_radius = 10;
            d.fog = true;
            d.sky = true;
            d.animated_textures = true;
            d.dither_cutout_mips = false;
            d.vignette = true;
            d.improved_transparency = false;
            d.fxaa = false;
            d.taa = false;
            d.upscaling = 0;
            d.mipmap_levels = 4;
            d.cave_culling = true;
            d.entity_culling = true;
            d.entity_distance_pct = 100;
            d.entity_shadows = true;
            d.chunk_updates = 16;
            d.upload_budget_kib = 2048;
            d.chunk_fade_cs = 75;
            d.particles = 0;
            d.resolution_scale = 100;
            d.present_mode = 0;
            d.pacing_precise = false;
            d.battery = false;
            d.shadow_cache = true;
            d.r.fps_stabilizer = false;
            d.r.target_fps = 60;
            d.r.dynamic_resolution = false;
            d.r.min_res_scale = 75;
            d.r.dynamic_distance = false;
            d.r.min_render_distance = 6;
            d.r.max_distance_drop = 4;
            d.r.particle_cap = 2000;
            d.r.rain_splashes = true;
            d.r.max_dropped_items = 512;
            d.r.overworld_fog_pct = 100;
            d.r.nether_fog_pct = 100;
            d.r.end_fog_pct = 100;
            d.r.redstone_mode = 1;
            d.r.redstone_budget_ms = 30;
            d.r.redstone_max_ticks = 16384;
            d.r.hopper_mode = 0;
            d.r.hopper_radius = 0;
            d.r.piston_mode = 0;
            d.r.piston_radius = 0;
        }
        Preset::Custom => {}
    }
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Self {
        let mut s = Self::default();
        if let Some(v) = get("enabled") { s.enabled = parse_bool(&v); }
        if let Some(v) = get("preset").and_then(|x| x.parse::<u32>().ok()) { s.preset = v.min(4); }
        if let Some(v) = get("fps_stabilizer") { s.fps_stabilizer = parse_bool(&v); }
        if let Some(v) = get("target_fps").and_then(|x| x.parse::<u32>().ok()) { s.target_fps = v.clamp(30, 120); }
        if let Some(v) = get("dynamic_resolution") { s.dynamic_resolution = parse_bool(&v); }
        if let Some(v) = get("min_res_scale").and_then(|x| x.parse::<u32>().ok()) { s.min_res_scale = v.clamp(35, 85); }
        if let Some(v) = get("dynamic_distance") { s.dynamic_distance = parse_bool(&v); }
        if let Some(v) = get("min_render_distance").and_then(|x| x.parse::<u32>().ok()) { s.min_render_distance = v.clamp(2, 12); }
        if let Some(v) = get("max_distance_drop").and_then(|x| x.parse::<u32>().ok()) { s.max_distance_drop = v.clamp(0, 8); }
        if let Some(v) = get("unfocused_fps").and_then(|x| x.parse::<u32>().ok()) { s.unfocused_fps = v.clamp(5, 60); }
        if let Some(v) = get("idle_fps").and_then(|x| x.parse::<u32>().ok()) { s.idle_fps = v.clamp(10, 60); }
        if let Some(v) = get("idle_seconds").and_then(|x| x.parse::<u32>().ok()) { s.idle_seconds = v.clamp(10, 120); }
        if let Some(v) = get("particle_cap").and_then(|x| x.parse::<u32>().ok()) { s.particle_cap = v.min(3000); }
        if let Some(v) = get("rain_splashes") { s.rain_splashes = parse_bool(&v); }
        if let Some(v) = get("max_dropped_items").and_then(|x| x.parse::<u32>().ok()) { s.max_dropped_items = v.min(1024); }
        if let Some(v) = get("item_min_age_seconds").and_then(|x| x.parse::<u32>().ok()) { s.item_min_age_seconds = v.clamp(10, 120); }
        if let Some(v) = get("overworld_fog_pct").and_then(|x| x.parse::<u32>().ok()) { s.overworld_fog_pct = v.min(300); }
        if let Some(v) = get("nether_fog_pct").and_then(|x| x.parse::<u32>().ok()) { s.nether_fog_pct = v.min(300); }
        if let Some(v) = get("end_fog_pct").and_then(|x| x.parse::<u32>().ok()) { s.end_fog_pct = v.min(300); }
        if let Some(v) = get("water_fog_pct").and_then(|x| x.parse::<u32>().ok()) { s.water_fog_pct = v.clamp(50, 400); }
        if let Some(v) = get("lava_fog_pct").and_then(|x| x.parse::<u32>().ok()) { s.lava_fog_pct = v.clamp(50, 400); }
        if let Some(v) = get("redstone_mode").and_then(|x| x.parse::<u32>().ok()) { s.redstone_mode = v.min(2); }
        if let Some(v) = get("redstone_budget_ms").and_then(|x| x.parse::<u32>().ok()) { s.redstone_budget_ms = v.clamp(6, 45); }
        if let Some(v) = get("redstone_max_ticks").and_then(|x| x.parse::<u32>().ok()) { s.redstone_max_ticks = v.clamp(512, 65536); }
        if let Some(v) = get("hopper_mode").and_then(|x| x.parse::<u32>().ok()) { s.hopper_mode = v.min(2); }
        if let Some(v) = get("hopper_radius").and_then(|x| x.parse::<u32>().ok()) { s.hopper_radius = v.min(64); }
        if let Some(v) = get("piston_mode").and_then(|x| x.parse::<u32>().ok()) { s.piston_mode = v.min(3); }
        if let Some(v) = get("piston_radius").and_then(|x| x.parse::<u32>().ok()) { s.piston_radius = v.min(64); }
        if let Some(v) = get("hud_corner").and_then(|x| x.parse::<u32>().ok()) { s.hud_corner = v.min(4); }
        if let Some(v) = get("hud_fps") { s.hud_fps = parse_bool(&v); }
        if let Some(v) = get("hud_frametime") { s.hud_frametime = parse_bool(&v); }
        if let Some(v) = get("hud_coords") { s.hud_coords = parse_bool(&v); }
        if let Some(v) = get("hud_redstone") { s.hud_redstone = parse_bool(&v); }
        if let Some(v) = get("hud_scaler") { s.hud_scaler = parse_bool(&v); }
        s
    }

    pub fn stored(self) -> [(&'static str, String); 34] {
        [
            ("enabled", fmt_bool(self.enabled)),
            ("preset", self.preset.to_string()),
            ("fps_stabilizer", fmt_bool(self.fps_stabilizer)),
            ("target_fps", self.target_fps.to_string()),
            ("dynamic_resolution", fmt_bool(self.dynamic_resolution)),
            ("min_res_scale", self.min_res_scale.to_string()),
            ("dynamic_distance", fmt_bool(self.dynamic_distance)),
            ("min_render_distance", self.min_render_distance.to_string()),
            ("max_distance_drop", self.max_distance_drop.to_string()),
            ("unfocused_fps", self.unfocused_fps.to_string()),
            ("idle_fps", self.idle_fps.to_string()),
            ("idle_seconds", self.idle_seconds.to_string()),
            ("particle_cap", self.particle_cap.to_string()),
            ("rain_splashes", fmt_bool(self.rain_splashes)),
            ("max_dropped_items", self.max_dropped_items.to_string()),
            ("item_min_age_seconds", self.item_min_age_seconds.to_string()),
            ("overworld_fog_pct", self.overworld_fog_pct.to_string()),
            ("nether_fog_pct", self.nether_fog_pct.to_string()),
            ("end_fog_pct", self.end_fog_pct.to_string()),
            ("water_fog_pct", self.water_fog_pct.to_string()),
            ("lava_fog_pct", self.lava_fog_pct.to_string()),
            ("redstone_mode", self.redstone_mode.to_string()),
            ("redstone_budget_ms", self.redstone_budget_ms.to_string()),
            ("redstone_max_ticks", self.redstone_max_ticks.to_string()),
            ("hopper_mode", self.hopper_mode.to_string()),
            ("hopper_radius", self.hopper_radius.to_string()),
            ("piston_mode", self.piston_mode.to_string()),
            ("piston_radius", self.piston_radius.to_string()),
            ("hud_corner", self.hud_corner.to_string()),
            ("hud_fps", fmt_bool(self.hud_fps)),
            ("hud_frametime", fmt_bool(self.hud_frametime)),
            ("hud_coords", fmt_bool(self.hud_coords)),
            ("hud_redstone", fmt_bool(self.hud_redstone)),
            ("hud_scaler", fmt_bool(self.hud_scaler)),
        ]
    }
}

pub fn cycle_u32(steps: &[u32], current: u32) -> u32 {
    if let Some(pos) = steps.iter().position(|v| *v == current) {
        steps[(pos + 1) % steps.len()]
    } else {
        steps.iter().copied().find(|v| *v > current).unwrap_or_else(|| steps.first().copied().unwrap_or(0))
    }
}

pub fn cycle_i32(steps: &[i32], current: i32) -> i32 {
    if let Some(pos) = steps.iter().position(|v| *v == current) {
        steps[(pos + 1) % steps.len()]
    } else {
        steps.iter().copied().find(|v| *v > current).unwrap_or_else(|| steps.first().copied().unwrap_or(0))
    }
}

pub fn pick_step_u32(steps: &[u32], frac: f32) -> u32 {
    if steps.is_empty() {
        return 0;
    }
    let idx = ((frac.clamp(0.0, 1.0) * (steps.len() as f32 - 1.0)).round() as usize).min(steps.len() - 1);
    steps[idx]
}

pub fn pick_step_i32(steps: &[i32], frac: f32) -> i32 {
    if steps.is_empty() {
        return 0;
    }
    let idx = ((frac.clamp(0.0, 1.0) * (steps.len() as f32 - 1.0)).round() as usize).min(steps.len() - 1);
    steps[idx]
}

pub fn step_frac_u32(steps: &[u32], value: u32) -> f32 {
    if steps.len() <= 1 {
        return 0.0;
    }
    let pos = steps.iter().position(|v| *v >= value).unwrap_or(steps.len() - 1);
    pos as f32 / (steps.len() - 1) as f32
}

pub fn step_frac_i32(steps: &[i32], value: i32) -> f32 {
    if steps.len() <= 1 {
        return 0.0;
    }
    let pos = steps.iter().position(|v| *v >= value).unwrap_or(steps.len() - 1);
    pos as f32 / (steps.len() - 1) as f32
}

fn parse_bool(v: &str) -> bool {
    v != "off" && v != "false" && v != "0"
}

fn fmt_bool(on: bool) -> String {
    if on { "on" } else { "off" }.to_owned()
}

pub fn build_mod_buttons(s: Settings) -> Vec<String> {
    let on_off = |b: bool| if b { "ON" } else { "OFF" };
    let preset = PRESET_NAMES.get(s.preset as usize).copied().unwrap_or("Custom");
    let rs_mode = REDSTONE_MODES.get(s.redstone_mode as usize).copied().unwrap_or("Smart");
    let hp_mode = HOPPER_MODES.get(s.hopper_mode as usize).copied().unwrap_or("Smart");
    let hud_pos = HUD_CORNERS.get(s.hud_corner as usize).copied().unwrap_or("Off");
    vec![
        "Open Rustium UI  [Sodium Style]".to_owned(),
        format!("Rustium Engine: {}", on_off(s.enabled)),
        format!("Preset: {preset}"),
        format!("Redstone Farm Guard: {rs_mode}"),
        format!("Idle Hopper Sleep: {hp_mode}"),
        format!("FPS Stabilizer: {} ({} FPS)", on_off(s.fps_stabilizer), s.target_fps),
        format!("HUD Overlay: {hud_pos}"),
        format!(
            "Live {} FPS | p90 {:.1}ms | RS {:.1}ms | Saved {}",
            CUR_FPS.load(Ordering::Relaxed),
            LAST_P90_NS.load(Ordering::Relaxed) as f64 / 1_000_000.0,
            RS_LAST_MS_X10.load(Ordering::Relaxed) as f64 / 10.0,
            RS_FREEZE_SAVES.load(Ordering::Relaxed)
        ),
        "Reset Rustium Defaults".to_owned(),
    ]
}

#[derive(Clone, Copy, Debug)]
pub struct ItemCandidate {
    pub index: usize,
    pub age: u32,
    pub pickup_delay: u32,
    pub dist_sq: f64,
}

pub fn select_excess_items(
    candidates: &[ItemCandidate],
    max_items: usize,
    min_age_ticks: u32,
    protected_radius_sq: f64,
) -> Vec<usize> {
    if max_items == 0 || candidates.len() <= max_items {
        return Vec::new();
    }
    let excess = candidates.len() - max_items;
    let mut eligible: Vec<ItemCandidate> = candidates
        .iter()
        .copied()
        .filter(|c| {
            c.pickup_delay != INFINITE_PICKUP_DELAY
                && c.age >= min_age_ticks
                && c.dist_sq >= protected_radius_sq
        })
        .collect();
    if eligible.is_empty() {
        return Vec::new();
    }
    eligible.sort_by(|a, b| b.age.cmp(&a.age).then_with(|| b.dist_sq.total_cmp(&a.dist_sq)));
    eligible.truncate(excess);
    let mut indices: Vec<usize> = eligible.into_iter().map(|c| c.index).collect();
    indices.sort_unstable_by(|a, b| b.cmp(a));
    indices
}

struct FrameWindow {
    samples: [u64; RING_LEN],
    head: usize,
    filled: usize,
}

impl FrameWindow {
    const fn new() -> Self {
        Self { samples: [0; RING_LEN], head: 0, filled: 0 }
    }

    fn push_and_p90(&mut self, ns: u64) -> u64 {
        let clamped = ns.clamp(500_000, MAX_SAMPLE_NS);
        self.samples[self.head] = clamped;
        self.head = (self.head + 1) % RING_LEN;
        if self.filled < RING_LEN {
            self.filled += 1;
        }
        let mut buf = [0u64; RING_LEN];
        buf[..self.filled].copy_from_slice(&self.samples[..self.filled]);
        buf[..self.filled].sort_unstable();
        let idx = ((self.filled.saturating_mul(9)) / 10).min(self.filled.saturating_sub(1));
        buf[idx]
    }
}

struct FpsTracker {
    samples_ns: [u64; FPS_RING_LEN],
    head: usize,
    filled: usize,
    accum_ns: u64,
    frames: u32,
}

impl FpsTracker {
    const fn new() -> Self {
        Self { samples_ns: [0; FPS_RING_LEN], head: 0, filled: 0, accum_ns: 0, frames: 0 }
    }

    fn push(&mut self, dt_ns: u64) -> Option<(u32, u32)> {
        let dt = dt_ns.clamp(500_000, 1_000_000_000);
        self.samples_ns[self.head] = dt;
        self.head = (self.head + 1) % FPS_RING_LEN;
        if self.filled < FPS_RING_LEN {
            self.filled += 1;
        }
        self.accum_ns = self.accum_ns.saturating_add(dt);
        self.frames = self.frames.saturating_add(1);
        if self.accum_ns < 250_000_000 {
            return None;
        }
        let fps = ((self.frames as f64 * 1_000_000_000.0) / self.accum_ns as f64).round() as u32;
        self.accum_ns = 0;
        self.frames = 0;
        let mut buf = [0u64; FPS_RING_LEN];
        buf[..self.filled].copy_from_slice(&self.samples_ns[..self.filled]);
        buf[..self.filled].sort_unstable();
        let p99_idx = ((self.filled.saturating_mul(99)) / 100).min(self.filled.saturating_sub(1));
        let low_ns = buf[p99_idx].max(1_000_000);
        let low_fps = (1_000_000_000.0 / low_ns as f64).round() as u32;
        Some((fps.min(999), low_fps.min(fps).min(999)))
    }
}

struct FramePacer {
    last_frame: Option<std::time::Instant>,
    average_overshoot_ns: u64,
    last_cap: u32,
}

impl FramePacer {
    const fn new() -> Self {
        Self { last_frame: None, average_overshoot_ns: 0, last_cap: 0 }
    }

    fn reset(&mut self) {
        self.last_frame = None;
        self.average_overshoot_ns = 0;
        self.last_cap = 0;
    }

    fn pace(&mut self, cap: i32, precise: bool) -> u64 {
        if cap <= 0 || cap >= 260 {
            self.reset();
            return 0;
        }
        let cap_u32 = cap as u32;
        if cap_u32 != self.last_cap {
            self.average_overshoot_ns = 0;
            self.last_cap = cap_u32;
        }
        let now = std::time::Instant::now();
        let target_period = std::time::Duration::from_nanos(1_000_000_000 / u64::from(cap_u32));
        let Some(last) = self.last_frame else {
            self.last_frame = Some(now);
            return 0;
        };
        if now.saturating_duration_since(last) > std::time::Duration::from_millis(250) {
            self.last_frame = Some(now);
            return 0;
        }
        let target = last + target_period;
        loop {
            let cur = std::time::Instant::now();
            if cur >= target {
                self.last_frame = Some(cur);
                return cur.saturating_duration_since(now).as_nanos().min(u64::MAX as u128) as u64;
            }
            let remaining = target.saturating_duration_since(cur).as_nanos().min(u64::MAX as u128) as u64;
            let guard = self.average_overshoot_ns.saturating_add(500_000);
            if remaining > guard {
                let expected = remaining - guard;
                let s0 = std::time::Instant::now();
                std::thread::sleep(std::time::Duration::from_nanos(expected));
                let actual = s0.elapsed().as_nanos().min(u64::MAX as u128) as u64;
                let overshoot = actual.saturating_sub(expected);
                if overshoot > 0 && overshoot < 25_000_000 {
                    let ema = (overshoot as f64 * 0.1 + self.average_overshoot_ns as f64 * 0.9) as u64;
                    self.average_overshoot_ns = ema.min(2_000_000);
                }
            } else if precise {
                std::hint::spin_loop();
            } else {
                std::thread::sleep(std::time::Duration::from_micros(50));
            }
        }
    }
}

pub struct UiState {
    pub open: bool,
    pub tab: u32,
    pub scroll: usize,
    pub draft: FullDraft,
    pub live: FullDraft,
    pub dirty: bool,
    pub consumed_press: bool,
    pub apply_pending: bool,
    pub need_remesh: bool,
    pub need_ui_sync: bool,
    pub status_msg: String,
    pub status_until_ms: u64,
}

impl UiState {
    const fn default_const() -> Self {
        Self {
            open: false,
            tab: 0,
            scroll: 0,
            draft: FullDraft {
                r: Settings {
                    enabled: true,
                    preset: Preset::UltraFps as u32,
                    fps_stabilizer: true,
                    target_fps: 60,
                    dynamic_resolution: true,
                    min_res_scale: 50,
                    dynamic_distance: true,
                    min_render_distance: 4,
                    max_distance_drop: 4,
                    unfocused_fps: 10,
                    idle_fps: 20,
                    idle_seconds: 20,
                    particle_cap: 500,
                    rain_splashes: false,
                    max_dropped_items: 256,
                    item_min_age_seconds: 30,
                    overworld_fog_pct: 100,
                    nether_fog_pct: 100,
                    end_fog_pct: 100,
                    water_fog_pct: 150,
                    lava_fog_pct: 150,
                    redstone_mode: 1,
                    redstone_budget_ms: 15,
                    redstone_max_ticks: 4096,
                    hopper_mode: 1,
                    hopper_radius: 32,
                    piston_mode: 1,
                    piston_radius: 32,
                    hud_corner: 1,
                    hud_fps: true,
                    hud_frametime: true,
                    hud_coords: false,
                    hud_redstone: true,
                    hud_scaler: true,
                },
                render_distance: 8,
                simulation_distance: 6,
                max_fps: 60,
                vsync: false,
                smooth_lighting: false,
                biome_blend: 1,
                cutout_leaves: false,
                clouds_mode: 1,
                cloud_range: 8,
                weather: true,
                weather_radius: 2,
                fog: true,
                sky: true,
                animated_textures: false,
                dither_cutout_mips: false,
                vignette: false,
                improved_transparency: false,
                fxaa: false,
                taa: false,
                upscaling: 0,
                mipmap_levels: 1,
                cave_culling: true,
                entity_culling: true,
                entity_distance_pct: 75,
                entity_shadows: false,
                chunk_updates: 8,
                upload_budget_kib: 1024,
                chunk_fade_cs: 0,
                particles: 1,
                resolution_scale: 70,
                present_mode: 1,
                pacing_precise: false,
                battery: false,
                overlay_idx: 0,
                shadow_cache: true,
                gamma_boost: false,
                dynamic_lights: false,
                view_bobbing: true,
                reduced_debug_info: false,
            },
            live: FullDraft {
                r: Settings {
                    enabled: true,
                    preset: Preset::UltraFps as u32,
                    fps_stabilizer: true,
                    target_fps: 60,
                    dynamic_resolution: true,
                    min_res_scale: 50,
                    dynamic_distance: true,
                    min_render_distance: 4,
                    max_distance_drop: 4,
                    unfocused_fps: 10,
                    idle_fps: 20,
                    idle_seconds: 20,
                    particle_cap: 500,
                    rain_splashes: false,
                    max_dropped_items: 256,
                    item_min_age_seconds: 30,
                    overworld_fog_pct: 100,
                    nether_fog_pct: 100,
                    end_fog_pct: 100,
                    water_fog_pct: 150,
                    lava_fog_pct: 150,
                    redstone_mode: 1,
                    redstone_budget_ms: 15,
                    redstone_max_ticks: 4096,
                    hopper_mode: 1,
                    hopper_radius: 32,
                    piston_mode: 1,
                    piston_radius: 32,
                    hud_corner: 1,
                    hud_fps: true,
                    hud_frametime: true,
                    hud_coords: false,
                    hud_redstone: true,
                    hud_scaler: true,
                },
                render_distance: 8,
                simulation_distance: 6,
                max_fps: 60,
                vsync: false,
                smooth_lighting: false,
                biome_blend: 1,
                cutout_leaves: false,
                clouds_mode: 1,
                cloud_range: 8,
                weather: true,
                weather_radius: 2,
                fog: true,
                sky: true,
                animated_textures: false,
                dither_cutout_mips: false,
                vignette: false,
                improved_transparency: false,
                fxaa: false,
                taa: false,
                upscaling: 0,
                mipmap_levels: 1,
                cave_culling: true,
                entity_culling: true,
                entity_distance_pct: 75,
                entity_shadows: false,
                chunk_updates: 8,
                upload_budget_kib: 1024,
                chunk_fade_cs: 0,
                particles: 1,
                resolution_scale: 70,
                present_mode: 1,
                pacing_precise: false,
                battery: false,
                overlay_idx: 0,
                shadow_cache: true,
                gamma_boost: false,
                dynamic_lights: false,
                view_bobbing: true,
                reduced_debug_info: false,
            },
            dirty: false,
            consumed_press: false,
            apply_pending: false,
            need_remesh: false,
            need_ui_sync: false,
            status_msg: String::new(),
            status_until_ms: 0,
        }
    }
}

static FRAME_WINDOW: Mutex<FrameWindow> = Mutex::new(FrameWindow::new());
static FPS_TRACKER: Mutex<FpsTracker> = Mutex::new(FpsTracker::new());
static FRAME_PACER: Mutex<FramePacer> = Mutex::new(FramePacer::new());
pub static UI: Mutex<UiState> = Mutex::new(UiState::default_const());

static LOADED: AtomicBool = AtomicBool::new(false);
static MOD_ACTIVE: AtomicBool = AtomicBool::new(true);
static SET_ENABLED: AtomicBool = AtomicBool::new(true);
static SET_PRESET: AtomicU32 = AtomicU32::new(Preset::UltraFps as u32);
static SET_FPS_STABILIZER: AtomicBool = AtomicBool::new(true);
static SET_TARGET_FPS: AtomicU32 = AtomicU32::new(60);
static SET_DYNAMIC_RES: AtomicBool = AtomicBool::new(true);
static SET_MIN_RES: AtomicU32 = AtomicU32::new(50);
static SET_DYNAMIC_DISTANCE: AtomicBool = AtomicBool::new(true);
static SET_MIN_RENDER_DISTANCE: AtomicU32 = AtomicU32::new(4);
static SET_MAX_DISTANCE_DROP: AtomicU32 = AtomicU32::new(4);
static SET_UNFOCUSED_FPS: AtomicU32 = AtomicU32::new(10);
static SET_IDLE_FPS: AtomicU32 = AtomicU32::new(20);
static SET_IDLE_SECONDS: AtomicU32 = AtomicU32::new(20);
static SET_PARTICLE_CAP: AtomicU32 = AtomicU32::new(500);
static SET_RAIN_SPLASHES: AtomicBool = AtomicBool::new(false);
static SET_MAX_DROPPED_ITEMS: AtomicU32 = AtomicU32::new(256);
static SET_ITEM_MIN_AGE_SECONDS: AtomicU32 = AtomicU32::new(30);
static SET_OW_FOG: AtomicU32 = AtomicU32::new(100);
static SET_NETHER_FOG: AtomicU32 = AtomicU32::new(100);
static SET_END_FOG: AtomicU32 = AtomicU32::new(100);
static SET_WATER_FOG: AtomicU32 = AtomicU32::new(150);
static SET_LAVA_FOG: AtomicU32 = AtomicU32::new(150);
static SET_REDSTONE_MODE: AtomicU32 = AtomicU32::new(1);
static SET_REDSTONE_BUDGET_MS: AtomicU32 = AtomicU32::new(15);
static SET_REDSTONE_MAX_TICKS: AtomicU32 = AtomicU32::new(4096);
static SET_HOPPER_MODE: AtomicU32 = AtomicU32::new(1);
static SET_HOPPER_RADIUS: AtomicU32 = AtomicU32::new(32);
static SET_PISTON_MODE: AtomicU32 = AtomicU32::new(1);
static SET_PISTON_RADIUS: AtomicU32 = AtomicU32::new(32);
static SET_HUD_CORNER: AtomicU32 = AtomicU32::new(1);
static SET_HUD_FPS: AtomicBool = AtomicBool::new(true);
static SET_HUD_FRAMETIME: AtomicBool = AtomicBool::new(true);
static SET_HUD_COORDS: AtomicBool = AtomicBool::new(false);
static SET_HUD_REDSTONE: AtomicBool = AtomicBool::new(true);
static SET_HUD_SCALER: AtomicBool = AtomicBool::new(true);

// Live telemetry atomics
pub static CUR_FPS: AtomicU32 = AtomicU32::new(0);
pub static LOW_FPS: AtomicU32 = AtomicU32::new(0);
static EMA_FRAME_NS: AtomicU64 = AtomicU64::new(0);
pub static LAST_P90_NS: AtomicU64 = AtomicU64::new(0);
static LAST_SLEEP_NS: AtomicU64 = AtomicU64::new(0);
pub static LOCKED_FPS: AtomicU32 = AtomicU32::new(0);
static STAB_SLOW: AtomicU32 = AtomicU32::new(0);
static STAB_FAST: AtomicU32 = AtomicU32::new(0);
static STAB_COOLDOWN: AtomicU32 = AtomicU32::new(0);

static DYN_RES_SCALE: AtomicU32 = AtomicU32::new(100);
pub static LAST_APPLIED_RES: AtomicU32 = AtomicU32::new(100);
static DYN_RES_SLOW: AtomicU32 = AtomicU32::new(0);
static DYN_RES_FAST: AtomicU32 = AtomicU32::new(0);
static DYN_RES_COOLDOWN: AtomicU32 = AtomicU32::new(0);

pub static DISTANCE_DROP: AtomicU32 = AtomicU32::new(0);
static DIST_SLOW: AtomicU32 = AtomicU32::new(0);
static DIST_FAST: AtomicU32 = AtomicU32::new(0);
static DIST_COOLDOWN: AtomicU32 = AtomicU32::new(0);

// Redstone / Hopper / Piston live diagnostics
pub static RS_QUEUED: AtomicU32 = AtomicU32::new(0);
pub static RS_RAN_LAST: AtomicU32 = AtomicU32::new(0);
pub static RS_DEFERRED_LAST: AtomicU32 = AtomicU32::new(0);
pub static RS_LAST_MS_X10: AtomicU32 = AtomicU32::new(0);
pub static RS_ADAPTIVE_CAP: AtomicU32 = AtomicU32::new(4096);
pub static RS_FREEZE_SAVES: AtomicU64 = AtomicU64::new(0);
pub static HOPPERS_SLEPT: AtomicU64 = AtomicU64::new(0);
pub static PISTONS_ACTIVE: AtomicU32 = AtomicU32::new(0);
pub static PISTON_PUSHES_SKIPPED: AtomicU64 = AtomicU64::new(0);

pub fn with_ui<R>(f: impl FnOnce(&mut UiState) -> R) -> R {
    let mut guard = match UI.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    f(&mut guard)
}

pub fn ensure_loaded(active: bool, get: impl Fn(&str) -> Option<String>) {
    MOD_ACTIVE.store(active, Ordering::Relaxed);
    if !LOADED.swap(true, Ordering::Relaxed) {
        let s = Settings::read(get);
        store_settings(s);
        RS_ADAPTIVE_CAP.store(s.redstone_max_ticks, Ordering::Relaxed);
    }
}

pub fn set_mod_active(active: bool) {
    MOD_ACTIVE.store(active, Ordering::Relaxed);
}

pub fn store_settings(s: Settings) {
    SET_ENABLED.store(s.enabled, Ordering::Relaxed);
    SET_PRESET.store(s.preset.min(4), Ordering::Relaxed);
    SET_FPS_STABILIZER.store(s.fps_stabilizer, Ordering::Relaxed);
    SET_TARGET_FPS.store(s.target_fps.clamp(30, 120), Ordering::Relaxed);
    SET_DYNAMIC_RES.store(s.dynamic_resolution, Ordering::Relaxed);
    SET_MIN_RES.store(s.min_res_scale.clamp(35, 85), Ordering::Relaxed);
    SET_DYNAMIC_DISTANCE.store(s.dynamic_distance, Ordering::Relaxed);
    SET_MIN_RENDER_DISTANCE.store(s.min_render_distance.clamp(2, 12), Ordering::Relaxed);
    SET_MAX_DISTANCE_DROP.store(s.max_distance_drop.clamp(0, 8), Ordering::Relaxed);
    SET_UNFOCUSED_FPS.store(s.unfocused_fps.clamp(5, 60), Ordering::Relaxed);
    SET_IDLE_FPS.store(s.idle_fps.clamp(10, 60), Ordering::Relaxed);
    SET_IDLE_SECONDS.store(s.idle_seconds.clamp(10, 120), Ordering::Relaxed);
    SET_PARTICLE_CAP.store(s.particle_cap.min(3000), Ordering::Relaxed);
    SET_RAIN_SPLASHES.store(s.rain_splashes, Ordering::Relaxed);
    SET_MAX_DROPPED_ITEMS.store(s.max_dropped_items.min(1024), Ordering::Relaxed);
    SET_ITEM_MIN_AGE_SECONDS.store(s.item_min_age_seconds.clamp(10, 120), Ordering::Relaxed);
    SET_OW_FOG.store(s.overworld_fog_pct.min(300), Ordering::Relaxed);
    SET_NETHER_FOG.store(s.nether_fog_pct.min(300), Ordering::Relaxed);
    SET_END_FOG.store(s.end_fog_pct.min(300), Ordering::Relaxed);
    SET_WATER_FOG.store(s.water_fog_pct.clamp(50, 400), Ordering::Relaxed);
    SET_LAVA_FOG.store(s.lava_fog_pct.clamp(50, 400), Ordering::Relaxed);
    SET_REDSTONE_MODE.store(s.redstone_mode.min(2), Ordering::Relaxed);
    SET_REDSTONE_BUDGET_MS.store(s.redstone_budget_ms.clamp(6, 45), Ordering::Relaxed);
    SET_REDSTONE_MAX_TICKS.store(s.redstone_max_ticks.clamp(512, 65536), Ordering::Relaxed);
    SET_HOPPER_MODE.store(s.hopper_mode.min(2), Ordering::Relaxed);
    SET_HOPPER_RADIUS.store(s.hopper_radius.min(64), Ordering::Relaxed);
    SET_PISTON_MODE.store(s.piston_mode.min(3), Ordering::Relaxed);
    SET_PISTON_RADIUS.store(s.piston_radius.min(64), Ordering::Relaxed);
    SET_HUD_CORNER.store(s.hud_corner.min(4), Ordering::Relaxed);
    SET_HUD_FPS.store(s.hud_fps, Ordering::Relaxed);
    SET_HUD_FRAMETIME.store(s.hud_frametime, Ordering::Relaxed);
    SET_HUD_COORDS.store(s.hud_coords, Ordering::Relaxed);
    SET_HUD_REDSTONE.store(s.hud_redstone, Ordering::Relaxed);
    SET_HUD_SCALER.store(s.hud_scaler, Ordering::Relaxed);
}

pub fn raw_settings() -> Settings {
    Settings {
        enabled: SET_ENABLED.load(Ordering::Relaxed),
        preset: SET_PRESET.load(Ordering::Relaxed),
        fps_stabilizer: SET_FPS_STABILIZER.load(Ordering::Relaxed),
        target_fps: SET_TARGET_FPS.load(Ordering::Relaxed),
        dynamic_resolution: SET_DYNAMIC_RES.load(Ordering::Relaxed),
        min_res_scale: SET_MIN_RES.load(Ordering::Relaxed),
        dynamic_distance: SET_DYNAMIC_DISTANCE.load(Ordering::Relaxed),
        min_render_distance: SET_MIN_RENDER_DISTANCE.load(Ordering::Relaxed),
        max_distance_drop: SET_MAX_DISTANCE_DROP.load(Ordering::Relaxed),
        unfocused_fps: SET_UNFOCUSED_FPS.load(Ordering::Relaxed),
        idle_fps: SET_IDLE_FPS.load(Ordering::Relaxed),
        idle_seconds: SET_IDLE_SECONDS.load(Ordering::Relaxed),
        particle_cap: SET_PARTICLE_CAP.load(Ordering::Relaxed),
        rain_splashes: SET_RAIN_SPLASHES.load(Ordering::Relaxed),
        max_dropped_items: SET_MAX_DROPPED_ITEMS.load(Ordering::Relaxed),
        item_min_age_seconds: SET_ITEM_MIN_AGE_SECONDS.load(Ordering::Relaxed),
        overworld_fog_pct: SET_OW_FOG.load(Ordering::Relaxed),
        nether_fog_pct: SET_NETHER_FOG.load(Ordering::Relaxed),
        end_fog_pct: SET_END_FOG.load(Ordering::Relaxed),
        water_fog_pct: SET_WATER_FOG.load(Ordering::Relaxed),
        lava_fog_pct: SET_LAVA_FOG.load(Ordering::Relaxed),
        redstone_mode: SET_REDSTONE_MODE.load(Ordering::Relaxed),
        redstone_budget_ms: SET_REDSTONE_BUDGET_MS.load(Ordering::Relaxed),
        redstone_max_ticks: SET_REDSTONE_MAX_TICKS.load(Ordering::Relaxed),
        hopper_mode: SET_HOPPER_MODE.load(Ordering::Relaxed),
        hopper_radius: SET_HOPPER_RADIUS.load(Ordering::Relaxed),
        piston_mode: SET_PISTON_MODE.load(Ordering::Relaxed),
        piston_radius: SET_PISTON_RADIUS.load(Ordering::Relaxed),
        hud_corner: SET_HUD_CORNER.load(Ordering::Relaxed),
        hud_fps: SET_HUD_FPS.load(Ordering::Relaxed),
        hud_frametime: SET_HUD_FRAMETIME.load(Ordering::Relaxed),
        hud_coords: SET_HUD_COORDS.load(Ordering::Relaxed),
        hud_redstone: SET_HUD_REDSTONE.load(Ordering::Relaxed),
        hud_scaler: SET_HUD_SCALER.load(Ordering::Relaxed),
    }
}

pub fn active_enabled() -> bool {
    MOD_ACTIVE.load(Ordering::Relaxed) && SET_ENABLED.load(Ordering::Relaxed)
}

pub fn reset_governors() {
    LOCKED_FPS.store(0, Ordering::Relaxed);
    STAB_SLOW.store(0, Ordering::Relaxed);
    STAB_FAST.store(0, Ordering::Relaxed);
    STAB_COOLDOWN.store(0, Ordering::Relaxed);
    DYN_RES_SCALE.store(100, Ordering::Relaxed);
    DYN_RES_SLOW.store(0, Ordering::Relaxed);
    DYN_RES_FAST.store(0, Ordering::Relaxed);
    DYN_RES_COOLDOWN.store(0, Ordering::Relaxed);
    DISTANCE_DROP.store(0, Ordering::Relaxed);
    DIST_SLOW.store(0, Ordering::Relaxed);
    DIST_FAST.store(0, Ordering::Relaxed);
    DIST_COOLDOWN.store(0, Ordering::Relaxed);
    RS_ADAPTIVE_CAP.store(SET_REDSTONE_MAX_TICKS.load(Ordering::Relaxed), Ordering::Relaxed);
    reset_pacer();
}

pub fn reset_pacer() {
    match FRAME_PACER.lock() {
        Ok(mut p) => p.reset(),
        Err(p) => p.into_inner().reset(),
    }
}

pub fn pace_frame(cap: i32, precise: bool) -> u64 {
    match FRAME_PACER.lock() {
        Ok(mut p) => p.pace(cap, precise),
        Err(p) => p.into_inner().pace(cap, precise),
    }
}

pub fn record_wall_frame(dt_ns: u64) {
    let res = match FPS_TRACKER.lock() {
        Ok(mut t) => t.push(dt_ns),
        Err(p) => p.into_inner().push(dt_ns),
    };
    if let Some((fps, low)) = res {
        CUR_FPS.store(fps, Ordering::Relaxed);
        LOW_FPS.store(low, Ordering::Relaxed);
    }
}

pub fn take_last_sleep_ns() -> u64 {
    LAST_SLEEP_NS.swap(0, Ordering::Relaxed)
}

pub fn record_sleep_ns(ns: u64) {
    LAST_SLEEP_NS.store(ns, Ordering::Relaxed);
}

pub fn record_work_ns(work_ns: u64) -> (u64, u64) {
    let clamped = work_ns.clamp(500_000, MAX_SAMPLE_NS);
    let prev = EMA_FRAME_NS.load(Ordering::Relaxed);
    let ema = if prev == 0 { clamped } else { (prev.saturating_mul(15).saturating_add(clamped)) / 16 };
    EMA_FRAME_NS.store(ema, Ordering::Relaxed);
    let p90 = match FRAME_WINDOW.lock() {
        Ok(mut w) => w.push_and_p90(clamped),
        Err(p) => p.into_inner().push_and_p90(clamped),
    };
    LAST_P90_NS.store(p90, Ordering::Relaxed);
    (ema, p90)
}

pub fn compute_active_fps_cap(
    focused: bool,
    idle_secs: u64,
    in_world: bool,
    max_fps_option: u32,
    p90_ns: u64,
) -> Option<i32> {
    let s = raw_settings();
    if !MOD_ACTIVE.load(Ordering::Relaxed) || !s.enabled {
        LOCKED_FPS.store(0, Ordering::Relaxed);
        return None;
    }
    if !focused {
        return Some(s.unfocused_fps.clamp(5, 60) as i32);
    }
    if idle_secs >= u64::from(s.idle_seconds) {
        return Some(s.idle_fps.clamp(10, 60) as i32);
    }
    if !s.fps_stabilizer || !in_world {
        LOCKED_FPS.store(0, Ordering::Relaxed);
        return None;
    }

    let ceiling = if max_fps_option >= 260 {
        s.target_fps
    } else {
        s.target_fps.min(max_fps_option.max(30))
    };
    let mut tier_max_idx = 0usize;
    for (idx, tier) in FPS_TIERS.iter().enumerate() {
        if *tier <= ceiling {
            tier_max_idx = idx;
        }
    }

    let cur_locked = LOCKED_FPS.load(Ordering::Relaxed);
    let mut tier_idx = if cur_locked == 0 {
        tier_max_idx
    } else {
        FPS_TIERS.iter().position(|t| *t >= cur_locked).unwrap_or(tier_max_idx).min(tier_max_idx)
    };

    let mut slow = STAB_SLOW.load(Ordering::Relaxed);
    let mut fast = STAB_FAST.load(Ordering::Relaxed);
    let mut cooldown = STAB_COOLDOWN.load(Ordering::Relaxed);
    if cooldown > 0 { cooldown -= 1; }

    if p90_ns > 0 {
        let tier_budget = 1_000_000_000.0 / f64::from(FPS_TIERS[tier_idx]);
        if (p90_ns as f64) > tier_budget * 1.15 {
            slow = slow.saturating_add(1);
            fast = 0;
            if cooldown == 0 && slow >= STAB_DOWN_FRAMES && tier_idx > 0 {
                tier_idx -= 1;
                slow = 0;
                cooldown = STAB_COOLDOWN_FRAMES;
            }
        } else if tier_idx < tier_max_idx {
            let next_budget = 1_000_000_000.0 / f64::from(FPS_TIERS[tier_idx + 1]);
            if (p90_ns as f64) < next_budget * 0.78 {
                fast = fast.saturating_add(1);
                slow = 0;
                if cooldown == 0 && fast >= STAB_UP_FRAMES {
                    tier_idx += 1;
                    fast = 0;
                    cooldown = STAB_COOLDOWN_FRAMES;
                }
            } else {
                slow = slow.saturating_sub(1);
                fast = fast.saturating_sub(1);
            }
        } else {
            slow = slow.saturating_sub(1);
            fast = 0;
        }
    }

    let locked = FPS_TIERS[tier_idx];
    LOCKED_FPS.store(locked, Ordering::Relaxed);
    STAB_SLOW.store(slow, Ordering::Relaxed);
    STAB_FAST.store(fast, Ordering::Relaxed);
    STAB_COOLDOWN.store(cooldown, Ordering::Relaxed);
    Some(locked as i32)
}

pub fn step_dynamic_resolution(base_scale: u32, active_play: bool, p90_ns: u64) -> Option<u32> {
    let s = raw_settings();
    let max_scale = base_scale.clamp(25, 200);
    if !MOD_ACTIVE.load(Ordering::Relaxed) || !s.enabled || !s.dynamic_resolution {
        DYN_RES_SCALE.store(max_scale, Ordering::Relaxed);
        DYN_RES_SLOW.store(0, Ordering::Relaxed);
        DYN_RES_FAST.store(0, Ordering::Relaxed);
        DYN_RES_COOLDOWN.store(0, Ordering::Relaxed);
        let prev = LAST_APPLIED_RES.swap(max_scale, Ordering::Relaxed);
        return (prev != max_scale).then_some(max_scale);
    }

    let min_scale = s.min_res_scale.clamp(25, max_scale);
    let mut cur = DYN_RES_SCALE.load(Ordering::Relaxed);
    if cur < min_scale || cur > max_scale { cur = max_scale; }

    let mut slow = DYN_RES_SLOW.load(Ordering::Relaxed);
    let mut fast = DYN_RES_FAST.load(Ordering::Relaxed);
    let mut cooldown = DYN_RES_COOLDOWN.load(Ordering::Relaxed);
    if cooldown > 0 { cooldown -= 1; }

    if active_play && p90_ns > 0 {
        let target_fps = s.target_fps.max(15);
        let budget = 1_000_000_000.0 / f64::from(target_fps);
        if (p90_ns as f64) > budget * 1.12 {
            slow = slow.saturating_add(1);
            fast = 0;
            if cooldown == 0 && slow >= DYN_RES_DOWN_FRAMES && cur > min_scale {
                cur = cur.saturating_sub(5).max(min_scale);
                slow = 0;
                cooldown = DYN_RES_COOLDOWN_FRAMES;
            }
        } else if (p90_ns as f64) < budget * 0.72 {
            fast = fast.saturating_add(1);
            slow = 0;
            if cooldown == 0 && fast >= DYN_RES_UP_FRAMES && cur < max_scale {
                cur = cur.saturating_add(5).min(max_scale);
                fast = 0;
                cooldown = DYN_RES_COOLDOWN_FRAMES;
            }
        } else {
            slow = slow.saturating_sub(1);
            fast = fast.saturating_sub(1);
        }
    } else {
        slow = 0;
        fast = 0;
    }

    DYN_RES_SCALE.store(cur, Ordering::Relaxed);
    DYN_RES_SLOW.store(slow, Ordering::Relaxed);
    DYN_RES_FAST.store(fast, Ordering::Relaxed);
    DYN_RES_COOLDOWN.store(cooldown, Ordering::Relaxed);

    let prev = LAST_APPLIED_RES.swap(cur, Ordering::Relaxed);
    (prev != cur).then_some(cur)
}

pub fn update_adaptive_distance(base_radius: i32, active_play: bool, ema_ns: u64) -> i32 {
    let s = raw_settings();
    let base = base_radius.max(2);
    if !MOD_ACTIVE.load(Ordering::Relaxed) || !s.enabled || !s.dynamic_distance {
        DISTANCE_DROP.store(0, Ordering::Relaxed);
        DIST_SLOW.store(0, Ordering::Relaxed);
        DIST_FAST.store(0, Ordering::Relaxed);
        DIST_COOLDOWN.store(0, Ordering::Relaxed);
        return base;
    }

    let min_radius = s.min_render_distance as i32;
    let max_drop = (base - min_radius).max(0).min(s.max_distance_drop as i32);
    let mut drop = (DISTANCE_DROP.load(Ordering::Relaxed) as i32).clamp(0, max_drop);
    let mut slow = DIST_SLOW.load(Ordering::Relaxed);
    let mut fast = DIST_FAST.load(Ordering::Relaxed);
    let mut cooldown = DIST_COOLDOWN.load(Ordering::Relaxed);
    if cooldown > 0 { cooldown -= 1; }

    if !active_play || ema_ns == 0 {
        slow = 0;
        fast = 0;
    } else {
        let target_ns = 1_000_000_000.0 / f64::from(s.target_fps.max(15));
        let frame_ns = ema_ns as f64;
        if frame_ns > target_ns * 1.25 {
            slow = slow.saturating_add(1);
            fast = 0;
            if cooldown == 0 && slow >= DIST_DOWN_FRAMES && drop < max_drop {
                drop += 1;
                slow = 0;
                cooldown = DIST_COOLDOWN_FRAMES;
            }
        } else if frame_ns < target_ns * 0.72 {
            fast = fast.saturating_add(1);
            slow = 0;
            if cooldown == 0 && fast >= DIST_UP_FRAMES && drop > 0 {
                drop -= 1;
                fast = 0;
                cooldown = DIST_COOLDOWN_FRAMES;
            }
        } else {
            slow = slow.saturating_sub(1);
            fast = fast.saturating_sub(1);
        }
    }

    DISTANCE_DROP.store(drop.max(0) as u32, Ordering::Relaxed);
    DIST_SLOW.store(slow, Ordering::Relaxed);
    DIST_FAST.store(fast, Ordering::Relaxed);
    DIST_COOLDOWN.store(cooldown, Ordering::Relaxed);
    (base - drop).max(2).min(base)
}

pub fn particle_cap() -> usize {
    if !active_enabled() { 0 } else { SET_PARTICLE_CAP.load(Ordering::Relaxed) as usize }
}

pub fn dropped_item_limits() -> Option<(usize, u32)> {
    if !active_enabled() { return None; }
    let cap = SET_MAX_DROPPED_ITEMS.load(Ordering::Relaxed);
    if cap == 0 { return None; }
    Some((cap as usize, SET_ITEM_MIN_AGE_SECONDS.load(Ordering::Relaxed).saturating_mul(20)))
}

pub fn mark_res_synced(scale: u32) {
    LAST_APPLIED_RES.store(scale, Ordering::Relaxed);
    DYN_RES_SCALE.store(scale, Ordering::Relaxed);
}

/// Decides whether `tick_scheduled` should engage Rustium's adaptive farm governor.
/// Returns `Some(max_ticks_this_frame)` when big-farm spike protection is active.
pub fn redstone_tick_budget(queued_total: usize) -> Option<i32> {
    RS_QUEUED.store(queued_total.min(u32::MAX as usize) as u32, Ordering::Relaxed);
    if !active_enabled() {
        return None;
    }
    let mode = SET_REDSTONE_MODE.load(Ordering::Relaxed);
    if mode == 0 {
        return None;
    }
    let cfg_max = SET_REDSTONE_MAX_TICKS.load(Ordering::Relaxed).clamp(512, 65536);
    let adaptive = RS_ADAPTIVE_CAP.load(Ordering::Relaxed).clamp(256, cfg_max);
    let engage_threshold = if mode >= 2 { 128 } else { 512 };
    let prev_ms_x10 = RS_LAST_MS_X10.load(Ordering::Relaxed);
    let budget_ms_x10 = SET_REDSTONE_BUDGET_MS.load(Ordering::Relaxed).saturating_mul(10);
    if queued_total >= engage_threshold || prev_ms_x10 > budget_ms_x10 {
        Some(adaptive as i32)
    } else {
        None
    }
}

/// Updates the adaptive scheduled-tick cap after a farm-guarded tick completes.
pub fn record_redstone_tick(elapsed_ns: u64, queued_before: usize, cap_used: u32) {
    let ms_x10 = (elapsed_ns / 100_000).min(u32::MAX as u64) as u32;
    RS_LAST_MS_X10.store(ms_x10, Ordering::Relaxed);
    let ran = queued_before.min(cap_used as usize);
    let deferred = queued_before.saturating_sub(ran);
    RS_RAN_LAST.store(ran.min(u32::MAX as usize) as u32, Ordering::Relaxed);
    RS_DEFERRED_LAST.store(deferred.min(u32::MAX as usize) as u32, Ordering::Relaxed);

    let cfg_max = SET_REDSTONE_MAX_TICKS.load(Ordering::Relaxed).clamp(512, 65536);
    let budget_ns = u64::from(SET_REDSTONE_BUDGET_MS.load(Ordering::Relaxed).clamp(6, 45)) * 1_000_000;
    let cur = RS_ADAPTIVE_CAP.load(Ordering::Relaxed).clamp(256, cfg_max);
    let next = if elapsed_ns > budget_ns {
        RS_FREEZE_SAVES.fetch_add(1, Ordering::Relaxed);
        ((cur as u64 * 65) / 100).max(256) as u32
    } else if deferred > 0 && elapsed_ns > (budget_ns * 8) / 10 {
        RS_FREEZE_SAVES.fetch_add(1, Ordering::Relaxed);
        cur
    } else if elapsed_ns < (budget_ns * 55) / 100 {
        ((cur as u64 * 120) / 100).min(u64::from(cfg_max)) as u32
    } else {
        cur
    };
    RS_ADAPTIVE_CAP.store(next, Ordering::Relaxed);
}

/// Returns `true` when this hopper poll should be skipped (staggered hash phase backoff).
pub fn should_sleep_hopper(
    pos: (i32, i32, i32),
    game_time: i64,
    is_empty: bool,
    dist_sq: f64,
) -> bool {
    if !active_enabled() {
        return false;
    }
    let mode = SET_HOPPER_MODE.load(Ordering::Relaxed);
    if mode == 0 {
        return false;
    }
    let radius = SET_HOPPER_RADIUS.load(Ordering::Relaxed);
    let far = radius > 0 && dist_sq > (f64::from(radius) * f64::from(radius));
    let overloaded = RS_LAST_MS_X10.load(Ordering::Relaxed)
        > SET_REDSTONE_BUDGET_MS.load(Ordering::Relaxed).saturating_mul(10);

    let interval: u64 = if mode >= 2 {
        if far {
            16
        } else if is_empty {
            8
        } else if overloaded {
            4
        } else {
            2
        }
    } else if far {
        8
    } else if is_empty {
        if overloaded { 8 } else { 4 }
    } else if overloaded {
        2
    } else {
        1
    };
    if interval <= 1 {
        return false;
    }
    let hash = (pos.0.wrapping_mul(73_856_093)
        ^ pos.1.wrapping_mul(19_349_663)
        ^ pos.2.wrapping_mul(83_492_791)) as u64;
    let phase = (game_time.unsigned_abs().wrapping_add(hash)) % interval;
    if phase != 0 {
        HOPPERS_SLEPT.fetch_add(1, Ordering::Relaxed);
        true
    } else {
        false
    }
}

/// Returns `(max_pushes_this_tick, max_dist_sq)` for piston entity-push guard.
/// `max_dist_sq == 0.0` means unlimited distance.
pub fn piston_guard(total_pushes: usize) -> (usize, f64) {
    PISTONS_ACTIVE.store(total_pushes.min(u32::MAX as usize) as u32, Ordering::Relaxed);
    if !active_enabled() {
        return (usize::MAX, 0.0);
    }
    let mode = SET_PISTON_MODE.load(Ordering::Relaxed);
    if mode == 0 {
        return (usize::MAX, 0.0);
    }
    let radius = SET_PISTON_RADIUS.load(Ordering::Relaxed);
    let max_dist_sq = if radius > 0 { f64::from(radius) * f64::from(radius) } else { 0.0 };
    match mode {
        1 => (32, max_dist_sq),
        2 => (16, max_dist_sq),
        _ => (12, if max_dist_sq > 0.0 { max_dist_sq } else { 24.0 * 24.0 }),
    }
}

pub fn record_piston_skipped(count: u64) {
    if count > 0 {
        PISTON_PUSHES_SKIPPED.fetch_add(count, Ordering::Relaxed);
    }
}
