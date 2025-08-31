use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PerformanceTestResult {
    pub flat_table: PatternResult,
    pub eav_pattern: PatternResult,
    pub recommended_pattern: PatternResult,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PatternResult {
    pub simple_search: TestResult,
    pub complex_aggregation: Option<TestResult>,
    pub business_logic_analysis: Option<TestResult>,
    pub result_count_simple: usize,
    pub result_count_complex: Option<usize>,
    pub result_count_business_logic: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TestResult {
    pub execution_time_ms: f64,
    pub min_time_ms: f64,
    pub max_time_ms: f64,
    pub result_count: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExtensibilityTestResult {
    pub flat_table_ms: f64,
    pub eav_pattern_ms: f64,
    pub recommended_pattern_ms: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MaintainabilityTestResult {
    pub flat_table: QueryComplexity,
    pub eav_pattern: QueryComplexity,
    pub recommended_pattern: QueryComplexity,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QueryComplexity {
    pub simple_query_lines: usize,
    pub complex_query_lines: usize,
    pub join_count: usize,
    // クエリ複雑性テストの詳細メトリクス
    pub business_logic_complexity: Option<BusinessLogicComplexity>,
    pub query_readability_score: Option<f64>,
    pub maintenance_difficulty_score: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BusinessLogicComplexity {
    pub query_lines: usize,
    pub conditions_count: usize,
    pub aggregation_functions: usize,
    pub execution_time_ms: f64,
    pub result_count: usize,
    pub subquery_count: usize,
    pub case_statements: usize,
    pub window_functions: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AllBenchmarkResults {
    pub performance: PerformanceTestResult,
    pub extensibility: ExtensibilityTestResult,
    pub maintainability: MaintainabilityTestResult,
    pub summary: BenchmarkSummary,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BenchmarkSummary {
    pub best_performance_pattern: String,
    pub best_extensibility_pattern: String,
    pub best_maintainability_pattern: String,
    pub overall_recommendation: String,
    pub performance_ranking: Vec<String>,
    pub extensibility_ranking: Vec<String>,
    pub maintainability_ranking: Vec<String>,
}

impl BenchmarkSummary {
    pub fn new(
        performance: &PerformanceTestResult,
        extensibility: &ExtensibilityTestResult,
        maintainability: &MaintainabilityTestResult,
    ) -> Self {
        // Performance ranking (considering business logic complexity)
        let mut performance_scores = vec![
            ("flat_table", {
                let simple = performance.flat_table.simple_search.execution_time_ms;
                let complex = performance.flat_table.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms);
                let business = performance.flat_table.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms);
                (simple + complex + business) / 3.0
            }),
            ("eav_pattern", {
                let simple = performance.eav_pattern.simple_search.execution_time_ms;
                let complex = performance.eav_pattern.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms);
                let business = performance.eav_pattern.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms);
                (simple + complex + business) / 3.0
            }),
            ("recommended_pattern", {
                let simple = performance.recommended_pattern.simple_search.execution_time_ms;
                let complex = performance.recommended_pattern.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms);
                let business = performance.recommended_pattern.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms);
                (simple + complex + business) / 3.0
            }),
        ];
        performance_scores.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        let performance_ranking: Vec<String> = performance_scores.iter().map(|(name, _)| name.to_string()).collect();

        // Extensibility ranking
        let mut extensibility_scores = vec![
            ("flat_table", extensibility.flat_table_ms),
            ("eav_pattern", extensibility.eav_pattern_ms),
            ("recommended_pattern", extensibility.recommended_pattern_ms),
        ];
        extensibility_scores.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        let extensibility_ranking: Vec<String> = extensibility_scores.iter().map(|(name, _)| name.to_string()).collect();

        // Maintainability ranking (lower query complexity is better)
        let mut maintainability_scores = vec![
            ("flat_table", maintainability.flat_table.simple_query_lines as f64),
            ("eav_pattern", maintainability.eav_pattern.simple_query_lines as f64),
            ("recommended_pattern", maintainability.recommended_pattern.simple_query_lines as f64),
        ];
        maintainability_scores.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        let maintainability_ranking: Vec<String> = maintainability_scores.iter().map(|(name, _)| name.to_string()).collect();

        let best_performance_pattern = performance_ranking[0].clone();
        let best_extensibility_pattern = extensibility_ranking[0].clone();
        let best_maintainability_pattern = maintainability_ranking[0].clone();

        // Overall recommendation
        let overall_recommendation = if best_performance_pattern == "recommended_pattern" 
            || best_extensibility_pattern == "recommended_pattern" 
            || best_maintainability_pattern == "recommended_pattern" {
            "We recommend the recommended pattern (normalized flexible design). It has good balance and excels in extensibility and maintainability."
        } else if best_performance_pattern == "flat_table" {
            "We recommend flat table design. Simple searches are fast, but extensibility needs attention."
        } else {
            "We recommend EAV pattern. Extensibility is high, but performance needs attention."
        }.to_string();

        Self {
            best_performance_pattern,
            best_extensibility_pattern,
            best_maintainability_pattern,
            overall_recommendation,
            performance_ranking,
            extensibility_ranking,
            maintainability_ranking,
        }
    }
}
