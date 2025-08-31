use anyhow::Result;
use clap::Parser;
use sqlx::mysql::MySqlPoolOptions;
use std::time::Duration;
use tracing::info;

mod benchmark;
mod database;
mod models;

use benchmark::PerformanceBenchmark;

#[derive(Parser)]
#[command(name = "benchmark-runner")]
#[command(about = "Database design pattern benchmark runner")]
struct Args {
    #[arg(long, default_value = "localhost")]
    db_host: String,

    #[arg(long, default_value = "3306")]
    db_port: u16,

    #[arg(long, default_value = "dev")]
    db_user: String,

    #[arg(long, default_value = "dev")]
    db_password: String,

    #[arg(long, default_value = "structure_comparison")]
    db_name: String,

    #[arg(long, default_value = "5")]
    iterations: u32,

    #[arg(long, default_value = "3000")]
    server_port: u16,

    #[arg(long, default_value = "10")]
    server_timeout_seconds: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    info!("🚀 Starting database performance measurement system...");

    // Create database connection
    let database_url = format!(
        "mysql://{}:{}@{}:{}/{}",
        args.db_user, args.db_password, args.db_host, args.db_port, args.db_name
    );

    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(30))
        .connect(&database_url)
        .await?;

    info!("✅ Connected to database");

    // Create benchmark instance
    let benchmark = PerformanceBenchmark::new(pool.clone());

    // Run benchmark with setup
    info!("🧪 Running benchmark with database setup...");
    let results = benchmark.run_all_tests_with_setup(args.iterations).await?;

    // Print results
    info!("📊 Benchmark Results:");
    info!("=====================");
    
    // Performance results
    info!("🏃‍♂️ Performance Results:");
    info!("  Flat Table - Simple: {:.3}ms, Complex: {:.3}ms, Business Logic: {:.3}ms",
        results.performance.flat_table.simple_search.execution_time_ms,
        results.performance.flat_table.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms),
        results.performance.flat_table.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms)
    );
    
    info!("  EAV Pattern - Simple: {:.3}ms, Complex: {:.3}ms, Business Logic: {:.3}ms",
        results.performance.eav_pattern.simple_search.execution_time_ms,
        results.performance.eav_pattern.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms),
        results.performance.eav_pattern.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms)
    );
    
    info!("  Recommended Pattern - Simple: {:.3}ms, Complex: {:.3}ms, Business Logic: {:.3}ms",
        results.performance.recommended_pattern.simple_search.execution_time_ms,
        results.performance.recommended_pattern.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms),
        results.performance.recommended_pattern.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms)
    );

    info!("  JSON Pattern - Simple: {:.3}ms, Complex: {:.3}ms, Business Logic: {:.3}ms",
        results.performance.json_pattern.simple_search.execution_time_ms,
        results.performance.json_pattern.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms),
        results.performance.json_pattern.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms)
    );

    info!("  Partitioned Pattern - Simple: {:.3}ms, Complex: {:.3}ms, Business Logic: {:.3}ms",
        results.performance.partitioned_pattern.simple_search.execution_time_ms,
        results.performance.partitioned_pattern.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms),
        results.performance.partitioned_pattern.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms)
    );

    // Summary
    info!("📋 Summary:");
    info!("  Best Performance: {}", results.summary.best_performance_pattern);
    info!("  Overall Recommendation: {}", results.summary.overall_recommendation);

    // Performance ranking
    info!("🏆 Performance Ranking:");
    for (i, pattern) in results.summary.performance_ranking.iter().enumerate() {
        info!("  {}. {}", i + 1, pattern);
    }

    info!("✅ Benchmark completed successfully!");

    Ok(())
}
