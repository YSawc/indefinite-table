use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PerformanceTestResult {
    pub flat_table: PatternResult,
    pub eav_pattern: PatternResult,
    pub recommended_pattern: PatternResult,
    pub json_pattern: PatternResult,
    pub partitioned_pattern: PatternResult,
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
pub struct AllBenchmarkResults {
    pub performance: PerformanceTestResult,
    pub summary: BenchmarkSummary,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BenchmarkSummary {
    pub best_performance_pattern: String,
    pub overall_recommendation: String,
    pub performance_ranking: Vec<String>,
}

impl BenchmarkSummary {
    pub fn new(performance: &PerformanceTestResult) -> Self {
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
            ("json_pattern", {
                let simple = performance.json_pattern.simple_search.execution_time_ms;
                let complex = performance.json_pattern.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms);
                let business = performance.json_pattern.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms);
                (simple + complex + business) / 3.0
            }),
            ("partitioned_pattern", {
                let simple = performance.partitioned_pattern.simple_search.execution_time_ms;
                let complex = performance.partitioned_pattern.complex_aggregation.as_ref().map_or(0.0, |r| r.execution_time_ms);
                let business = performance.partitioned_pattern.business_logic_analysis.as_ref().map_or(0.0, |r| r.execution_time_ms);
                (simple + complex + business) / 3.0
            }),
        ];
        performance_scores.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        let performance_ranking: Vec<String> = performance_scores.iter().map(|(name, _)| name.to_string()).collect();

        let best_performance_pattern = performance_ranking[0].clone();

        // Overall recommendation
        let overall_recommendation = if best_performance_pattern == "json_pattern" {
            "We recommend the JSON pattern. It offers excellent flexibility with good performance."
        } else if best_performance_pattern == "recommended_pattern" {
            "We recommend the recommended pattern (normalized flexible design). It has good balance and excels in business logic analysis."
        } else if best_performance_pattern == "partitioned_pattern" {
            "We recommend the partitioned pattern for large-scale data management with good performance."
        } else if best_performance_pattern == "flat_table" {
            "We recommend flat table design. Simple searches are fast, but complex business logic needs attention."
        } else {
            "We recommend EAV pattern. It has good performance balance."
        }.to_string();

        Self {
            best_performance_pattern,
            overall_recommendation,
            performance_ranking,
        }
    }
}
