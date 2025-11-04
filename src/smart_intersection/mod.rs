pub mod collision;
pub mod trajectory;
pub mod safety;

// Re-export main functions for convenience
pub use safety::is_safe_to_move;