<p align="center">
  <img src="assets/logo.jpg" width="180" alt="Rustium Logo" />
</p>

<h1 align="center">Rustium</h1>

<p align="center">
  <strong>Sodium-style Graphics & Sodium Extra Customizer + Big-Farm Redstone Anti-Freeze Mod</strong><br />
  Built for <strong>Creeper Launcher v1.0.2</strong> (Horizon 26.3 Native Engine, <code>NATIVE_HOOKS_API = 415</code>)
</p>

---

## Features

- **Sodium-Style Dark Slate + Emerald Custom UI** (`ui.rs`)
  - 7 sidebar tabs: `General`, `Quality`, `Performance`, `Anim & Part.`, `Details & Fog`, `Redstone`, `Stabilizer`
  - Real ON/OFF toggle switches, clickable slider tracks, cycle pills, scrollbar & touch/mouse scroll buttons
  - Bottom preset bar (`Potato`, `Ultra`, `Bal.`, `Fancy`), `Undo`, `Reset`, `Apply`, `Done`
  - Live header telemetry (`FPS`, `1% Low`, `p90 ms`, `Res%`, `RS ms`)
- **p90 FPS Stabilizer & Dedicated Frame Pacer** (`runtime.rs`, `update_world.rs`)
  - Measures true uncapped work time (subtracts own sleep + GPU wait)
  - Locks stable tier (`30 / 40 / 45 / 60 / 90 / 120 FPS`) without double-sleeping against `limit_frame()`
  - Zero-remesh **Dynamic Resolution** (`set_world_post`) and **Adaptive Render Distance** (`streaming.radius`)
- **Sodium Extra Features** (`frame_fog.rs`, `hud.rs`, `particle_cap.rs`)
  - Per-dimension Fog scaling / disable (`Overworld`, `Nether`, `End`, `Water`, `Lava`)
  - `Animated Textures`, `Dither Cutout Mips`, `Particles Mode`, `Particle Burst Cap`, `Rain Splashes` suppression
  - `Gamma Boost (10x)`, `Dynamic Lights`, `View Bobbing`, `Shadow Cache`, `Reduced Debug Info`
  - Customizable **HUD Overlay** (`Off / Top-Left / Top-Right / Bot-Left / Bot-Right`): `FPS + 1% Low`, `p90 / RS ms`, `Lock / Res / Drop`, `Coords XYZ`, `Def / HS / Sv`
- **Big-Farm Redstone Anti-Freeze Engine** (`tick_scheduled.rs`, `tick_hopper.rs`, `push_piston_entities.rs`)
  - **Adaptive Time-Budgeted Scheduled Tick Governor** (`Game::tick_scheduled`): runs exact vanilla code on small builds; engages budgeted `begin_tick` during big-farm surges (zero ticks dropped — excess stays safely queued)
  - **Smart Idle-Hopper Sleep & Distance Throttler** (`machines::Game::tick_hopper`): staggered hash-phase backoff
  - **Piston Farm Entity-Push Guard** (`piston_push::Game::push_piston_entities`): distance-filtered push cap
  - **Dropped Item Cleanup** (`item_cleanup.rs`): protects 8-block player radius & `u32::MAX` infinite-pickup items

## Install & Build (Important)

1. Import `dist/rustium-creeper-launcher-1.0.1.hmod` into **Creeper Launcher v1.0.2**.
2. Compile it via **Compiler → Native .so Build → Build Native .so** (or `packaging/android/native_build.sh`).
   > Simply importing `.hmod` without running **Native .so Build** only activates Creeper Launcher's static `.hmod` preview scanner (`android_bundled.rs`), not Rustium's real Sodium-style UI or redstone mixin hooks.
3. Restart the game and open **Options → Mods → Rustium → Open Rustium UI [Sodium Style]** or type `/rustium` in chat.

### Chat Commands
`/rustium [ui|status|potato|ultra|balanced|fancy|redstone off|smart|farm|fog <0-300>|reset]`

## Package Locally (Offline)
```sh
python3 scripts/package_hmod.py
```

## Compatibility Pins
- `game`: `26.3`
- `horizon`: `4a9eb49ff94bd9d5de1fccd6fe46fbe448b92ce1`
- `mixins`: `1e758beab4f00b7ab82183f5b4a7ec4f42599a98`
- `hooks`: `415`
