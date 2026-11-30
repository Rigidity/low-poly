//! Headless mode: run the real game with no window, driven by a script.
//!
//! `cargo headless <script>` (an alias for `cargo run -- --headless <script>`)
//! renders every frame into an offscreen image instead of a window, feeds the
//! game the input the script describes, and exits when the script ends. Time
//! advances a fixed 1/60 s per frame and frames run back to back, so runs
//! are deterministic and quick.
//!
//! Frames are 1280×720 unless `--size <width>x<height>` says otherwise.
//! Add `--no-render` to run without a GPU at all: everything works except
//! `screenshot` and `grain`, which are skipped. CI runs every scenario in
//! `scenarios/` that way.
//!
//! # Script format
//!
//! One command per line. Blank lines and `#` comments are ignored.
//!
//! | Command | Effect |
//! |---|---|
//! | `wait <frames>` | Let that many frames run before the next command. |
//! | `press <button>` / `release <button>` | Press or release a key or mouse button. |
//! | `hold <button> <frames>` | `press`, `wait <frames>`, `release`. |
//! | `mouse <dx> <dy>` | Move the mouse by that many pixels this frame. |
//! | `cursor <x> <y>` | Put the cursor at that pixel of the frame (0 0 is the top left), for pointing at UI. |
//! | `scroll <lines>` | Turn the mouse wheel that many notches this frame: positive away from you (up), negative toward you. |
//! | `type <text>` | Type the text (the rest of the line), a key press and release per character, into whatever has the keyboard. |
//! | `screenshot <path.png>` | Save this frame as a PNG. |
//! | `grain` | Print a texture-noise number for this frame (see below). |
//! | `inspect <Type>` | Print that component on every entity that has it, or that resource. |
//! | `timing` | Print the mean and worst wall-clock frame time since the last `timing` (or the start). |
//!
//! The mouse commands (`cursor`, mouse buttons, `scroll`) also drive
//! `bevy_picking`'s mouse pointer, aimed at the image the frame renders
//! into (the primary window without rendering), so UI responds to them as
//! it does to a real mouse: hovering, clicking and dragging nodes.
//!
//! Buttons are Bevy [`KeyCode`] names (`KeyW`, `Space`, `ShiftLeft`,
//! `Escape`, …) or `MouseLeft`, `MouseRight`, `MouseMiddle`. Components are
//! reflected type names, short (`Spin`, `Transform`) or full
//! (`low_poly::spinner::Spin`).
//!
//! Commands between two `wait`s all happen on the same frame. `screenshot`,
//! `grain` and `inspect` see the state at the end of that frame, so put a
//! `wait` between a `screenshot` and input meant to come after it.
//! `timing` is for comparing performance between runs on the same machine;
//! put a `timing` just before the stretch to measure, to leave startup out.
//!
//! `grain` is the mean difference between neighbouring pixels (0–255,
//! averaged over RGB) across every pair where neither pixel is the
//! background ([`ClearColor`]). Lower is smoother. Only compare it between
//! runs of the same view, for example before and after a shader change.
//!
//! A rendered run fails (exits with an error) if a render pipeline failed to
//! compile, such as a shader with an error, since that otherwise only shows
//! up as missing geometry in screenshots. When the script ends, the run waits
//! for pipelines still compiling, but a pipeline that hasn't been requested
//! yet can't be checked, so scenarios should run for at least a few frames.

use std::time::Duration;

use bevy::{
    app::PluginGroupBuilder,
    audio::AudioPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    window::{ExitCondition, WindowResolution},
    winit::WinitPlugin,
};

mod capture;
mod input;
mod pipelines;
mod runner;
mod script;
#[cfg(test)]
mod tests;

pub use runner::HeadlessPlugin;
pub use script::Script;

/// Fixed time step for every headless frame.
pub(crate) const FRAME_TIME: Duration = Duration::from_nanos(1_000_000_000 / 60);
/// Size of the offscreen image the camera renders into, unless
/// `--size` gives another.
pub const RESOLUTION: UVec2 = UVec2::new(1280, 720);
/// Give up if captures are still pending or pipelines still compiling this
/// many frames after the script ended, so a broken capture or a shader that
/// never loads can't hang an agent forever.
const END_TIMEOUT_FRAMES: u32 = 600;

/// [`DefaultPlugins`] set up to run without a window. With `rendering` off
/// there's no GPU at all (for CI); screenshots are then skipped. There's no
/// audio either: opening an output device is slow, and on a machine without
/// a sound card (CI) ALSA prints a screenful of errors for every app.
pub fn default_plugins(rendering: bool) -> PluginGroupBuilder {
    sized_plugins(rendering, RESOLUTION)
}

/// [`default_plugins`], rendering frames `size` pixels big.
pub fn sized_plugins(rendering: bool, size: UVec2) -> PluginGroupBuilder {
    let mut wgpu = WgpuSettings::default();
    if !rendering {
        wgpu.backends = None;
    }
    DefaultPlugins
        .build()
        .disable::<WinitPlugin>()
        .disable::<AudioPlugin>()
        .set(WindowPlugin {
            // A primary window entity still exists so cursor grabbing and
            // window-targeted input work, but nothing creates an OS window.
            primary_window: Some(Window {
                resolution: WindowResolution::new(size.x, size.y),
                ..default()
            }),
            exit_condition: ExitCondition::DontExit,
            close_when_requested: false,
            ..default()
        })
        .set(RenderPlugin {
            render_creation: wgpu.into(),
            // Compile shaders up front so early frames aren't blank.
            synchronous_pipeline_compilation: true,
            ..default()
        })
}
