//! End-to-end: the whole game, run headless without a GPU, as CI runs the
//! scenarios.

use super::{HeadlessPlugin, Script, default_plugins};
use crate::GamePlugin;
use bevy::prelude::*;

/// The game with no GPU, running `script`.
fn game(script: &str) -> App {
    let mut app = App::new();
    app.add_plugins((
        default_plugins(false).disable::<bevy::log::LogPlugin>(),
        GamePlugin,
        HeadlessPlugin {
            script: Script::parse(script).unwrap(),
            rendering: false,
        },
    ));
    app.finish();
    app.cleanup();
    app
}

fn run_until_exit(app: &mut App, frames: usize) -> Option<AppExit> {
    (0..frames).find_map(|_| {
        app.update();
        app.should_exit()
    })
}

/// A script runs to the end and exits successfully, its waits taking a
/// frame each, and time stepping 1/60 s a frame.
#[test]
fn runs_the_game_to_the_end_of_the_script() {
    let mut app = game("wait 30\ninspect Spin\nscreenshot target/skipped.png");
    assert_eq!(run_until_exit(&mut app, 100), Some(AppExit::Success));
    let frames = app.world().resource::<bevy::diagnostic::FrameCount>().0;
    assert!((30..=33).contains(&frames), "ran {frames} frames");
    let elapsed = app.world().resource::<Time>().elapsed_secs();
    assert!((elapsed - frames as f32 / 60.0).abs() < 0.05, "{elapsed} s");
}

/// Script input reaches the game's input resources.
#[test]
fn script_input_reaches_the_game() {
    let mut app = game("press KeyW\nwait 2");
    app.update();
    let keys = app.world().resource::<ButtonInput<KeyCode>>();
    assert!(keys.pressed(KeyCode::KeyW));
}

/// Inspecting a type the game doesn't have fails the run.
#[test]
fn inspecting_an_unknown_type_fails() {
    let mut app = game("inspect NoSuchThing");
    assert_eq!(run_until_exit(&mut app, 10), Some(AppExit::error()));
}

/// Every scenario in `scenarios/` parses, so a command renamed in the
/// runner can't leave one broken until someone runs it.
#[test]
fn every_scenario_parses() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios");
    let mut count = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "txt") {
            Script::load(&path).unwrap();
            count += 1;
        }
    }
    assert!(count > 0, "no scenarios found");
}
