# Agent guide

A Bevy 0.20 low-poly 3D game, developed mostly by agents. Rust is pinned in
`rust-toolchain.toml`.

## Commands

| Task | Command |
|---|---|
| Build | `cargo build` |
| Tests | `cargo test` |
| Lint (must be clean) | `cargo clippy --all-targets -- -D warnings` |
| Format | `cargo fmt` |
| Play a scripted scenario, no window | `cargo headless <script>` |
| Shipping build | `cargo dist` |

`cargo run` and `cargo play` open the game window. They're for the user;
see "Don't open the game window" below.

Before you finish, run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`
and `cargo test`. CI runs the same checks, plus clippy with
`--no-default-features` and every scenario in `scenarios/` without a GPU.

## Build rules (these keep rebuilds at ~2s instead of ~10 min)

- Don't run `cargo clean` and don't delete `target/`.
- Don't change `rust-toolchain.toml`, the Bevy version, Bevy features or the
  `[profile.*]` sections unless the task is specifically about that. Each of
  these forces a full Bevy rebuild.
- Use the plain commands above. The `dev` feature (dynamic linking, hot
  reload, BRP) is on by default so every command shares one compiled Bevy.
  Don't add `--release` or `--no-default-features` while iterating; that builds
  a second copy of Bevy.
- `[profile.ci]` (Bevy at opt-level 1, no debug info) is for CI only. Don't
  use `--profile ci` locally; it builds another copy of Bevy.
- If cargo prints `Blocking waiting for file lock`, another build is using this
  checkout. Wait for it; don't kill it.
- Every checkout builds into its own `target/`. Never share one between
  worktrees (`CARGO_TARGET_DIR`, or `target-dir` in a `.cargo/config.toml`):
  cargo names the game's artifacts the same in every checkout and decides
  they're fresh by mtimes alone, so tests in one worktree would run another
  worktree's code. A new worktree gets Bevy already compiled from
  `scripts/seed-worktree-target.sh` (T3 Code runs it when it creates one), so
  its first build compiles only the game crate.
- After adding, removing or updating a dependency (anything that changes
  `Cargo.lock`, or Bevy's features), run
  `scripts/seed-worktree-target.sh --save` yourself once `cargo test --no-run`
  and `cargo clippy --all-targets -- -D warnings` have built it, without being
  asked. That adds the new dependencies to the seed, so other worktrees
  don't each compile them. Saving only adds, so it's safe on a branch that
  hasn't merged yet.

## Don't open the game window

Don't launch the game window yourself: no `cargo run` or `cargo play`. The
user plays the game and judges how it feels. Only open the window when the
user explicitly asks. Use headless mode (below) to see the game instead.

## Verifying changes

Every change gets both kinds of check:

- **Tests** for everything that can be checked in code and gives the same
  answer every run: game logic, math, parsing, state changes, input handling.
  If a behaviour can be asserted, assert it in a test rather than eyeballing it.
- **The headless runner** for everything you have to see or measure: how the
  game looks, UI layout, whether a feature feels right in motion, and
  performance. Run it after any visible change and look at the screenshots
  before you finish.

The headless runner is part of the codebase, not a fixed tool. When a check
needs something it can't do yet (new input types, new kinds of output, a
command that sets up a situation), extend the runner in `src/headless/`,
document the new command at the top of `src/headless.rs`, and add a test for
it. Keep `scenarios/` working when the game changes.

1. **Logic:** write headless tests. Build an `App` with `MinimalPlugins`, add
   only the systems under test, step time with
   `TimeUpdateStrategy::ManualDuration`, and call `app.update()`. See the test
   in `src/spinner.rs`. `Time<Virtual>` clamps each step to 250ms, so keep
   manual steps at or below that. To test the whole game, see
   `src/headless/tests.rs`, which runs it with no GPU.
2. **Gameplay and visuals:** write a scenario script and run
   `cargo headless <script>`. It runs the whole game with no window, rendering
   offscreen, feeds it the script's input at a fixed 60 fps, and exits when the
   script ends. `screenshot` saves PNGs you can open; `inspect` prints
   components to stdout. Example (`scenarios/spin.txt`):
   ```
   wait 5
   screenshot target/scenarios/spin/0-start.png
   inspect Spin
   ```
   The full command list is at the top of `src/headless.rs`. Put scenarios
   worth keeping in `scenarios/` (CI runs them all) and their screenshots
   under `target/`. Components only show up in `inspect` if they derive
   `Reflect` with `#[reflect(Component)]`.
3. **Live state (the user's window):** `cargo run` starts the Bevy Remote
   Protocol on `127.0.0.1:15702` (`BRP_PORT` picks another port). When the
   user has the game open and asks about it, query it:
   ```sh
   curl -s localhost:15702 -d '{"jsonrpc":"2.0","id":1,"method":"world.query","params":{"data":{"components":["low_poly::spinner::Spin"]}}}'
   ```

## Code layout

- `src/main.rs`: CLI flags and `App` setup only.
- `src/lib.rs`: `GamePlugin`, which registers one plugin per feature.
- `src/<feature>.rs` (or `src/<feature>/`): one plugin per gameplay feature,
  with its components, systems and tests. Put new features in new modules so
  parallel work doesn't collide. Touch `lib.rs` only to register the plugin.
- `src/devtools.rs`: the command line, and BRP for the windowed game.
- `src/headless.rs` and `src/headless/`: the headless runner.
- `scenarios/`: scenario scripts for the headless runner.
- `assets/`: loaded through `AssetServer`. They hot reload in dev builds.

## Conventions

- Derive `Reflect` and add `#[reflect(Component)]` on gameplay components.
- Keep systems small and give each one a single job. Prefer events, messages
  and observers over systems that reach into many unrelated queries.
- Clippy's `type_complexity` and `too_many_arguments` are allowed project-wide,
  because Bevy queries trip them. Fix every other warning.
