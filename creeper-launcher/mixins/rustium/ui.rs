// Rustium v1.0.1 Sodium-style graphical UI for Creeper Launcher v1.0.2.
// Injected as `crate::game::rustium_ui`. Uses `HudBatch` directly: dark slate cards,
// emerald `#22c55e` toggles/sliders, 7 category tabs, preset bar, Undo/Reset/Apply/Done,
// live telemetry strip, and redstone diagnostics card. Android-touch & mouse friendly.

use super::rustium::{self as rt, FullDraft, Preset};
use super::Game;
use horizon_client::hud::{HudAtlas, HudBatch, rgba};

// Sodium-inspired Rustium palette (dark slate + emerald accent).
// HudBatch uses little-endian ABGR (`a << 24 | b << 16 | g << 8 | r`).
const fn abgr(r: u8, g: u8, b: u8, a: u8) -> u32 {
    (a as u32) << 24 | (b as u32) << 16 | (g as u32) << 8 | (r as u32)
}

const COL_BACKDROP: u32 = abgr(6, 9, 14, 0xB8);
const COL_PANEL_BG: u32 = abgr(13, 17, 23, 0xF2);
const COL_SIDEBAR_BG: u32 = abgr(10, 14, 20, 0xF5);
const COL_HEADER_BG: u32 = abgr(17, 24, 34, 0xF8);
const COL_CARD_BG: u32 = abgr(22, 27, 34, 0xE8);
const COL_CARD_HOVER: u32 = abgr(28, 35, 46, 0xF0);
const COL_BORDER: u32 = abgr(42, 51, 64, 0xFF);
const COL_ACCENT: u32 = abgr(34, 197, 94, 0xFF);
const COL_ACCENT_DARK: u32 = abgr(21, 128, 61, 0xFF);
const COL_ACCENT_SOFT: u32 = abgr(34, 197, 94, 0x48);
const COL_DANGER: u32 = abgr(239, 68, 68, 0xFF);
const COL_AMBER: u32 = abgr(245, 158, 11, 0xFF);
const COL_TEXT: u32 = abgr(241, 245, 249, 0xFF);
const COL_MUTED: u32 = abgr(148, 163, 184, 0xFF);
const COL_TRACK: u32 = abgr(38, 47, 59, 0xFF);
const COL_KNOB: u32 = abgr(248, 250, 252, 0xFF);
const COL_BTN: u32 = abgr(30, 38, 51, 0xFF);
const COL_BTN_BORDER: u32 = abgr(56, 68, 84, 0xFF);
const COL_DIAG_BG: u32 = abgr(15, 34, 24, 0xEE);
const COL_SWITCH_OFF: u32 = abgr(34, 41, 51, 0xFF);
const COL_TOAST_BG: u32 = abgr(15, 23, 42, 0xE6);

const ROW_H: f32 = 24.0;
const ROW_GAP: f32 = 3.0;
const ROW_STRIDE: f32 = ROW_H + ROW_GAP;

#[derive(Clone, Copy)]
pub struct Layout {
    pub px: f32,
    pub py: f32,
    pub pw: f32,
    pub ph: f32,
    pub side_w: f32,
    pub header_h: f32,
    pub footer_h: f32,
    pub content_x: f32,
    pub content_y: f32,
    pub content_w: f32,
    pub content_h: f32,
    pub scroll_w: f32,
}

impl Layout {
    pub fn compute(screen_w: f32, screen_h: f32) -> Self {
        let pw = (screen_w - 14.0).clamp(290.0, 560.0);
        let ph = (screen_h - 12.0).clamp(190.0, 340.0);
        let px = ((screen_w - pw) * 0.5).round();
        let py = ((screen_h - ph) * 0.5).round();
        let side_w = if pw < 370.0 { 76.0 } else { 98.0 };
        let header_h = 26.0;
        let footer_h = 28.0;
        let scroll_w = 18.0;
        let content_x = px + side_w + 6.0;
        let content_y = py + header_h + 6.0;
        let content_w = (pw - side_w - 12.0 - scroll_w - 4.0).max(120.0);
        let content_h = (ph - header_h - footer_h - 12.0).max(60.0);
        Self { px, py, pw, ph, side_w, header_h, footer_h, content_x, content_y, content_w, content_h, scroll_w }
    }

    pub fn visible_rows(&self, tab: u32) -> usize {
        let top_pad = if tab == 5 { 26.0 } else { 0.0 };
        ((self.content_h - top_pad) / ROW_STRIDE).floor().max(1.0) as usize
    }

    pub fn rows_top(&self, tab: u32) -> f32 {
        self.content_y + if tab == 5 { 26.0 } else { 0.0 }
    }

    pub fn close_rect(&self) -> [f32; 4] {
        [self.px + self.pw - 24.0, self.py + 4.0, 18.0, 18.0]
    }

    pub fn tab_rect(&self, idx: usize) -> [f32; 4] {
        let top = self.py + self.header_h + 6.0;
        let avail = self.ph - self.header_h - self.footer_h - 12.0;
        let h = ((avail - 6.0 * 2.0) / 7.0).clamp(16.0, 26.0);
        [self.px + 4.0, top + idx as f32 * (h + 2.0), self.side_w - 8.0, h]
    }

    pub fn scroll_up_rect(&self) -> [f32; 4] {
        [self.content_x + self.content_w + 4.0, self.content_y, self.scroll_w, 22.0]
    }

    pub fn scroll_down_rect(&self) -> [f32; 4] {
        [
            self.content_x + self.content_w + 4.0,
            self.content_y + self.content_h - 22.0,
            self.scroll_w,
            22.0,
        ]
    }

    pub fn preset_rect(&self, idx: usize) -> [f32; 4] {
        let y = self.py + self.ph - self.footer_h + 5.0;
        let avail = (self.pw * 0.48).clamp(130.0, 236.0);
        let gap = 3.0;
        let w = (avail - gap * 3.0) / 4.0;
        [self.px + 6.0 + idx as f32 * (w + gap), y, w, 18.0]
    }

    pub fn action_rect(&self, idx: usize) -> [f32; 4] {
        // 0=Undo, 1=Reset, 2=Apply, 3=Done (right-aligned)
        let y = self.py + self.ph - self.footer_h + 5.0;
        let bw = if self.pw < 380.0 { 36.0 } else { 46.0 };
        let gap = 3.0;
        let total = bw * 4.0 + gap * 3.0;
        let start = self.px + self.pw - 6.0 - total;
        [start + idx as f32 * (bw + gap), y, bw, 18.0]
    }

    pub fn row_rect(&self, tab: u32, vis_idx: usize) -> [f32; 4] {
        [self.content_x, self.rows_top(tab) + vis_idx as f32 * ROW_STRIDE, self.content_w, ROW_H]
    }
}

#[derive(Clone)]
enum RowKind {
    Toggle(bool),
    Slider { frac: f32, text: String },
    Cycle(String),
}

struct RowView {
    id: u32,
    label: String,
    kind: RowKind,
}

fn on_off_str(b: bool) -> &'static str {
    if b { "ON" } else { "OFF" }
}

fn fog_label(v: u32) -> String {
    if v == 0 { "OFF".to_owned() } else { format!("{v}%") }
}

fn radius_label(v: u32) -> String {
    if v == 0 { "Unlim".to_owned() } else { format!("{v}m") }
}

fn build_rows(tab: u32, d: &FullDraft) -> Vec<RowView> {
    let mut rows = Vec::new();
    match tab {
        0 => {
            rows.push(RowView { id: 0, label: "Rustium Engine".into(), kind: RowKind::Toggle(d.r.enabled) });
            rows.push(RowView {
                id: 1,
                label: "Resolution Scale".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::RES_SCALE_STEPS, d.resolution_scale),
                    text: format!("{}%", d.resolution_scale),
                },
            });
            rows.push(RowView { id: 2, label: "Dynamic Resolution".into(), kind: RowKind::Toggle(d.r.dynamic_resolution) });
            rows.push(RowView {
                id: 3,
                label: "Min Dynamic Scale".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::MIN_RES_STEPS, d.r.min_res_scale),
                    text: format!("{}%", d.r.min_res_scale),
                },
            });
            rows.push(RowView { id: 4, label: "VSync".into(), kind: RowKind::Toggle(d.vsync) });
            rows.push(RowView {
                id: 5,
                label: "Max FPS".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::MAX_FPS_STEPS, d.max_fps),
                    text: if d.max_fps >= 260 { "Unlim".into() } else { format!("{}", d.max_fps) },
                },
            });
            let pm = match d.present_mode { 1 => "Fifo", 2 => "Mailbox", 3 => "Immed.", _ => "Auto" };
            rows.push(RowView { id: 6, label: "Present Mode".into(), kind: RowKind::Cycle(pm.into()) });
            rows.push(RowView {
                id: 7,
                label: "Frame Pacing".into(),
                kind: RowKind::Cycle(if d.pacing_precise { "Precise".into() } else { "Efficient".into() }),
            });
            rows.push(RowView { id: 8, label: "Battery Mode".into(), kind: RowKind::Toggle(d.battery) });
            rows.push(RowView { id: 9, label: "Gamma Boost (10x)".into(), kind: RowKind::Toggle(d.gamma_boost) });
            rows.push(RowView { id: 10, label: "Dynamic Lights".into(), kind: RowKind::Toggle(d.dynamic_lights) });
            rows.push(RowView { id: 11, label: "View Bobbing".into(), kind: RowKind::Toggle(d.view_bobbing) });
        }
        1 => {
            rows.push(RowView { id: 0, label: "Smooth Lighting".into(), kind: RowKind::Toggle(d.smooth_lighting) });
            rows.push(RowView {
                id: 1,
                label: "Biome Blend".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_i32(&rt::BIOME_BLEND_STEPS, d.biome_blend),
                    text: format!("{}x{}", d.biome_blend * 2 + 1, d.biome_blend * 2 + 1),
                },
            });
            rows.push(RowView {
                id: 2,
                label: "Leaves".into(),
                kind: RowKind::Cycle(if d.cutout_leaves { "Fancy".into() } else { "Fast".into() }),
            });
            let cl = match d.clouds_mode { 0 => "Off", 1 => "Fast", _ => "Fancy" };
            rows.push(RowView { id: 3, label: "Clouds".into(), kind: RowKind::Cycle(cl.into()) });
            rows.push(RowView {
                id: 4,
                label: "Cloud Range".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_i32(&rt::CLOUD_RANGE_STEPS, d.cloud_range),
                    text: format!("{}c", d.cloud_range),
                },
            });
            rows.push(RowView { id: 5, label: "Weather".into(), kind: RowKind::Toggle(d.weather) });
            rows.push(RowView {
                id: 6,
                label: "Weather Radius".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_i32(&rt::WEATHER_RADIUS_STEPS, d.weather_radius),
                    text: format!("{}b", d.weather_radius),
                },
            });
            rows.push(RowView { id: 7, label: "Sky".into(), kind: RowKind::Toggle(d.sky) });
            rows.push(RowView { id: 8, label: "Vignette".into(), kind: RowKind::Toggle(d.vignette) });
            rows.push(RowView { id: 9, label: "Better Transp.".into(), kind: RowKind::Toggle(d.improved_transparency) });
            rows.push(RowView {
                id: 10,
                label: "Mipmap Levels".into(),
                kind: RowKind::Slider {
                    frac: (d.mipmap_levels.clamp(0, 4) as f32) / 4.0,
                    text: format!("{}", d.mipmap_levels),
                },
            });
            rows.push(RowView { id: 11, label: "FXAA".into(), kind: RowKind::Toggle(d.fxaa) });
            rows.push(RowView { id: 12, label: "TAA".into(), kind: RowKind::Toggle(d.taa) });
            let up = match d.upscaling { 1 => "Quality", 2 => "Balanced", 3 => "Perf", 4 => "Ultra", _ => "Native" };
            rows.push(RowView { id: 13, label: "Upscaling".into(), kind: RowKind::Cycle(up.into()) });
        }
        2 => {
            rows.push(RowView { id: 0, label: "Cave Culling".into(), kind: RowKind::Toggle(d.cave_culling) });
            rows.push(RowView { id: 1, label: "Entity Culling".into(), kind: RowKind::Toggle(d.entity_culling) });
            rows.push(RowView {
                id: 2,
                label: "Entity Distance".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::ENTITY_DIST_STEPS, d.entity_distance_pct),
                    text: format!("{}%", d.entity_distance_pct),
                },
            });
            rows.push(RowView { id: 3, label: "Entity Shadows".into(), kind: RowKind::Toggle(d.entity_shadows) });
            rows.push(RowView {
                id: 4,
                label: "Chunk Updates/F".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::CHUNK_UPDATE_STEPS, d.chunk_updates),
                    text: if d.chunk_updates == 0 { "Auto".into() } else { format!("{}", d.chunk_updates) },
                },
            });
            rows.push(RowView {
                id: 5,
                label: "Upload Budget".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::UPLOAD_BUDGET_STEPS, d.upload_budget_kib),
                    text: if d.upload_budget_kib == 0 {
                        "Auto".into()
                    } else if d.upload_budget_kib >= 1024 {
                        format!("{:.1}M", d.upload_budget_kib as f32 / 1024.0)
                    } else {
                        format!("{}K", d.upload_budget_kib)
                    },
                },
            });
            rows.push(RowView {
                id: 6,
                label: "Render Distance".into(),
                kind: RowKind::Slider {
                    frac: ((d.render_distance.clamp(2, 24) - 2) as f32) / 22.0,
                    text: format!("{}c", d.render_distance),
                },
            });
            rows.push(RowView {
                id: 7,
                label: "Sim Distance".into(),
                kind: RowKind::Slider {
                    frac: ((d.simulation_distance.clamp(5, 16) - 5) as f32) / 11.0,
                    text: format!("{}c", d.simulation_distance),
                },
            });
            rows.push(RowView {
                id: 8,
                label: "Chunk Fade".into(),
                kind: RowKind::Cycle(format!("{:.2}s", d.chunk_fade_cs as f32 / 100.0)),
            });
            rows.push(RowView { id: 9, label: "Shadow Cache".into(), kind: RowKind::Toggle(d.shadow_cache) });
            rows.push(RowView {
                id: 10,
                label: "Max Dropped Items".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::ITEM_CAP_STEPS, d.r.max_dropped_items),
                    text: if d.r.max_dropped_items == 0 { "OFF".into() } else { format!("{}", d.r.max_dropped_items) },
                },
            });
            rows.push(RowView {
                id: 11,
                label: "Item Min Age".into(),
                kind: RowKind::Slider {
                    frac: ((d.r.item_min_age_seconds.clamp(10, 120) - 10) as f32) / 110.0,
                    text: format!("{}s", d.r.item_min_age_seconds),
                },
            });
        }
        3 => {
            rows.push(RowView { id: 0, label: "Animated Textures".into(), kind: RowKind::Toggle(d.animated_textures) });
            rows.push(RowView { id: 1, label: "Dither Cutout Mip".into(), kind: RowKind::Toggle(d.dither_cutout_mips) });
            let pm = match d.particles { 1 => "Decreased", 2 => "Minimal", _ => "All" };
            rows.push(RowView { id: 2, label: "Particles Mode".into(), kind: RowKind::Cycle(pm.into()) });
            rows.push(RowView {
                id: 3,
                label: "Particle Burst Cap".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::PARTICLE_CAP_STEPS, d.r.particle_cap),
                    text: if d.r.particle_cap == 0 { "OFF".into() } else { format!("{}", d.r.particle_cap) },
                },
            });
            rows.push(RowView { id: 4, label: "Rain Splashes".into(), kind: RowKind::Toggle(d.r.rain_splashes) });
            rows.push(RowView { id: 5, label: "Weather Effects".into(), kind: RowKind::Toggle(d.weather) });
            rows.push(RowView {
                id: 6,
                label: "Weather Radius".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_i32(&rt::WEATHER_RADIUS_STEPS, d.weather_radius),
                    text: format!("{}b", d.weather_radius),
                },
            });
        }
        4 => {
            rows.push(RowView { id: 0, label: "Master Fog".into(), kind: RowKind::Toggle(d.fog) });
            rows.push(RowView {
                id: 1,
                label: "Overworld Fog".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::FOG_SCALE_STEPS, d.r.overworld_fog_pct),
                    text: fog_label(d.r.overworld_fog_pct),
                },
            });
            rows.push(RowView {
                id: 2,
                label: "Nether Fog".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::FOG_SCALE_STEPS, d.r.nether_fog_pct),
                    text: fog_label(d.r.nether_fog_pct),
                },
            });
            rows.push(RowView {
                id: 3,
                label: "End Fog".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::FOG_SCALE_STEPS, d.r.end_fog_pct),
                    text: fog_label(d.r.end_fog_pct),
                },
            });
            rows.push(RowView {
                id: 4,
                label: "Water Fog".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::FLUID_FOG_STEPS, d.r.water_fog_pct),
                    text: format!("{}%", d.r.water_fog_pct),
                },
            });
            rows.push(RowView {
                id: 5,
                label: "Lava Fog".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::FLUID_FOG_STEPS, d.r.lava_fog_pct),
                    text: format!("{}%", d.r.lava_fog_pct),
                },
            });
            rows.push(RowView { id: 6, label: "Reduced Debug".into(), kind: RowKind::Toggle(d.reduced_debug_info) });
        }
        5 => {
            let rm = rt::REDSTONE_MODES.get(d.r.redstone_mode as usize).copied().unwrap_or("Smart");
            let hm = rt::HOPPER_MODES.get(d.r.hopper_mode as usize).copied().unwrap_or("Smart");
            let pm = rt::PISTON_MODES.get(d.r.piston_mode as usize).copied().unwrap_or("Cap 32");
            rows.push(RowView { id: 0, label: "Redstone Guard".into(), kind: RowKind::Cycle(rm.into()) });
            rows.push(RowView {
                id: 1,
                label: "Tick Time Budget".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::TICK_BUDGET_MS_STEPS, d.r.redstone_budget_ms),
                    text: format!("{}ms", d.r.redstone_budget_ms),
                },
            });
            rows.push(RowView {
                id: 2,
                label: "Max Ticks/Frame".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::MAX_TICKS_STEPS, d.r.redstone_max_ticks),
                    text: format!("{}", d.r.redstone_max_ticks),
                },
            });
            rows.push(RowView { id: 3, label: "Hopper Sleep".into(), kind: RowKind::Cycle(hm.into()) });
            rows.push(RowView {
                id: 4,
                label: "Hopper Radius".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::RADIUS_STEPS, d.r.hopper_radius),
                    text: radius_label(d.r.hopper_radius),
                },
            });
            rows.push(RowView { id: 5, label: "Piston Push Guard".into(), kind: RowKind::Cycle(pm.into()) });
            rows.push(RowView {
                id: 6,
                label: "Piston Radius".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::RADIUS_STEPS, d.r.piston_radius),
                    text: radius_label(d.r.piston_radius),
                },
            });
        }
        _ => {
            rows.push(RowView { id: 0, label: "FPS Stabilizer".into(), kind: RowKind::Toggle(d.r.fps_stabilizer) });
            rows.push(RowView {
                id: 1,
                label: "Target Stable FPS".into(),
                kind: RowKind::Slider {
                    frac: rt::step_frac_u32(&rt::TARGET_FPS_STEPS, d.r.target_fps),
                    text: format!("{}", d.r.target_fps),
                },
            });
            rows.push(RowView { id: 2, label: "Adaptive Distance".into(), kind: RowKind::Toggle(d.r.dynamic_distance) });
            rows.push(RowView {
                id: 3,
                label: "Min Render Dist".into(),
                kind: RowKind::Slider {
                    frac: ((d.r.min_render_distance.clamp(2, 12) - 2) as f32) / 10.0,
                    text: format!("{}c", d.r.min_render_distance),
                },
            });
            rows.push(RowView {
                id: 4,
                label: "Max Dist Drop".into(),
                kind: RowKind::Slider {
                    frac: (d.r.max_distance_drop.min(8) as f32) / 8.0,
                    text: format!("-{}c", d.r.max_distance_drop),
                },
            });
            rows.push(RowView {
                id: 5,
                label: "Background FPS".into(),
                kind: RowKind::Slider {
                    frac: ((d.r.unfocused_fps.clamp(5, 60) - 5) as f32) / 55.0,
                    text: format!("{}", d.r.unfocused_fps),
                },
            });
            rows.push(RowView {
                id: 6,
                label: "Idle FPS Cap".into(),
                kind: RowKind::Slider {
                    frac: ((d.r.idle_fps.clamp(10, 60) - 10) as f32) / 50.0,
                    text: format!("{}", d.r.idle_fps),
                },
            });
            rows.push(RowView {
                id: 7,
                label: "Idle Delay".into(),
                kind: RowKind::Slider {
                    frac: ((d.r.idle_seconds.clamp(10, 120) - 10) as f32) / 110.0,
                    text: format!("{}s", d.r.idle_seconds),
                },
            });
            let hc = rt::HUD_CORNERS.get(d.r.hud_corner as usize).copied().unwrap_or("Off");
            rows.push(RowView { id: 8, label: "HUD Overlay".into(), kind: RowKind::Cycle(hc.into()) });
            rows.push(RowView { id: 9, label: "HUD: FPS + 1%".into(), kind: RowKind::Toggle(d.r.hud_fps) });
            rows.push(RowView { id: 10, label: "HUD: p90 / RS ms".into(), kind: RowKind::Toggle(d.r.hud_frametime) });
            rows.push(RowView { id: 11, label: "HUD: Coords XYZ".into(), kind: RowKind::Toggle(d.r.hud_coords) });
            rows.push(RowView { id: 12, label: "HUD: Redstone".into(), kind: RowKind::Toggle(d.r.hud_redstone) });
            rows.push(RowView { id: 13, label: "HUD: Res & Drop".into(), kind: RowKind::Toggle(d.r.hud_scaler) });
            let ov = match d.overlay_idx { 1 => "FPS", 2 => "Graph", _ => "Off" };
            rows.push(RowView { id: 14, label: "Engine Overlay".into(), kind: RowKind::Cycle(ov.into()) });
        }
    }
    rows
}

fn hit(p: [f32; 2], r: [f32; 4]) -> bool {
    p[0] >= r[0] && p[0] <= r[0] + r[2] && p[1] >= r[1] && p[1] <= r[1] + r[3]
}

fn border_rect(batch: &mut HudBatch, atlas: &HudAtlas, r: [f32; 4], fill: u32, border: u32) {
    batch.fill(atlas, r[0], r[1], r[2], r[3], border);
    batch.fill(atlas, r[0] + 1.0, r[1] + 1.0, (r[2] - 2.0).max(0.0), (r[3] - 2.0).max(0.0), fill);
}

fn draw_centered(batch: &mut HudBatch, atlas: &HudAtlas, text: &str, r: [f32; 4], color: u32) {
    let w = HudBatch::text_width(atlas, text);
    let x = r[0] + ((r[2] - w) * 0.5).max(1.0);
    let y = r[1] + (r[3] - 8.0) * 0.5;
    batch.text(atlas, text, x, y, color, false);
}

pub fn draw(batch: &mut HudBatch, atlas: &HudAtlas, mouse: [f32; 2]) {
    let lay = Layout::compute(batch.width, batch.height);
    let (tab, scroll, draft, dirty, status_msg) = rt::with_ui(|u| {
        (u.tab, u.scroll, u.draft, u.dirty, u.status_msg.clone())
    });

    // Full-screen dimmer + main Sodium-style frame
    batch.fill(atlas, 0.0, 0.0, batch.width, batch.height, COL_BACKDROP);
    border_rect(batch, atlas, [lay.px, lay.py, lay.pw, lay.ph], COL_PANEL_BG, COL_BORDER);
    // Sidebar background
    batch.fill(atlas, lay.px + 1.0, lay.py + lay.header_h, lay.side_w - 1.0, lay.ph - lay.header_h - lay.footer_h, COL_SIDEBAR_BG);
    batch.fill(atlas, lay.px + lay.side_w, lay.py + lay.header_h, 1.0, lay.ph - lay.header_h - lay.footer_h, COL_BORDER);
    // Header & footer bars
    batch.fill(atlas, lay.px + 1.0, lay.py + 1.0, lay.pw - 2.0, lay.header_h - 1.0, COL_HEADER_BG);
    batch.fill(atlas, lay.px + 1.0, lay.py + lay.header_h, lay.pw - 2.0, 1.0, COL_BORDER);
    batch.fill(atlas, lay.px + 1.0, lay.py + lay.ph - lay.footer_h, lay.pw - 2.0, lay.footer_h - 1.0, COL_HEADER_BG);
    batch.fill(atlas, lay.px + 1.0, lay.py + lay.ph - lay.footer_h, lay.pw - 2.0, 1.0, COL_BORDER);
    // Top emerald accent stripe
    batch.fill(atlas, lay.px + 1.0, lay.py + 1.0, lay.pw - 2.0, 2.0, COL_ACCENT);

    // Header title + live telemetry
    batch.text(atlas, "RUSTIUM", lay.px + 8.0, lay.py + 10.0, COL_ACCENT, true);
    let title_end = lay.px + 8.0 + HudBatch::text_width(atlas, "RUSTIUM") + 5.0;
    batch.text(atlas, rt::VERSION, title_end, lay.py + 10.0, COL_MUTED, false);

    let fps = rt::CUR_FPS.load(std::sync::atomic::Ordering::Relaxed);
    let low = rt::LOW_FPS.load(std::sync::atomic::Ordering::Relaxed);
    let p90 = rt::LAST_P90_NS.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1_000_000.0;
    let res = rt::LAST_APPLIED_RES.load(std::sync::atomic::Ordering::Relaxed);
    let rs_ms = rt::RS_LAST_MS_X10.load(std::sync::atomic::Ordering::Relaxed) as f64 / 10.0;
    let telem = if lay.pw < 390.0 {
        format!("{fps} FPS | {p90:.1}ms")
    } else {
        format!("{fps} FPS (1%:{low}) | p90 {p90:.1}ms | Res {res}% | RS {rs_ms:.1}ms")
    };
    let tw = HudBatch::text_width(atlas, &telem);
    let close_r = lay.close_rect();
    batch.text(atlas, &telem, (close_r[0] - 8.0 - tw).max(title_end + 32.0), lay.py + 10.0, COL_TEXT, false);

    let close_hover = hit(mouse, close_r);
    border_rect(batch, atlas, close_r, if close_hover { COL_DANGER } else { COL_BTN }, COL_BTN_BORDER);
    draw_centered(batch, atlas, "X", close_r, COL_TEXT);

    // Sidebar 7 tabs
    for (idx, name) in rt::TAB_NAMES.iter().enumerate() {
        let tr = lay.tab_rect(idx);
        let active = tab == idx as u32;
        let hov = hit(mouse, tr);
        let bg = if active { COL_ACCENT_SOFT } else if hov { COL_CARD_HOVER } else { COL_SIDEBAR_BG };
        batch.fill(atlas, tr[0], tr[1], tr[2], tr[3], bg);
        if active {
            batch.fill(atlas, tr[0], tr[1], 3.0, tr[3], COL_ACCENT);
        }
        let col = if active { COL_TEXT } else { COL_MUTED };
        batch.text(atlas, name, tr[0] + 6.0, tr[1] + (tr[3] - 8.0) * 0.5, col, false);
    }

    // Special Redstone live diagnostics banner on Tab 5
    if tab == 5 {
        let queued = rt::RS_QUEUED.load(std::sync::atomic::Ordering::Relaxed);
        let ran = rt::RS_RAN_LAST.load(std::sync::atomic::Ordering::Relaxed);
        let def = rt::RS_DEFERRED_LAST.load(std::sync::atomic::Ordering::Relaxed);
        let hp = rt::HOPPERS_SLEPT.load(std::sync::atomic::Ordering::Relaxed);
        let ps = rt::PISTONS_ACTIVE.load(std::sync::atomic::Ordering::Relaxed);
        let saves = rt::RS_FREEZE_SAVES.load(std::sync::atomic::Ordering::Relaxed);
        let diag = [lay.content_x, lay.content_y, lay.content_w, 22.0];
        border_rect(batch, atlas, diag, COL_DIAG_BG, COL_ACCENT_DARK);
        let info = if lay.content_w < 240.0 {
            format!("Q {queued}  Def {def}  HS {hp}  Sv {saves}")
        } else {
            format!("Q {queued}  Run {ran}  Def {def}  HS {hp}  P {ps}  Sv {saves}")
        };
        batch.text(atlas, &info, diag[0] + 6.0, diag[1] + 7.0, COL_ACCENT, false);
    }

    // Option cards
    let rows = build_rows(tab, &draft);
    let vis = lay.visible_rows(tab);
    let max_scroll = rows.len().saturating_sub(vis);
    let clamped_scroll = scroll.min(max_scroll);

    for (vi, row) in rows.iter().skip(clamped_scroll).take(vis).enumerate() {
        let rr = lay.row_rect(tab, vi);
        let hov = hit(mouse, rr);
        border_rect(batch, atlas, rr, if hov { COL_CARD_HOVER } else { COL_CARD_BG }, COL_BORDER);
        batch.text(atlas, &row.label, rr[0] + 7.0, rr[1] + (rr[3] - 8.0) * 0.5, COL_TEXT, false);

        let ctrl_w = (rr[2] * 0.44).clamp(76.0, 132.0);
        let cx = rr[0] + rr[2] - ctrl_w - 6.0;
        let cy = rr[1] + 4.0;
        let ch = rr[3] - 8.0;
        match &row.kind {
            RowKind::Toggle(on) => {
                let sw = 44.0_f32.min(ctrl_w);
                let sx = rr[0] + rr[2] - sw - 6.0;
                border_rect(batch, atlas, [sx, cy, sw, ch], if *on { COL_ACCENT_DARK } else { COL_SWITCH_OFF }, if *on { COL_ACCENT } else { COL_BTN_BORDER });
                let knob_w = 14.0;
                let kx = if *on { sx + sw - knob_w - 2.0 } else { sx + 2.0 };
                batch.fill(atlas, kx, cy + 2.0, knob_w, ch - 4.0, COL_KNOB);
                let tx = if *on { sx + 5.0 } else { sx + knob_w + 5.0 };
                batch.text(atlas, on_off_str(*on), tx, cy + (ch - 8.0) * 0.5, COL_TEXT, false);
            }
            RowKind::Slider { frac, text } => {
                let f = frac.clamp(0.0, 1.0);
                border_rect(batch, atlas, [cx, cy, ctrl_w, ch], COL_TRACK, COL_BTN_BORDER);
                let inner_w = (ctrl_w - 2.0).max(1.0);
                let fill_w = inner_w * f;
                batch.fill(atlas, cx + 1.0, cy + 1.0, fill_w, ch - 2.0, COL_ACCENT_DARK);
                let kx = (cx + 1.0 + fill_w - 2.0).clamp(cx + 1.0, cx + ctrl_w - 5.0);
                batch.fill(atlas, kx, cy + 1.0, 4.0, ch - 2.0, COL_ACCENT);
                draw_centered(batch, atlas, text, [cx, cy, ctrl_w, ch], COL_TEXT);
            }
            RowKind::Cycle(text) => {
                border_rect(batch, atlas, [cx, cy, ctrl_w, ch], COL_BTN, COL_BTN_BORDER);
                draw_centered(batch, atlas, text, [cx, cy, ctrl_w, ch], COL_ACCENT);
            }
        }
    }

    // Scroll controls (right edge of content area)
    let up_r = lay.scroll_up_rect();
    let dn_r = lay.scroll_down_rect();
    border_rect(batch, atlas, up_r, if clamped_scroll > 0 { COL_BTN } else { COL_SIDEBAR_BG }, COL_BTN_BORDER);
    draw_centered(batch, atlas, "^", up_r, if clamped_scroll > 0 { COL_TEXT } else { COL_MUTED });
    border_rect(batch, atlas, dn_r, if clamped_scroll < max_scroll { COL_BTN } else { COL_SIDEBAR_BG }, COL_BTN_BORDER);
    draw_centered(batch, atlas, "v", dn_r, if clamped_scroll < max_scroll { COL_TEXT } else { COL_MUTED });

    // Scrollbar thumb
    let bar_top = up_r[1] + up_r[3] + 2.0;
    let bar_h = (dn_r[1] - 2.0 - bar_top).max(10.0);
    batch.fill(atlas, up_r[0] + 6.0, bar_top, 6.0, bar_h, COL_TRACK);
    if rows.len() > vis {
        let thumb_h = (bar_h * (vis as f32 / rows.len() as f32)).max(12.0).min(bar_h);
        let travel = (bar_h - thumb_h).max(0.0);
        let ty = bar_top + travel * (clamped_scroll as f32 / max_scroll.max(1) as f32);
        batch.fill(atlas, up_r[0] + 6.0, ty, 6.0, thumb_h, COL_ACCENT);
    }

    // Bottom preset buttons
    let p_labels = ["Potato", "Ultra", "Bal.", "Fancy"];
    for (idx, lbl) in p_labels.iter().enumerate() {
        let pr = lay.preset_rect(idx);
        let active = draft.r.preset == idx as u32;
        let hov = hit(mouse, pr);
        border_rect(
            batch,
            atlas,
            pr,
            if active { COL_ACCENT_DARK } else if hov { COL_CARD_HOVER } else { COL_BTN },
            if active { COL_ACCENT } else { COL_BTN_BORDER },
        );
        draw_centered(batch, atlas, lbl, pr, COL_TEXT);
    }

    // Bottom action buttons: Undo, Reset, Apply, Done
    let a_labels = ["Undo", "Reset", "Apply", "Done"];
    for (idx, lbl) in a_labels.iter().enumerate() {
        let ar = lay.action_rect(idx);
        let hov = hit(mouse, ar);
        let (bg, brd) = match idx {
            2 if dirty => (COL_ACCENT_DARK, COL_ACCENT),
            3 => (rgba(21, 94, 117, 255), rgba(56, 189, 248, 255)),
            _ if hov => (COL_CARD_HOVER, COL_ACCENT),
            _ => (COL_BTN, COL_BTN_BORDER),
        };
        border_rect(batch, atlas, ar, bg, brd);
        draw_centered(batch, atlas, lbl, ar, COL_TEXT);
    }

    if !status_msg.is_empty() {
        let sw = HudBatch::text_width(atlas, &status_msg);
        let sx = lay.px + (lay.pw - sw) * 0.5;
        let sy = lay.py - 12.0;
        if sy >= 2.0 {
            batch.fill(atlas, sx - 5.0, sy - 2.0, sw + 10.0, 11.0, COL_TOAST_BG);
            batch.text(atlas, &status_msg, sx, sy, COL_AMBER, false);
        }
    }
}

fn mutate_row(d: &mut FullDraft, tab: u32, id: u32, frac: f32) -> (bool, bool) {
    // Returns (need_remesh, need_ui_sync)
    let mut remesh = false;
    let mut ui_sync = false;
    match (tab, id) {
        // General
        (0, 0) => { d.r.enabled = !d.r.enabled; ui_sync = true; }
        (0, 1) => { d.resolution_scale = rt::pick_step_u32(&rt::RES_SCALE_STEPS, frac); ui_sync = true; }
        (0, 2) => { d.r.dynamic_resolution = !d.r.dynamic_resolution; ui_sync = true; }
        (0, 3) => { d.r.min_res_scale = rt::pick_step_u32(&rt::MIN_RES_STEPS, frac); }
        (0, 4) => { d.vsync = !d.vsync; ui_sync = true; }
        (0, 5) => { d.max_fps = rt::pick_step_u32(&rt::MAX_FPS_STEPS, frac); }
        (0, 6) => { d.present_mode = (d.present_mode + 1) % 4; ui_sync = true; }
        (0, 7) => { d.pacing_precise = !d.pacing_precise; }
        (0, 8) => { d.battery = !d.battery; }
        (0, 9) => { d.gamma_boost = !d.gamma_boost; ui_sync = true; }
        (0, 10) => { d.dynamic_lights = !d.dynamic_lights; }
        (0, 11) => { d.view_bobbing = !d.view_bobbing; }

        // Quality
        (1, 0) => { d.smooth_lighting = !d.smooth_lighting; remesh = true; }
        (1, 1) => { d.biome_blend = rt::pick_step_i32(&rt::BIOME_BLEND_STEPS, frac); remesh = true; }
        (1, 2) => { d.cutout_leaves = !d.cutout_leaves; remesh = true; }
        (1, 3) => { d.clouds_mode = (d.clouds_mode + 1) % 3; }
        (1, 4) => { d.cloud_range = rt::pick_step_i32(&rt::CLOUD_RANGE_STEPS, frac); }
        (1, 5) => { d.weather = !d.weather; }
        (1, 6) => { d.weather_radius = rt::pick_step_i32(&rt::WEATHER_RADIUS_STEPS, frac); }
        (1, 7) => { d.sky = !d.sky; }
        (1, 8) => { d.vignette = !d.vignette; }
        (1, 9) => { d.improved_transparency = !d.improved_transparency; ui_sync = true; }
        (1, 10) => { d.mipmap_levels = ((frac.clamp(0.0, 1.0) * 4.0).round() as i32).clamp(0, 4); ui_sync = true; }
        (1, 11) => { d.fxaa = !d.fxaa; if d.fxaa { d.taa = false; } ui_sync = true; }
        (1, 12) => { d.taa = !d.taa; if d.taa { d.fxaa = false; } ui_sync = true; }
        (1, 13) => {
            d.upscaling = (d.upscaling + 1) % 5;
            if d.upscaling != 0 { d.taa = true; d.fxaa = false; }
            ui_sync = true;
        }

        // Performance
        (2, 0) => { d.cave_culling = !d.cave_culling; }
        (2, 1) => { d.entity_culling = !d.entity_culling; }
        (2, 2) => { d.entity_distance_pct = rt::pick_step_u32(&rt::ENTITY_DIST_STEPS, frac); }
        (2, 3) => { d.entity_shadows = !d.entity_shadows; }
        (2, 4) => { d.chunk_updates = rt::pick_step_u32(&rt::CHUNK_UPDATE_STEPS, frac); }
        (2, 5) => { d.upload_budget_kib = rt::pick_step_u32(&rt::UPLOAD_BUDGET_STEPS, frac); }
        (2, 6) => { d.render_distance = (2.0 + frac.clamp(0.0, 1.0) * 22.0).round() as i32; remesh = true; }
        (2, 7) => { d.simulation_distance = (5.0 + frac.clamp(0.0, 1.0) * 11.0).round() as i32; }
        (2, 8) => { d.chunk_fade_cs = rt::cycle_u32(&rt::CHUNK_FADE_STEPS, d.chunk_fade_cs); }
        (2, 9) => { d.shadow_cache = !d.shadow_cache; }
        (2, 10) => { d.r.max_dropped_items = rt::pick_step_u32(&rt::ITEM_CAP_STEPS, frac); }
        (2, 11) => { d.r.item_min_age_seconds = (10.0 + frac.clamp(0.0, 1.0) * 110.0).round() as u32; }

        // Anim & Particles
        (3, 0) => { d.animated_textures = !d.animated_textures; ui_sync = true; }
        (3, 1) => { d.dither_cutout_mips = !d.dither_cutout_mips; ui_sync = true; }
        (3, 2) => { d.particles = (d.particles + 1) % 3; }
        (3, 3) => { d.r.particle_cap = rt::pick_step_u32(&rt::PARTICLE_CAP_STEPS, frac); }
        (3, 4) => { d.r.rain_splashes = !d.r.rain_splashes; }
        (3, 5) => { d.weather = !d.weather; }
        (3, 6) => { d.weather_radius = rt::pick_step_i32(&rt::WEATHER_RADIUS_STEPS, frac); }

        // Details & Fog
        (4, 0) => { d.fog = !d.fog; }
        (4, 1) => { d.r.overworld_fog_pct = rt::pick_step_u32(&rt::FOG_SCALE_STEPS, frac); }
        (4, 2) => { d.r.nether_fog_pct = rt::pick_step_u32(&rt::FOG_SCALE_STEPS, frac); }
        (4, 3) => { d.r.end_fog_pct = rt::pick_step_u32(&rt::FOG_SCALE_STEPS, frac); }
        (4, 4) => { d.r.water_fog_pct = rt::pick_step_u32(&rt::FLUID_FOG_STEPS, frac); }
        (4, 5) => { d.r.lava_fog_pct = rt::pick_step_u32(&rt::FLUID_FOG_STEPS, frac); }
        (4, 6) => { d.reduced_debug_info = !d.reduced_debug_info; }

        // Redstone
        (5, 0) => { d.r.redstone_mode = (d.r.redstone_mode + 1) % 3; }
        (5, 1) => { d.r.redstone_budget_ms = rt::pick_step_u32(&rt::TICK_BUDGET_MS_STEPS, frac); }
        (5, 2) => { d.r.redstone_max_ticks = rt::pick_step_u32(&rt::MAX_TICKS_STEPS, frac); }
        (5, 3) => { d.r.hopper_mode = (d.r.hopper_mode + 1) % 3; }
        (5, 4) => { d.r.hopper_radius = rt::pick_step_u32(&rt::RADIUS_STEPS, frac); }
        (5, 5) => { d.r.piston_mode = (d.r.piston_mode + 1) % 4; }
        (5, 6) => { d.r.piston_radius = rt::pick_step_u32(&rt::RADIUS_STEPS, frac); }

        // Stabilizer & HUD
        (6, 0) => { d.r.fps_stabilizer = !d.r.fps_stabilizer; }
        (6, 1) => { d.r.target_fps = rt::pick_step_u32(&rt::TARGET_FPS_STEPS, frac); }
        (6, 2) => { d.r.dynamic_distance = !d.r.dynamic_distance; }
        (6, 3) => { d.r.min_render_distance = (2.0 + frac.clamp(0.0, 1.0) * 10.0).round() as u32; }
        (6, 4) => { d.r.max_distance_drop = (frac.clamp(0.0, 1.0) * 8.0).round() as u32; }
        (6, 5) => { d.r.unfocused_fps = (5.0 + frac.clamp(0.0, 1.0) * 55.0).round() as u32; }
        (6, 6) => { d.r.idle_fps = (10.0 + frac.clamp(0.0, 1.0) * 50.0).round() as u32; }
        (6, 7) => { d.r.idle_seconds = (10.0 + frac.clamp(0.0, 1.0) * 110.0).round() as u32; }
        (6, 8) => { d.r.hud_corner = (d.r.hud_corner + 1) % 5; }
        (6, 9) => { d.r.hud_fps = !d.r.hud_fps; }
        (6, 10) => { d.r.hud_frametime = !d.r.hud_frametime; }
        (6, 11) => { d.r.hud_coords = !d.r.hud_coords; }
        (6, 12) => { d.r.hud_redstone = !d.r.hud_redstone; }
        (6, 13) => { d.r.hud_scaler = !d.r.hud_scaler; }
        (6, 14) => { d.overlay_idx = (d.overlay_idx + 1) % 3; }
        _ => {}
    }
    d.r.preset = Preset::Custom as u32;
    (remesh, ui_sync)
}

pub fn handle_press(screen_rect: [f32; 4], mouse: [f32; 2]) -> bool {
    let lay = Layout::compute(screen_rect[2], screen_rect[3]);
    rt::with_ui(|u| {
        if !u.open {
            return false;
        }
        u.consumed_press = true;
        // Close button or tap outside modal closes UI
        if hit(mouse, lay.close_rect()) || !hit(mouse, [lay.px, lay.py, lay.pw, lay.ph]) {
            u.open = false;
            u.dirty = false;
            u.draft = u.live;
            return true;
        }
        // Tabs
        for idx in 0..7usize {
            if hit(mouse, lay.tab_rect(idx)) {
                u.tab = idx as u32;
                u.scroll = 0;
                return true;
            }
        }
        // Scroll buttons
        let rows = build_rows(u.tab, &u.draft);
        let vis = lay.visible_rows(u.tab);
        let max_scroll = rows.len().saturating_sub(vis);
        if hit(mouse, lay.scroll_up_rect()) {
            u.scroll = u.scroll.saturating_sub(2);
            return true;
        }
        if hit(mouse, lay.scroll_down_rect()) {
            u.scroll = (u.scroll + 2).min(max_scroll);
            return true;
        }
        // Presets
        for idx in 0..4usize {
            if hit(mouse, lay.preset_rect(idx)) {
                let preset = Preset::from_index(idx as u32);
                rt::apply_preset_to_draft(&mut u.draft, preset);
                u.dirty = true;
                u.need_remesh = true;
                u.need_ui_sync = true;
                u.status_msg = format!("Loaded {} preset", rt::PRESET_NAMES[idx]);
                return true;
            }
        }
        // Actions: 0=Undo, 1=Reset, 2=Apply, 3=Done
        if hit(mouse, lay.action_rect(0)) {
            u.draft = u.live;
            u.dirty = false;
            u.need_remesh = false;
            u.need_ui_sync = false;
            u.status_msg = "Reverted".into();
            return true;
        }
        if hit(mouse, lay.action_rect(1)) {
            let mut d = FullDraft::default();
            rt::apply_preset_to_draft(&mut d, Preset::UltraFps);
            u.draft = d;
            u.dirty = true;
            u.need_remesh = true;
            u.need_ui_sync = true;
            u.status_msg = "Defaults loaded (tap Apply)".into();
            return true;
        }
        if hit(mouse, lay.action_rect(2)) {
            u.apply_pending = true;
            u.dirty = false;
            u.status_msg = "Applied & Saved".into();
            return true;
        }
        if hit(mouse, lay.action_rect(3)) {
            if u.dirty {
                u.apply_pending = true;
                u.dirty = false;
            }
            u.open = false;
            return true;
        }
        // Rows
        let clamped_scroll = u.scroll.min(max_scroll);
        for (vi, row) in rows.iter().skip(clamped_scroll).take(vis).enumerate() {
            let rr = lay.row_rect(u.tab, vi);
            if hit(mouse, rr) {
                let ctrl_w = (rr[2] * 0.44).clamp(76.0, 132.0);
                let cx = rr[0] + rr[2] - ctrl_w - 6.0;
                let frac = match &row.kind {
                    RowKind::Slider { frac: cur_f, .. } if mouse[0] < cx => {
                        let next = *cur_f + 0.14;
                        if next > 1.02 { 0.0 } else { next.min(1.0) }
                    }
                    _ => ((mouse[0] - cx) / ctrl_w).clamp(0.0, 1.0),
                };
                let (rm, ui) = mutate_row(&mut u.draft, u.tab, row.id, frac);
                u.dirty = true;
                u.need_remesh |= rm;
                u.need_ui_sync |= ui;
                u.status_msg.clear();
                return true;
            }
        }
        true
    })
}

pub(in crate::game) fn snapshot_draft(game: &Game<'_>) -> FullDraft {
    let s = &game.settings;
    let g = &s.horizon;
    let r = rt::Settings::read(|k| game.native_setting(rt::ID, k));
    let clouds_mode = match s.clouds.as_str() {
        "false" => 0,
        "fast" => 1,
        _ => 2,
    };
    let upscaling = match g.upscaling {
        horizon_client::graphics::Upscaling::Native => 0,
        horizon_client::graphics::Upscaling::Quality => 1,
        horizon_client::graphics::Upscaling::Balanced => 2,
        horizon_client::graphics::Upscaling::Performance => 3,
        horizon_client::graphics::Upscaling::UltraPerformance => 4,
    };
    let present_mode = match g.present_mode {
        horizon_client::graphics::PresentMode::Auto => 0,
        horizon_client::graphics::PresentMode::Fifo => 1,
        horizon_client::graphics::PresentMode::Mailbox => 2,
        horizon_client::graphics::PresentMode::Immediate => 3,
    };
    let overlay_idx = match g.overlay {
        horizon_client::graphics::Overlay::Off => 0,
        horizon_client::graphics::Overlay::Fps => 1,
        horizon_client::graphics::Overlay::Graph => 2,
    };
    FullDraft {
        r,
        render_distance: s.render_distance,
        simulation_distance: s.simulation_distance,
        max_fps: s.max_fps,
        vsync: s.vsync,
        smooth_lighting: s.smooth_lighting,
        biome_blend: s.biome_blend,
        cutout_leaves: s.cutout_leaves,
        clouds_mode,
        cloud_range: s.cloud_range,
        weather: g.weather,
        weather_radius: s.weather_radius,
        fog: g.fog,
        sky: g.sky,
        animated_textures: g.animated_textures,
        dither_cutout_mips: g.dither_cutout_mips,
        vignette: s.vignette,
        improved_transparency: s.improved_transparency,
        fxaa: g.fxaa,
        taa: g.taa,
        upscaling,
        mipmap_levels: s.mipmap_levels,
        cave_culling: g.cave_culling,
        entity_culling: g.entity_culling,
        entity_distance_pct: (s.entity_distance * 100.0).round() as u32,
        entity_shadows: s.entity_shadows,
        chunk_updates: g.chunk_updates,
        upload_budget_kib: g.upload_budget_kib,
        chunk_fade_cs: (s.chunk_fade * 100.0).round() as u32,
        particles: s.particles,
        resolution_scale: g.resolution_scale,
        present_mode,
        pacing_precise: matches!(g.pacing, horizon_client::graphics::Pacing::Precise),
        battery: g.battery,
        overlay_idx,
        shadow_cache: g.shadow_cache,
        gamma_boost: s.gamma > 1.5,
        dynamic_lights: s.extras.dynamic_lights,
        view_bobbing: s.view_bobbing,
        reduced_debug_info: s.reduced_debug_info,
    }
}

pub(in crate::game) fn apply_draft(game: &mut Game<'_>, d: FullDraft, remesh: bool, ui_sync: bool) {
    let s = &mut game.settings;
    s.render_distance = d.render_distance.clamp(2, 24);
    s.simulation_distance = d.simulation_distance.clamp(5, 16);
    s.max_fps = d.max_fps;
    s.vsync = d.vsync;
    s.smooth_lighting = d.smooth_lighting;
    s.biome_blend = d.biome_blend.clamp(0, 7);
    s.cutout_leaves = d.cutout_leaves;
    s.clouds = match d.clouds_mode {
        0 => "false",
        1 => "fast",
        _ => "true",
    }
    .to_owned();
    s.cloud_range = d.cloud_range.clamp(2, 32);
    s.weather_radius = d.weather_radius.clamp(0, 10);
    s.entity_distance = (d.entity_distance_pct.clamp(50, 150) as f32) / 100.0;
    s.entity_shadows = d.entity_shadows;
    s.chunk_fade = (d.chunk_fade_cs as f32) / 100.0;
    s.particles = d.particles.min(2);
    s.vignette = d.vignette;
    s.improved_transparency = d.improved_transparency;
    s.mipmap_levels = d.mipmap_levels.clamp(0, 4);
    s.view_bobbing = d.view_bobbing;
    s.reduced_debug_info = d.reduced_debug_info;

    s.horizon.weather = d.weather;
    s.horizon.fog = d.fog;
    s.horizon.sky = d.sky;
    s.horizon.animated_textures = d.animated_textures;
    s.horizon.dither_cutout_mips = d.dither_cutout_mips;
    s.horizon.fxaa = d.fxaa;
    s.horizon.taa = d.taa;
    s.horizon.upscaling = match d.upscaling {
        1 => horizon_client::graphics::Upscaling::Quality,
        2 => horizon_client::graphics::Upscaling::Balanced,
        3 => horizon_client::graphics::Upscaling::Performance,
        4 => horizon_client::graphics::Upscaling::UltraPerformance,
        _ => horizon_client::graphics::Upscaling::Native,
    };
    s.horizon.cave_culling = d.cave_culling;
    s.horizon.entity_culling = d.entity_culling;
    s.horizon.chunk_updates = d.chunk_updates;
    s.horizon.upload_budget_kib = d.upload_budget_kib;
    s.horizon.resolution_scale = d.resolution_scale.clamp(25, 200);
    s.horizon.present_mode = match d.present_mode {
        1 => horizon_client::graphics::PresentMode::Fifo,
        2 => horizon_client::graphics::PresentMode::Mailbox,
        3 => horizon_client::graphics::PresentMode::Immediate,
        _ => horizon_client::graphics::PresentMode::Auto,
    };
    s.horizon.pacing = if d.pacing_precise {
        horizon_client::graphics::Pacing::Precise
    } else {
        horizon_client::graphics::Pacing::Efficient
    };
    s.horizon.battery = d.battery;
    s.horizon.overlay = match d.overlay_idx {
        1 => horizon_client::graphics::Overlay::Fps,
        2 => horizon_client::graphics::Overlay::Graph,
        _ => horizon_client::graphics::Overlay::Off,
    };
    s.horizon.shadow_cache = d.shadow_cache;

    if d.gamma_boost {
        s.gamma = 10.0;
    } else if s.gamma > 1.5 {
        s.gamma = 1.0;
    }
    s.extras.dynamic_lights = d.dynamic_lights;

    rt::store_settings(d.r);
    rt::set_mod_active(game.native_on(rt::ID));
    for (k, v) in d.r.stored() {
        game.native_set_setting(rt::ID, k, &v);
    }

    if remesh {
        game.apply_settings();
        rt::mark_res_synced(game.settings.horizon.resolution_scale);
    } else if ui_sync {
        game.apply_ui_settings();
        rt::mark_res_synced(game.settings.horizon.resolution_scale);
    }
    game.settings.save(&Game::options_path());
    rt::reset_governors();
    rt::with_ui(|u| {
        u.live = d;
        u.draft = d;
        u.dirty = false;
        u.apply_pending = false;
        u.need_remesh = false;
        u.need_ui_sync = false;
    });
}

pub(in crate::game) fn open_ui(game: &Game<'_>) {
    let snap = snapshot_draft(game);
    rt::store_settings(snap.r);
    rt::with_ui(|u| {
        u.live = snap;
        u.draft = snap;
        u.dirty = false;
        u.open = true;
        u.status_msg.clear();
    });
}

pub fn handle_scroll(dy: f64) -> bool {
    rt::with_ui(|u| {
        if !u.open {
            return false;
        }
        let rows = build_rows(u.tab, &u.draft);
        let max_scroll = rows.len().saturating_sub(5);
        if dy > 0.0 {
            u.scroll = u.scroll.saturating_sub(1);
        } else if dy < 0.0 {
            u.scroll = (u.scroll + 1).min(max_scroll);
        }
        true
    })
}

pub fn handle_key(key: &str) -> bool {
    rt::with_ui(|u| {
        if !u.open {
            return false;
        }
        if key == "key.keyboard.escape" || key == "escape" || key == "Escape" {
            u.open = false;
            u.draft = u.live;
            u.dirty = false;
            return true;
        }
        let rows = build_rows(u.tab, &u.draft);
        let max_scroll = rows.len().saturating_sub(5);
        if key == "key.keyboard.up" || key == "key.keyboard.page.up" {
            u.scroll = u.scroll.saturating_sub(if key.contains("page") { 4 } else { 1 });
            return true;
        }
        if key == "key.keyboard.down" || key == "key.keyboard.page.down" {
            u.scroll = (u.scroll + if key.contains("page") { 4 } else { 1 }).min(max_scroll);
            return true;
        }
        true
    })
}
