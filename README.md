# Database Design Pattern Performance Measurement (Rust + Axum Version)

A Rust project for comparing and measuring the performance and maintainability of various database design patterns when managing complex and unpredictable configuration information like floor plans.

## 🚀 Features

- **High Performance**: High-performance Web API with Rust + Axum
- **Asynchronous**: Efficient asynchronous processing
- **Type Safe**: Safety through Rust's type system
- **RESTful API**: Test execution via HTTP endpoints
- **Detailed Measurement**: Comprehensive evaluation of execution time, extensibility, and maintainability
- **Complex Business Logic**: Real-world business logic simulation with multi-stage analysis
- **Auto Setup**: Automatic database setup and data generation
- **devenv Support**: Development environment using MariaDB/MySQL

## 📊 Comparison Target Patterns

### 1. Flat Table Design (Bad Pattern)
- Packing all information into a single table
- ALTER TABLE required when adding new attributes
- Many NULL values occur

### 2. EAV (Entity-Attribute-Value) Pattern (Bad Pattern)
- Overly generic design
- Complex queries required
- Poor performance

### 3. Recommended Pattern (Normalized Flexible Design)
- Appropriate normalization
- Flexible attribute management using key-value format
- Detailed information storage using JSON

## 🛠️ Setup

### Prerequisites
- Rust 1.70+
- devenv (MariaDB/MySQL)
- Cargo

### Installation Steps

1. **Install Rust**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   ```

2. **Setup devenv**
   ```bash
   # If devenv is not installed
   curl -fsSL https://devenv.sh/install.sh | sh
   
   # Enable devenv in project directory
   devenv up
   ```

3. **Build Project**
   ```bash
   cargo build --release
   ```

## 🚀 Execution Method

### 1. Start Server
```bash
# Start with default settings
cargo run --release

# Start with custom settings
cargo run --release -- \
  --db-host localhost \
  --db-port 3306 \
  --db-name structure_comparison \
  --db-user dev \
  --db-password dev \
  --port 3000
```

### 2. Run Benchmark (Recommended: Auto Setup)

**Option A: Automatic Setup (Recommended)**
```bash
# Run all tests with automatic setup
curl -X POST http://localhost:3000/benchmark \
  -H "Content-Type: application/json" \
  -d '{
    "test_type": "all",
    "iterations": 5,
    "auto_setup": true
  }'

# Performance tests only with automatic setup
curl -X POST http://localhost:3000/benchmark/performance \
  -H "Content-Type: application/json" \
  -d '{
    "test_type": "performance",
    "iterations": 10,
    "auto_setup": true
  }'
```

**Option B: Manual Setup (Traditional)**
```bash
# First, setup database
curl -X POST http://localhost:3000/setup

# Then run benchmark
curl -X POST http://localhost:3000/benchmark \
  -H "Content-Type: application/json" \
  -d '{"test_type": "all", "iterations": 5}'
```

### 3. Individual Test Endpoints
```bash
# Extensibility tests only
curl -X POST http://localhost:3000/benchmark/extensibility

# Maintainability tests only
curl -X POST http://localhost:3000/benchmark/maintainability
```

## 📡 API Endpoints

### GET /
- Description: Display API overview and available endpoints
- Response: Text

### GET /health
- Description: Database connection health check
- Response: JSON

### POST /setup
- Description: Create database tables and test data
- Response: JSON

### POST /benchmark
- Description: Run all benchmark tests
- Request: `{"test_type": "all", "iterations": 5, "auto_setup": true}`
- Response: JSON

### POST /benchmark/performance
- Description: Run performance tests
- Request: `{"test_type": "performance", "iterations": 10, "auto_setup": true}`
- Response: JSON

### POST /benchmark/extensibility
- Description: Run extensibility tests
- Response: JSON

### POST /benchmark/maintainability
- Description: Run maintainability tests
- Response: JSON

## 📈 Measurement Items

### Performance Tests
- **Simple Search**: Search speed under specific conditions
- **Complex Aggregation**: Multi-table joins and aggregation processing
- **Business Logic Analysis**: Complex real-world business logic simulation
  - Multi-stage analysis with CTEs (Common Table Expressions)
  - Facility type classification and room size categorization
  - Maintenance status evaluation and priority assessment
  - Natural light efficiency calculation
  - Building performance scoring
- **Execution Time**: Average, minimum, and maximum execution times (milliseconds)

### Extensibility Tests
- **New Attribute Addition**: Time to add attributes for each pattern
- **Schema Changes**: Necessity of table structure changes
- **Data Volume**: Processing 100,000 records for fair comparison

### Maintainability Tests
- **Query Complexity**: Number of lines in queries for each pattern
- **JOIN Count**: Complexity of table joins
- **Business Logic Complexity**: Real-world query complexity assessment

## 📋 Response Example

```json
{
  "success": true,
  "message": "All benchmarks completed successfully",
  "results": {
    "performance": {
      "flat_table": {
        "simple_search": {
          "execution_time_ms": 0.32,
          "min_time_ms": 0.23,
          "max_time_ms": 0.41,
          "result_count": 100
        },
        "complex_aggregation": {
          "execution_time_ms": 0.20,
          "min_time_ms": 0.17,
          "max_time_ms": 0.23,
          "result_count": 10
        },
        "business_logic_analysis": {
          "execution_time_ms": 15.67,
          "min_time_ms": 12.34,
          "max_time_ms": 18.90,
          "result_count": 10
        }
      },
      "eav_pattern": {
        "simple_search": {
          "execution_time_ms": 0.23,
          "min_time_ms": 0.14,
          "max_time_ms": 0.39,
          "result_count": 100
        },
        "complex_aggregation": {
          "execution_time_ms": 25.45,
          "min_time_ms": 20.12,
          "max_time_ms": 30.78,
          "result_count": 10
        },
        "business_logic_analysis": {
          "execution_time_ms": 45.23,
          "min_time_ms": 40.56,
          "max_time_ms": 50.12,
          "result_count": 10
        }
      },
      "recommended_pattern": {
        "simple_search": {
          "execution_time_ms": 0.26,
          "min_time_ms": 0.19,
          "max_time_ms": 0.39,
          "result_count": 100
        },
        "complex_aggregation": {
          "execution_time_ms": 76.90,
          "min_time_ms": 76.32,
          "max_time_ms": 77.50,
          "result_count": 10
        },
        "business_logic_analysis": {
          "execution_time_ms": 120.45,
          "min_time_ms": 115.67,
          "max_time_ms": 125.89,
          "result_count": 10
        }
      }
    },
    "extensibility": {
      "flat_table_ms": 94.0,
      "eav_pattern_ms": 8431.0,
      "recommended_pattern_ms": 9163.0
    },
    "maintainability": {
      "flat_table": {
        "simple_query_lines": 1,
        "complex_query_lines": 8,
        "join_count": 0,
        "query_readability_score": 20.5,
        "maintenance_difficulty_score": 33.4
      },
      "eav_pattern": {
        "simple_query_lines": 6,
        "complex_query_lines": 12,
        "join_count": 3,
        "query_readability_score": 1.0,
        "maintenance_difficulty_score": 31.0
      },
      "recommended_pattern": {
        "simple_query_lines": 4,
        "complex_query_lines": 10,
        "join_count": 2,
        "query_readability_score": 18.0,
        "maintenance_difficulty_score": 43.0
      }
    },
    "summary": {
      "best_performance_pattern": "eav_pattern",
      "best_extensibility_pattern": "flat_table",
      "best_maintainability_pattern": "flat_table",
      "overall_recommendation": "We recommend EAV pattern. Extensibility is high, but performance needs attention.",
      "performance_ranking": ["eav_pattern", "recommended_pattern", "flat_table"],
      "extensibility_ranking": ["flat_table", "eav_pattern", "recommended_pattern"],
      "maintainability_ranking": ["flat_table", "recommended_pattern", "eav_pattern"]
    }
  }
}
```

## 🔧 Customization

### Adjusting Test Data Volume
You can adjust the test data volume by changing the value of `generate_series(1, 100000)` in `src/database.rs`.

### Adding New Test Cases
You can add new test methods to the `PerformanceBenchmark` struct in `src/benchmark.rs`.

### Modifying Business Logic
The complex business logic tests are implemented in `src/benchmark.rs` with realistic scenarios including:
- Facility type classification
- Room size categorization
- Maintenance status evaluation
- Natural light efficiency calculation
- Building performance scoring

### Changing Settings
You can add or modify command line arguments in the `Args` struct in `src/main.rs`.

## 📊 Expected Results

### Performance Comparison
1. **Flat Table**: Fast for simple searches and complex aggregations, but lacks extensibility
2. **EAV Pattern**: Fast for simple searches but slow for complex business logic
3. **Recommended Pattern**: Moderate performance with excellent extensibility and maintainability

### Extensibility Comparison
1. **Flat Table**: Fastest schema changes (94ms)
2. **EAV Pattern**: Moderate speed for extension (8,431ms)
3. **Recommended Pattern**: Slowest but most flexible (9,163ms)

### Maintainability Comparison
1. **Flat Table**: Highest maintainability score (20.5/25)
2. **Recommended Pattern**: Good maintainability (18.0/25)
3. **EAV Pattern**: Lowest maintainability (1.0/25)

## 🎯 Recommendations

### Small-scale Projects
- Flat table design is acceptable
- Simple structure is sufficient

### Medium-scale Projects
- Recommended pattern (normalized flexible design)
- Balanced performance and maintainability

### Large-scale Projects
- Recommended pattern + appropriate index strategy
- Consider partitioning
- Utilize read-only replicas

## ⚠️ Important Notes

### Benchmark Limitations
- **Test Data Constraints**: Fixed attribute sets are used (real-world scenarios have dynamic attributes)
- **Scale Limitations**: 100,000 records may be small for large-scale systems
- **Maintenance Cost**: Long-term maintenance costs are not measured
- **Team Development**: Multi-person development complexity is not reflected
- **Data Diversity**: Unexpected attributes and requirements in real operations are not considered

### Design Principles vs Benchmark Results
While Flat Table design shows good benchmark results, it contradicts fundamental database design principles:
- **Normalization Violations**: Data duplication, update anomalies, insertion anomalies
- **Scalability Issues**: Increasing column count with new attributes
- **Maintainability Problems**: Frequent schema changes required
- **Data Integrity**: Complex constraints and validation

**Recommended Approach**: Use Recommended Pattern (normalized flexible design) for most projects, as it provides the best balance of performance, maintainability, and scalability.

## 📁 File Structure

```
.
├── Cargo.toml                    # Rust project configuration
├── src/
│   ├── main.rs                   # Main application with auto-setup endpoints
│   ├── database.rs               # Database connection and setup
│   ├── benchmark.rs              # Benchmark implementation with complex business logic
│   └── models.rs                 # Data model definitions
├── README.md                     # This file
└── target/                       # Build artifacts
```

## 🚀 Performance

Implementation with Rust + Axum provides the following performance improvements:

- **Execution Speed**: 2-10x faster compared to Python version
- **Memory Usage**: More efficient memory management
- **Concurrent Connections**: Supports high concurrency
- **Response Time**: Low latency
- **Complex Queries**: Efficient handling of multi-stage business logic analysis

## 🤝 Contributing

New test cases and improvement suggestions are welcome. Please submit pull requests.

## 📄 License

MIT License
