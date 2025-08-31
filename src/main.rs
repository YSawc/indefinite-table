use axum::{
    extract::State,
    response::Json,
    routing::{get, post},
    Router,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use std::sync::Arc;
use tracing::{info, warn};

mod benchmark;
mod database;
mod models;

use benchmark::PerformanceBenchmark;
use database::DatabaseConfig;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Database host
    #[arg(long, default_value = "localhost")]
    db_host: String,

    /// Database port
    #[arg(long, default_value = "3306")]
    db_port: u16,

    /// Database name
    #[arg(long, default_value = "structure_comparison")]
    db_name: String,

    /// Database user
    #[arg(long, default_value = "root")]
    db_user: String,

    /// Database password
    #[arg(long, default_value = "")]
    db_password: String,

    /// Server port
    #[arg(long, default_value = "3000")]
    port: u16,
}

#[derive(Clone)]
struct AppState {
    pool: MySqlPool,
    benchmark: Arc<PerformanceBenchmark>,
}

#[derive(Serialize)]
struct BenchmarkResponse {
    success: bool,
    message: String,
    results: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct BenchmarkRequest {
    iterations: Option<u32>,
    auto_setup: Option<bool>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Logging configuration
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    info!("🚀 Starting database performance measurement system...");

    // Database connection configuration
    let db_config = DatabaseConfig {
        host: args.db_host,
        port: args.db_port,
        database: args.db_name,
        username: args.db_user,
        password: args.db_password,
    };

    // Create database pool
    let pool = database::create_pool(&db_config).await?;
    info!("✅ Connected to database");

    // Create benchmark instance
    let benchmark = Arc::new(PerformanceBenchmark::new(pool.clone()));

    // Application state
    let state = AppState {
        pool,
        benchmark,
    };

    // Router configuration
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .route("/benchmark", post(run_benchmark))
        .route("/benchmark/performance", post(run_performance_test))
        .route("/benchmark/extensibility", post(run_extensibility_test))
        .route("/benchmark/maintainability", post(run_maintainability_test))
        .route("/setup", post(setup_database))
        .with_state(state);

    let addr = format!("0.0.0.0:{}", args.port);
    info!("🌐 Starting server: http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> &'static str {
    "Database Performance Benchmark API\n\n\
    Available endpoints:\n\
    - GET  /health                    - Health check\n\
    - POST /benchmark                 - Run all benchmarks (auto_setup: true for automatic setup)\n\
    - POST /benchmark/performance     - Run performance tests (auto_setup: true for automatic setup)\n\
    - POST /benchmark/extensibility   - Run extensibility tests\n\
    - POST /benchmark/maintainability - Run maintainability tests\n\
    - POST /setup                     - Setup database tables and data\n\n\
    Example request:\n\
    {\n\
      \"test_type\": \"all\",\n\
      \"iterations\": 3,\n\
      \"auto_setup\": true\n\
    }"
}

async fn health_check(State(state): State<AppState>) -> Json<BenchmarkResponse> {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => Json(BenchmarkResponse {
            success: true,
            message: "Database connection is healthy".to_string(),
            results: None,
        }),
        Err(e) => {
            warn!("Health check failed: {}", e);
            Json(BenchmarkResponse {
                success: false,
                message: format!("Database connection failed: {}", e),
                results: None,
            })
        }
    }
}

async fn run_benchmark(
    State(state): State<AppState>,
    Json(payload): Json<BenchmarkRequest>,
) -> Json<BenchmarkResponse> {
    info!("🧪 Running all benchmark tests...");

    let iterations = payload.iterations.unwrap_or(5);
    let auto_setup = payload.auto_setup.unwrap_or(false);

    // Run benchmark with or without setup
    let results = if auto_setup {
        state.benchmark.run_all_tests_with_setup(iterations).await
    } else {
        state.benchmark.run_all_tests(iterations).await
    };

    match results {
        Ok(results) => {
            info!("✅ Benchmark tests completed");
            Json(BenchmarkResponse {
                success: true,
                message: "All benchmarks completed successfully".to_string(),
                results: Some(serde_json::to_value(results).unwrap()),
            })
        }
        Err(e) => {
            warn!("Error occurred during benchmark test: {}", e);
            Json(BenchmarkResponse {
                success: false,
                message: format!("Benchmark failed: {}", e),
                results: None,
            })
        }
    }
}

async fn run_performance_test(
    State(state): State<AppState>,
    Json(payload): Json<BenchmarkRequest>,
) -> Json<BenchmarkResponse> {
    info!("🏃‍♂️ Running performance tests...");

    let iterations = payload.iterations.unwrap_or(5);
    let auto_setup = payload.auto_setup.unwrap_or(false);

    // Run performance tests with or without setup
    let results = if auto_setup {
        state.benchmark.run_performance_tests_with_setup(iterations).await
    } else {
        state.benchmark.run_performance_tests(iterations).await
    };

    match results {
        Ok(results) => {
            info!("✅ Performance tests completed");
            Json(BenchmarkResponse {
                success: true,
                message: "Performance tests completed successfully".to_string(),
                results: Some(serde_json::to_value(results).unwrap()),
            })
        }
        Err(e) => {
            warn!("Error occurred during performance test: {}", e);
            Json(BenchmarkResponse {
                success: false,
                message: format!("Performance test failed: {}", e),
                results: None,
            })
        }
    }
}

async fn run_extensibility_test(
    State(state): State<AppState>,
) -> Json<BenchmarkResponse> {
    info!("🔧 Running extensibility tests...");

    match state.benchmark.run_extensibility_tests().await {
        Ok(results) => {
            info!("✅ Extensibility tests completed");
            Json(BenchmarkResponse {
                success: true,
                message: "Extensibility tests completed successfully".to_string(),
                results: Some(serde_json::to_value(results).unwrap()),
            })
        }
        Err(e) => {
            warn!("Error occurred during extensibility test: {}", e);
            Json(BenchmarkResponse {
                success: false,
                message: format!("Extensibility test failed: {}", e),
                results: None,
            })
        }
    }
}

async fn run_maintainability_test(
    State(state): State<AppState>,
) -> Json<BenchmarkResponse> {
    info!("🔧 Running maintainability tests...");

    match state.benchmark.run_maintainability_tests().await {
        Ok(results) => {
            info!("✅ Maintainability tests completed");
            Json(BenchmarkResponse {
                success: true,
                message: "Maintainability tests completed successfully".to_string(),
                results: Some(serde_json::to_value(results).unwrap()),
            })
        }
        Err(e) => {
            warn!("Error occurred during maintainability test: {}", e);
            Json(BenchmarkResponse {
                success: false,
                message: format!("Maintainability test failed: {}", e),
                results: None,
            })
        }
    }
}

async fn setup_database(State(state): State<AppState>) -> Json<BenchmarkResponse> {
    info!("🗄️ Running database setup...");

    match database::setup_database(&state.pool).await {
        Ok(_) => {
            info!("✅ Database setup completed");
            Json(BenchmarkResponse {
                success: true,
                message: "Database setup completed successfully".to_string(),
                results: None,
            })
        }
        Err(e) => {
            warn!("Error occurred during database setup: {}", e);
            Json(BenchmarkResponse {
                success: false,
                message: format!("Database setup failed: {}", e),
                results: None,
            })
        }
    }
}
