// Library exports for testing
pub mod domain;
pub mod math;
pub mod engine;
pub mod error;
pub mod models;
pub mod repository;
pub mod db;
pub mod api;

// Re-export main types
pub use engine::FaraidhEngine;
pub use domain::{Estate, Heir, HeirSet, HeirType};
pub use math::Fraction;
