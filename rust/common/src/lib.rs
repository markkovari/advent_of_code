pub mod algorithms;
pub mod geometry;
pub mod input;
pub mod macros;
pub mod runner;
pub mod solution;

pub use algorithms::{bfs, dijkstra};
pub use geometry::{Direction, Point};
pub use runner::run_solution;
pub use solution::Solution;

// Re-export insta for macros
pub use insta;

/// Calculates the layer size for a fixed image dimension.
pub const fn layer_size(width: u32, height: u32) -> u32 {
    width * height
}
