pub mod rule;
pub mod hijab;
pub mod asabah;
pub mod aul;
pub mod faraidh_engine;

#[cfg(test)]
mod fiqh_validation_tests;

pub use faraidh_engine::{FaraidhEngine, CalculationResult, HeirResult};
