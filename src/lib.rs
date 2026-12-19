//! Red Cross: the crosshair turns red while you aim at an entity that is
//! inside your reach. `crosshair_target()` is the game's own crosshair hit
//! (Minecraft.hitResult), which is already limited to your current interaction
//! range, so "an entity is targeted" means "it is in reach".
//!
//! Built on the same API calls as the Health Bar example (MIT, by thatr):
//! `gui_render_post`, `ClientHost::crosshair_target`, `event.batch.fill`,
//! and a key mapping for the toggle.

use std::sync::atomic::{AtomicBool, Ordering};

use mod_api::{self, ClientHost, CrosshairTarget, GuiRenderPostEvent, Hooks, KeyRegistration, Registrar, RegistrationContext};

/// Must match the mod id in horizon-mod.toml (used to look up the toggle key).
const MOD_ID: &str = "hp_bar";
const KEY_NAME: &str = "Crosshair";

const RED: u32 = 0xFFFF_2020;
const OUTLINE: u32 = 0xFF10_1215;
/// Vanilla's crosshair sprite is 15x15 GUI pixels, centred on the screen.
const SPRITE: f32 = 15.0;
/// Arm length from the centre pixel (7 covers the whole sprite).
const ARM: f32 = 7.0;

static ENABLED: AtomicBool = AtomicBool::new(true);
static WAS_DOWN: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Mod;

/// Centre pixel of the vanilla crosshair for a GUI of `sw` x `sh`.
fn centre(sw: f32, sh: f32) -> (f32, f32) {
    (((sw - SPRITE) / 2.0).floor() + (SPRITE / 2.0).floor(), ((sh - SPRITE) / 2.0).floor() + (SPRITE / 2.0).floor())
}

/// Rectangles `[x, y, w, h]` and colours of the red cross, back to front:
/// dark outline first, then the red lines.
fn cross_rects(sw: f32, sh: f32) -> [([f32; 4], u32); 4] {
    let (cx, cy) = centre(sw, sh);
    let len = ARM * 2.0 + 1.0;
    [
        ([cx - ARM - 1.0, cy - 1.0, len + 2.0, 3.0], OUTLINE),
        ([cx - 1.0, cy - ARM - 1.0, 3.0, len + 2.0], OUTLINE),
        ([cx - ARM, cy, len, 1.0], RED),
        ([cx, cy - ARM, 1.0, len], RED),
    ]
}

/// True when the crosshair is on any entity. The target is already limited to reach.
fn aimed_at_entity(target: &Option<CrosshairTarget>) -> bool {
    matches!(target, Some(CrosshairTarget::Entity { .. }))
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        r.register_key_mapping(KeyRegistration::new(KEY_NAME, "key.keyboard.backslash"));
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        let menu_open = host.current_screen().is_some() || host.observed_screen_id().is_some();
        if event.gui_hidden || menu_open {
            WAS_DOWN.store(false, Ordering::Relaxed);
            return;
        }

        // Toggle on key press (edge detected, so holding the key flips it once).
        let down = host
            .mod_key(MOD_ID, KEY_NAME)
            .map(|(key, _)| !key.is_empty() && key != "key.keyboard.unknown" && host.is_key_down(&key))
            .unwrap_or(false);
        if down && !WAS_DOWN.swap(true, Ordering::Relaxed) {
            ENABLED.fetch_xor(true, Ordering::Relaxed);
        } else if !down {
            WAS_DOWN.store(false, Ordering::Relaxed);
        }
        if !ENABLED.load(Ordering::Relaxed) {
            return;
        }

        if !aimed_at_entity(&host.crosshair_target()) {
            return;
        }

        let [sw, sh] = event.batch.size();
        for (rect, color) in cross_rects(sw, sh) {
            event.batch.fill(rect, color);
        }
    }
}
