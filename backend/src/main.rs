mod db;
mod models;
mod repository;
mod error;
mod math;
mod domain;
mod engine;

use db::Database;
use error::Result;

#[tokio::main]
async fn main() -> Result<()> {
    println!("FaraidhCalc API - Starting...");

    // Run faraidh engine demo
    run_faraidh_demo();

    // Initialize database connection
    let db = Database::from_env().await?;

    // Health check
    db.health_check().await?;
    println!("Database connection successful!");

    Ok(())
}

/// Demo function to showcase the faraidh calculation engine
fn run_faraidh_demo() {
    use domain::{Estate, Heir, HeirSet, HeirType};
    use engine::FaraidhEngine;

    println!("\n=== Faraidh Engine Demo ===\n");

    // Example 1: Wife + 2 Sons
    println!("Example 1: Wife + 2 Sons");
    println!("Estate: Rp 100.000.000");
    let estate = Estate::new("100000000".to_string(), "0".to_string(), "0".to_string()).unwrap();
    let mut heirs = HeirSet::new();
    heirs.add_heir(Heir::new(HeirType::Wife, 1));
    heirs.add_heir(Heir::new(HeirType::Son, 2));

    match FaraidhEngine::calculate_inheritance(estate, heirs) {
        Ok(result) => {
            println!("Calculation successful:");
            for heir_result in &result.heirs {
                println!("  - {}: {} = {} ({})",
                    heir_result.heir_type,
                    heir_result.share.fraction.to_fraction_string(),
                    heir_result.share.amount,
                    heir_result.share.explanation
                );
            }
            if result.has_aul {
                println!("  Note: Aul (proportional reduction) was applied");
            }
        }
        Err(e) => println!("Error: {}", e),
    }

    println!("\nExample 2: Husband + Father + Mother + 2 Daughters (Aul Scenario)");
    println!("Estate: Rp 100.000.000");
    let estate2 = Estate::new("100000000".to_string(), "0".to_string(), "0".to_string()).unwrap();
    let mut heirs2 = HeirSet::new();
    heirs2.add_heir(Heir::new(HeirType::Husband, 1));
    heirs2.add_heir(Heir::new(HeirType::Father, 1));
    heirs2.add_heir(Heir::new(HeirType::Mother, 1));
    heirs2.add_heir(Heir::new(HeirType::Daughter, 2));

    match FaraidhEngine::calculate_inheritance(estate2, heirs2) {
        Ok(result) => {
            println!("Calculation successful:");
            for heir_result in &result.heirs {
                println!("  - {}: {} = {} ({})",
                    heir_result.heir_type,
                    heir_result.share.fraction.to_fraction_string(),
                    heir_result.share.amount,
                    heir_result.share.explanation
                );
            }
            if result.has_aul {
                println!("  Note: Aul (proportional reduction) was applied");
            }
            for warning in &result.warnings {
                println!("  Warning: {}", warning);
            }
        }
        Err(e) => println!("Error: {}", e),
    }

    println!("\n=== End Demo ===\n");
}
