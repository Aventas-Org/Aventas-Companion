//! Everything Aventas Companion does that is not drawing: the Aventas API
//! client, browser sign-in, settings, game detection and signed updates.

pub mod api;
pub mod art;
pub mod auth;
pub mod combat;
pub mod demo;
mod demo_moves;
mod demo_rounds;
pub mod discord;
pub mod game;
pub mod goals;
pub mod grind;
pub mod http;
pub mod model;
pub mod plan;
pub mod rank;
pub mod recap;
pub mod replay;
pub mod review;
pub mod rounds;
pub mod settings;
pub mod story;
pub mod token;
pub mod update;

/// The website that owns accounts and serves the Companion API.
pub const SITE: &str = "https://aventasgaming.com";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
