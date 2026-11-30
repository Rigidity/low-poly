//! The command line, and the Bevy Remote Protocol for the windowed game.
//!
//! BRP (`dev` feature only): JSON-RPC over HTTP on 127.0.0.1:15702
//! (override with `BRP_PORT`) to query and edit the live ECS. Headless runs
//! (`--headless`, see `crate::headless`) don't start it, so parallel runs
//! never fight over the port.

use std::path::PathBuf;

use bevy::prelude::*;

/// The command line. See [`Cli::from_args`].
#[derive(Debug, Default, PartialEq)]
pub struct Cli {
    /// `--headless <script>`: no window; run the script, then exit.
    pub headless: Option<PathBuf>,
    /// `--no-render` (with `--headless`): no GPU at all; screenshots are
    /// skipped. For CI, which has no GPU.
    pub no_render: bool,
    /// `--size <width>x<height>` (with `--headless`): render frames this
    /// many pixels big instead of 1280×720.
    pub size: Option<UVec2>,
}

impl Cli {
    /// Parses the arguments after the program name. Panics on unknown or
    /// malformed ones, with a message saying what was wrong.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Self {
        let mut cli = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--headless" => {
                    cli.headless = Some(PathBuf::from(
                        args.next().expect("--headless needs a script path"),
                    ));
                }
                "--no-render" => cli.no_render = true,
                "--size" => {
                    cli.size = Some(
                        args.next()
                            .and_then(|size| {
                                let (w, h) = size.split_once('x')?;
                                Some(UVec2::new(w.parse().ok()?, h.parse().ok()?))
                            })
                            .filter(|size| size.min_element() > 0)
                            .expect("--size needs a size like 2560x1440"),
                    );
                }
                other => panic!("unknown argument: {other}"),
            }
        }
        assert!(
            !cli.no_render || cli.headless.is_some(),
            "--no-render only works with --headless"
        );
        assert!(
            cli.size.is_none() || cli.headless.is_some(),
            "--size only works with --headless"
        );
        cli
    }
}

/// Starts the Bevy Remote Protocol in dev builds; nothing otherwise.
pub struct DevToolsPlugin;

impl Plugin for DevToolsPlugin {
    #[cfg_attr(not(feature = "dev"), allow(unused_variables))]
    fn build(&self, app: &mut App) {
        #[cfg(feature = "dev")]
        {
            use bevy::remote::{
                RemotePlugin,
                http::{DEFAULT_PORT, RemoteHttpPlugin},
            };

            let port = std::env::var("BRP_PORT")
                .ok()
                .and_then(|port| port.parse().ok())
                .unwrap_or(DEFAULT_PORT);
            app.add_plugins((
                RemotePlugin::default(),
                RemoteHttpPlugin::default().with_port(port),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_args_means_the_windowed_game() {
        assert_eq!(Cli::from_args(args(&[])), Cli::default());
    }

    #[test]
    fn parses_headless_flags() {
        let cli = Cli::from_args(args(&[
            "--headless",
            "scenarios/spin.txt",
            "--no-render",
            "--size",
            "640x360",
        ]));
        assert_eq!(cli.headless, Some(PathBuf::from("scenarios/spin.txt")));
        assert!(cli.no_render);
        assert_eq!(cli.size, Some(UVec2::new(640, 360)));
    }

    #[test]
    #[should_panic(expected = "--no-render only works with --headless")]
    fn no_render_needs_headless() {
        Cli::from_args(args(&["--no-render"]));
    }

    #[test]
    #[should_panic(expected = "--size needs a size")]
    fn rejects_a_malformed_size() {
        Cli::from_args(args(&["--headless", "a.txt", "--size", "0x5"]));
    }
}
