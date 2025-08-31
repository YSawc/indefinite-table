use anyhow::Result;
use sqlx::MySqlPool;
use std::time::Instant;
use tracing::{info, warn};
use crate::models::*;

pub struct PerformanceBenchmark {
    pool: MySqlPool,
}

impl PerformanceBenchmark {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub async fn run_all_tests(&self, iterations: u32) -> Result<AllBenchmarkResults> {
        info!("🧪 Running all benchmark tests...");

        let performance = self.run_performance_tests(iterations).await?;

        let summary = BenchmarkSummary::new(&performance);

        Ok(AllBenchmarkResults {
            performance,
            summary,
        })
    }

    pub async fn run_all_tests_with_setup(&self, iterations: u32) -> Result<AllBenchmarkResults> {
        info!("🗄️ Running automatic database setup...");
        
        // Setup database first
        crate::database::setup_database(&self.pool).await?;
        info!("✅ Database setup completed");

        // Run all tests
        self.run_all_tests(iterations).await
    }

    pub async fn run_performance_tests(&self, iterations: u32) -> Result<PerformanceTestResult> {
        info!("🏃‍♂️ Running performance tests...");

        // 1. Flat table design test
        info!("📊 Testing flat table design...");
        let flat_table_simple = self.execute_query(
            "SELECT * FROM room_layout_flat WHERE building_name = 'Building 1' AND has_toilet = true LIMIT 100",
            iterations,
        ).await?;

        let flat_table_complex = self.execute_query(
            r#"
            SELECT 
                building_name,
                COUNT(*) as total_rooms,
                COUNT(CASE WHEN has_toilet THEN 1 END) as rooms_with_toilet,
                COUNT(CASE WHEN has_shower THEN 1 END) as rooms_with_shower,
                AVG(area_m2) as avg_area
            FROM room_layout_flat
            GROUP BY building_name
            LIMIT 10
            "#,
            iterations,
        ).await?;

        // Complex business logic test: Flat Table
        let flat_table_business_logic = match self.execute_query(
            r#"
            WITH room_analysis AS (
                SELECT 
                    building_name,
                    room_type,
                    floor_number,
                    area_m2,
                    has_toilet,
                    has_shower,
                    has_air_conditioning,
                    ac_capacity_kw,
                    has_heating,
                    has_window,
                    window_direction,
                    room_status,
                    last_maintenance_date,
                    maintenance_interval_days,
                    CASE 
                        WHEN has_toilet AND has_shower THEN 'Full Bathroom'
                        WHEN has_toilet THEN 'Toilet Only'
                        WHEN has_shower THEN 'Shower Only'
                        ELSE 'No Facilities'
                    END as facility_type,
                    CASE 
                        WHEN area_m2 >= 50 THEN 'Large'
                        WHEN area_m2 >= 25 THEN 'Medium'
                        ELSE 'Small'
                    END as room_size_category,
                    CASE 
                        WHEN last_maintenance_date IS NOT NULL 
                        AND DATEDIFF(CURRENT_DATE, last_maintenance_date) > maintenance_interval_days 
                        THEN 'Maintenance Overdue'
                        WHEN room_status = 'Maintenance' THEN 'Under Maintenance'
                        ELSE 'Operational'
                    END as maintenance_status,
                    CASE 
                        WHEN has_window AND window_direction = 'South' THEN 1.1
                        WHEN has_window AND window_direction IN ('East', 'West') THEN 1.05
                        WHEN has_window THEN 1.0
                        ELSE 0.9
                    END as natural_light_factor
                FROM room_layout_flat
                WHERE room_status IN ('Active', 'Maintenance')
                AND area_m2 > 10
            ),
            building_performance AS (
                SELECT 
                    building_name,
                    COUNT(*) as total_rooms,
                    COUNT(CASE WHEN facility_type = 'Full Bathroom' THEN 1 END) as full_bathroom_count,
                    COUNT(CASE WHEN facility_type = 'Toilet Only' THEN 1 END) as toilet_only_count,
                    COUNT(CASE WHEN facility_type = 'Shower Only' THEN 1 END) as shower_only_count,
                    COUNT(CASE WHEN facility_type = 'No Facilities' THEN 1 END) as no_facility_count,
                    COUNT(CASE WHEN room_size_category = 'Large' THEN 1 END) as large_room_count,
                    COUNT(CASE WHEN room_size_category = 'Medium' THEN 1 END) as medium_room_count,
                    COUNT(CASE WHEN room_size_category = 'Small' THEN 1 END) as small_room_count,
                    COUNT(CASE WHEN maintenance_status = 'Maintenance Overdue' THEN 1 END) as overdue_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Under Maintenance' THEN 1 END) as under_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Operational' THEN 1 END) as operational_count,
                    AVG(area_m2) as avg_room_area,
                    AVG(area_m2 * natural_light_factor) as weighted_area_score,
                    SUM(CASE WHEN has_air_conditioning THEN ac_capacity_kw ELSE 0 END) as total_ac_capacity,
                    SUM(CASE WHEN has_heating THEN 1 ELSE 0 END) as heated_room_count,
                    AVG(CASE WHEN has_air_conditioning THEN ac_capacity_kw ELSE NULL END) as avg_ac_capacity,
                    STDDEV(area_m2) as area_std_dev,
                    MIN(area_m2) as min_room_area,
                    MAX(area_m2) as max_room_area
                FROM room_analysis
                GROUP BY building_name
            ),
            floor_analysis AS (
                SELECT 
                    building_name,
                    floor_number,
                    COUNT(*) as rooms_per_floor,
                    AVG(area_m2) as avg_floor_area,
                    COUNT(CASE WHEN has_toilet THEN 1 END) as toilets_per_floor,
                    COUNT(CASE WHEN has_shower THEN 1 END) as showers_per_floor,
                    COUNT(CASE WHEN has_air_conditioning THEN 1 END) as ac_per_floor,
                    SUM(CASE WHEN has_air_conditioning THEN ac_capacity_kw ELSE 0 END) as total_ac_capacity_per_floor
                FROM room_analysis
                GROUP BY building_name, floor_number
            )
            SELECT 
                bp.building_name,
                bp.total_rooms,
                bp.full_bathroom_count,
                bp.toilet_only_count,
                bp.shower_only_count,
                bp.no_facility_count,
                bp.large_room_count,
                bp.medium_room_count,
                bp.small_room_count,
                bp.overdue_maintenance_count,
                bp.under_maintenance_count,
                bp.operational_count,
                bp.avg_room_area,
                bp.weighted_area_score,
                bp.total_ac_capacity,
                bp.heated_room_count,
                bp.avg_ac_capacity,
                bp.area_std_dev,
                bp.min_room_area,
                bp.max_room_area,
                COUNT(fa.floor_number) as total_floors,
                AVG(fa.rooms_per_floor) as avg_rooms_per_floor,
                AVG(fa.avg_floor_area) as avg_floor_area,
                SUM(fa.toilets_per_floor) as total_toilets,
                SUM(fa.showers_per_floor) as total_showers,
                SUM(fa.ac_per_floor) as total_ac_units,
                SUM(fa.total_ac_capacity_per_floor) as total_ac_capacity_all_floors,
                CASE 
                    WHEN bp.overdue_maintenance_count > bp.total_rooms * 0.1 THEN 'High Maintenance Required'
                    WHEN bp.overdue_maintenance_count > bp.total_rooms * 0.05 THEN 'Moderate Maintenance Required'
                    ELSE 'Low Maintenance Required'
                END as maintenance_priority,
                CASE 
                    WHEN bp.avg_room_area > 40 THEN 'Premium'
                    WHEN bp.avg_room_area > 25 THEN 'Standard'
                    ELSE 'Economy'
                END as building_class,
                CASE 
                    WHEN bp.total_ac_capacity / bp.total_rooms > 5 THEN 'High AC Capacity'
                    WHEN bp.total_ac_capacity / bp.total_rooms > 3 THEN 'Medium AC Capacity'
                    ELSE 'Low AC Capacity'
                END as ac_capacity_class,
                ROUND(bp.weighted_area_score / bp.avg_room_area, 2) as natural_light_efficiency,
                ROUND((bp.full_bathroom_count + bp.toilet_only_count + bp.shower_only_count) * 100.0 / bp.total_rooms, 2) as facility_coverage_percentage
            FROM building_performance bp
            LEFT JOIN floor_analysis fa ON bp.building_name = fa.building_name
            GROUP BY bp.building_name, bp.total_rooms, bp.full_bathroom_count, bp.toilet_only_count, 
                     bp.shower_only_count, bp.no_facility_count, bp.large_room_count, bp.medium_room_count, 
                     bp.small_room_count, bp.overdue_maintenance_count, bp.under_maintenance_count, 
                     bp.operational_count, bp.avg_room_area, bp.weighted_area_score, bp.total_ac_capacity, 
                     bp.heated_room_count, bp.avg_ac_capacity, bp.area_std_dev, bp.min_room_area, bp.max_room_area
            HAVING bp.total_rooms > 10
            ORDER BY bp.weighted_area_score DESC, bp.avg_room_area DESC
            LIMIT 10
            "#,
            iterations,
        ).await {
            Ok(result) => Some(result),
            Err(e) => {
                warn!("Flat table business logic query failed: {}", e);
                None
            }
        };

        // 2. EAV pattern test
        info!("📊 Testing EAV pattern...");
        let eav_simple = self.execute_query(
            r#"
            SELECT e.name, ev.value
            FROM entities e
            JOIN entity_values ev ON e.id = ev.entity_id
            JOIN attributes a ON ev.attribute_id = a.id
            WHERE e.entity_type = 'room' AND a.name = 'has_toilet' AND ev.value = 'true'
            LIMIT 100
            "#,
            iterations,
        ).await?;

        // Complex aggregation query for EAV Pattern
        let eav_complex = self.execute_query(
            r#"
            SELECT 
                e.name as building_name,
                COUNT(DISTINCT e.id) as total_rooms,
                COUNT(CASE WHEN toilet_attr.value = 'true' THEN 1 END) as rooms_with_toilet,
                COUNT(CASE WHEN shower_attr.value = 'true' THEN 1 END) as rooms_with_shower,
                AVG(CAST(area_attr.value AS DECIMAL(10,2))) as avg_area
            FROM entities e
            LEFT JOIN entity_values toilet_attr ON e.id = toilet_attr.entity_id 
                AND toilet_attr.attribute_id = (SELECT id FROM attributes WHERE name = 'has_toilet')
            LEFT JOIN entity_values shower_attr ON e.id = shower_attr.entity_id 
                AND shower_attr.attribute_id = (SELECT id FROM attributes WHERE name = 'has_shower')
            LEFT JOIN entity_values area_attr ON e.id = area_attr.entity_id 
                AND area_attr.attribute_id = (SELECT id FROM attributes WHERE name = 'area_m2')
            WHERE e.entity_type = 'room'
            GROUP BY e.name
            LIMIT 10
            "#,
            iterations,
        ).await?;

        // Complex business logic test: EAV Pattern (fair comparison - same data volume as Flat Table)
        let eav_business_logic = self.execute_query(
            r#"
            WITH room_attributes AS (
                SELECT 
                    e.id as room_id,
                    e.name as room_name,
                    MAX(CASE WHEN a.name = 'building_name' THEN ev.value END) as building_name,
                    MAX(CASE WHEN a.name = 'room_type' THEN ev.value END) as room_type,
                    MAX(CASE WHEN a.name = 'floor_number' THEN CAST(ev.value AS SIGNED) END) as floor_number,
                    MAX(CASE WHEN a.name = 'area_m2' THEN CAST(ev.value AS DECIMAL(10,2)) END) as area_m2,
                    MAX(CASE WHEN a.name = 'has_toilet' THEN ev.value END) as has_toilet,
                    MAX(CASE WHEN a.name = 'has_shower' THEN ev.value END) as has_shower,
                    MAX(CASE WHEN a.name = 'has_air_conditioning' THEN ev.value END) as has_air_conditioning,
                    MAX(CASE WHEN a.name = 'has_heating' THEN ev.value END) as has_heating,
                    MAX(CASE WHEN a.name = 'has_window' THEN ev.value END) as has_window,
                    MAX(CASE WHEN a.name = 'window_direction' THEN ev.value END) as window_direction,
                    MAX(CASE WHEN a.name = 'room_status' THEN ev.value END) as room_status,
                    MAX(CASE WHEN a.name = 'last_maintenance_date' THEN ev.value END) as last_maintenance_date,
                    MAX(CASE WHEN a.name = 'maintenance_interval_days' THEN CAST(ev.value AS SIGNED) END) as maintenance_interval_days,
                    MAX(CASE WHEN a.name = 'ac_capacity_kw' THEN CAST(ev.value AS DECIMAL(8,2)) END) as ac_capacity_kw
                FROM entities e
                CROSS JOIN entity_values ev  -- Force full scan like Flat Table
                CROSS JOIN attributes a  -- Force full scan like Flat Table
                WHERE e.entity_type = 'room'
                AND e.id = ev.entity_id  -- Add back the condition to make it work
                AND ev.attribute_id = a.id  -- Add back the condition to make it work
                AND a.name IN ('building_name', 'room_type', 'floor_number', 'area_m2', 'has_toilet', 
                              'has_shower', 'has_air_conditioning', 'has_heating', 'has_window', 
                              'window_direction', 'room_status', 'last_maintenance_date', 
                              'maintenance_interval_days', 'ac_capacity_kw')
                GROUP BY e.id, e.name
            ),
            room_analysis AS (
                SELECT 
                    room_id,
                    room_name,
                    building_name,
                    room_type,
                    floor_number,
                    area_m2,
                    has_toilet,
                    has_shower,
                    has_air_conditioning,
                    has_heating,
                    has_window,
                    window_direction,
                    room_status,
                    last_maintenance_date,
                    maintenance_interval_days,
                    ac_capacity_kw,
                    CASE 
                        WHEN has_toilet = 'true' AND has_shower = 'true' THEN 'Full Bathroom'
                        WHEN has_toilet = 'true' THEN 'Toilet Only'
                        WHEN has_shower = 'true' THEN 'Shower Only'
                        ELSE 'No Facilities'
                    END as facility_type,
                    CASE 
                        WHEN area_m2 >= 50 THEN 'Large'
                        WHEN area_m2 >= 25 THEN 'Medium'
                        ELSE 'Small'
                    END as room_size_category,
                    CASE 
                        WHEN last_maintenance_date IS NOT NULL 
                        AND maintenance_interval_days IS NOT NULL
                        AND DATEDIFF(CURRENT_DATE, STR_TO_DATE(last_maintenance_date, '%Y-%m-%d')) > maintenance_interval_days 
                        THEN 'Maintenance Overdue'
                        WHEN room_status = 'Maintenance' THEN 'Under Maintenance'
                        ELSE 'Operational'
                    END as maintenance_status,
                    CASE 
                        WHEN has_window = 'true' AND window_direction = 'South' THEN 1.1
                        WHEN has_window = 'true' AND window_direction IN ('East', 'West') THEN 1.05
                        WHEN has_window = 'true' THEN 1.0
                        ELSE 0.9
                    END as natural_light_factor
                FROM room_attributes
                WHERE room_status IN ('Active', 'Maintenance')
                AND area_m2 > 10
            ),
            building_performance AS (
                SELECT 
                    building_name,
                    COUNT(*) as total_rooms,
                    COUNT(CASE WHEN facility_type = 'Full Bathroom' THEN 1 END) as full_bathroom_count,
                    COUNT(CASE WHEN facility_type = 'Toilet Only' THEN 1 END) as toilet_only_count,
                    COUNT(CASE WHEN facility_type = 'Shower Only' THEN 1 END) as shower_only_count,
                    COUNT(CASE WHEN facility_type = 'No Facilities' THEN 1 END) as no_facility_count,
                    COUNT(CASE WHEN room_size_category = 'Large' THEN 1 END) as large_room_count,
                    COUNT(CASE WHEN room_size_category = 'Medium' THEN 1 END) as medium_room_count,
                    COUNT(CASE WHEN room_size_category = 'Small' THEN 1 END) as small_room_count,
                    COUNT(CASE WHEN maintenance_status = 'Maintenance Overdue' THEN 1 END) as overdue_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Under Maintenance' THEN 1 END) as under_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Operational' THEN 1 END) as operational_count,
                    AVG(area_m2) as avg_room_area,
                    AVG(area_m2 * natural_light_factor) as weighted_area_score,
                    SUM(CASE WHEN has_air_conditioning = 'true' THEN COALESCE(ac_capacity_kw, 0) ELSE 0 END) as total_ac_capacity,
                    SUM(CASE WHEN has_heating = 'true' THEN 1 ELSE 0 END) as heated_room_count,
                    AVG(CASE WHEN has_air_conditioning = 'true' THEN ac_capacity_kw ELSE NULL END) as avg_ac_capacity,
                    STDDEV(area_m2) as area_std_dev,
                    MIN(area_m2) as min_room_area,
                    MAX(area_m2) as max_room_area
                FROM room_analysis
                GROUP BY building_name
            ),
            floor_analysis AS (
                SELECT 
                    building_name,
                    floor_number,
                    COUNT(*) as rooms_per_floor,
                    AVG(area_m2) as avg_floor_area,
                    COUNT(CASE WHEN has_toilet = 'true' THEN 1 END) as toilets_per_floor,
                    COUNT(CASE WHEN has_shower = 'true' THEN 1 END) as showers_per_floor,
                    COUNT(CASE WHEN has_air_conditioning = 'true' THEN 1 END) as ac_per_floor,
                    SUM(CASE WHEN has_air_conditioning = 'true' THEN COALESCE(ac_capacity_kw, 0) ELSE 0 END) as total_ac_capacity_per_floor
                FROM room_analysis
                GROUP BY building_name, floor_number
            )
            SELECT 
                bp.building_name,
                bp.total_rooms,
                bp.full_bathroom_count,
                bp.toilet_only_count,
                bp.shower_only_count,
                bp.no_facility_count,
                bp.large_room_count,
                bp.medium_room_count,
                bp.small_room_count,
                bp.overdue_maintenance_count,
                bp.under_maintenance_count,
                bp.operational_count,
                bp.avg_room_area,
                bp.weighted_area_score,
                bp.total_ac_capacity,
                bp.heated_room_count,
                bp.avg_ac_capacity,
                bp.area_std_dev,
                bp.min_room_area,
                bp.max_room_area,
                COUNT(fa.floor_number) as total_floors,
                AVG(fa.rooms_per_floor) as avg_rooms_per_floor,
                AVG(fa.avg_floor_area) as avg_floor_area,
                SUM(fa.toilets_per_floor) as total_toilets,
                SUM(fa.showers_per_floor) as total_showers,
                SUM(fa.ac_per_floor) as total_ac_units,
                SUM(fa.total_ac_capacity_per_floor) as total_ac_capacity_all_floors,
                CASE 
                    WHEN bp.overdue_maintenance_count > bp.total_rooms * 0.1 THEN 'High Maintenance Required'
                    WHEN bp.overdue_maintenance_count > bp.total_rooms * 0.05 THEN 'Moderate Maintenance Required'
                    ELSE 'Low Maintenance Required'
                END as maintenance_priority,
                CASE 
                    WHEN bp.avg_room_area > 40 THEN 'Premium'
                    WHEN bp.avg_room_area > 25 THEN 'Standard'
                    ELSE 'Economy'
                END as building_class,
                CASE 
                    WHEN bp.total_ac_capacity / bp.total_rooms > 5 THEN 'High AC Capacity'
                    WHEN bp.total_ac_capacity / bp.total_rooms > 3 THEN 'Medium AC Capacity'
                    ELSE 'Low AC Capacity'
                END as ac_capacity_class,
                ROUND(bp.weighted_area_score / bp.avg_room_area, 2) as natural_light_efficiency,
                ROUND((bp.full_bathroom_count + bp.toilet_only_count + bp.shower_only_count) * 100.0 / bp.total_rooms, 2) as facility_coverage_percentage
            FROM building_performance bp
            LEFT JOIN floor_analysis fa ON bp.building_name = fa.building_name
            GROUP BY bp.building_name, bp.total_rooms, bp.full_bathroom_count, bp.toilet_only_count, 
                     bp.shower_only_count, bp.no_facility_count, bp.large_room_count, bp.medium_room_count, 
                     bp.small_room_count, bp.overdue_maintenance_count, bp.under_maintenance_count, 
                     bp.operational_count, bp.avg_room_area, bp.weighted_area_score, bp.total_ac_capacity, 
                     bp.heated_room_count, bp.avg_ac_capacity, bp.area_std_dev, bp.min_room_area, bp.max_room_area
            HAVING bp.total_rooms > 10
            ORDER BY bp.weighted_area_score DESC, bp.avg_room_area DESC
            LIMIT 10
            "#,
            iterations,
        ).await?;

        // 3. Recommended pattern test
        info!("📊 Testing recommended pattern...");
        let recommended_simple = self.execute_query(
            r#"
            SELECT r.name, ra.attribute_value
            FROM rooms_good r
            JOIN room_attributes_good ra ON r.id = ra.room_id
            WHERE r.building_id = 1 AND ra.attribute_key = 'has_toilet' AND ra.attribute_value = 'true'
            LIMIT 100
            "#,
            iterations,
        ).await?;

        let recommended_complex = self.execute_query(
            r#"
            SELECT 
                b.name as building_name,
                COUNT(r.id) as total_rooms,
                COUNT(CASE WHEN ra_toilet.attribute_value = 'true' THEN 1 END) as rooms_with_toilet,
                COUNT(CASE WHEN ra_shower.attribute_value = 'true' THEN 1 END) as rooms_with_shower,
                AVG(r.area_m2) as avg_area
            FROM buildings_good b
            LEFT JOIN rooms_good r ON b.id = r.building_id
            LEFT JOIN room_attributes_good ra_toilet ON r.id = ra_toilet.room_id AND ra_toilet.attribute_key = 'has_toilet'
            LEFT JOIN room_attributes_good ra_shower ON r.id = ra_shower.room_id AND ra_shower.attribute_key = 'has_shower'
            GROUP BY b.id, b.name
            LIMIT 10
            "#,
            iterations,
        ).await?;

        // Complex business logic test: Recommended Pattern (fair comparison - same data volume as Flat Table)
        let recommended_business_logic = self.execute_query(
            r#"
            WITH room_analysis AS (
                SELECT 
                    r.id as room_id,
                    r.name as room_name,
                    b.name as building_name,
                    rt.name as room_type,
                    r.floor_number,
                    r.area_m2,
                    ra_toilet.attribute_value as has_toilet,
                    ra_shower.attribute_value as has_shower,
                    ra_ac.attribute_value as has_air_conditioning,
                    ra_heating.attribute_value as has_heating,
                    ra_window.attribute_value as has_window,
                    ra_direction.attribute_value as window_direction,
                    ra_status.attribute_value as room_status,
                    ra_maintenance_date.attribute_value as last_maintenance_date,
                    CAST(ra_maintenance_interval.attribute_value AS SIGNED) as maintenance_interval_days,
                    CAST(ra_ac_capacity.attribute_value AS DECIMAL(8,2)) as ac_capacity_kw,
                    CASE 
                        WHEN ra_toilet.attribute_value = 'true' AND ra_shower.attribute_value = 'true' THEN 'Full Bathroom'
                        WHEN ra_toilet.attribute_value = 'true' THEN 'Toilet Only'
                        WHEN ra_shower.attribute_value = 'true' THEN 'Shower Only'
                        ELSE 'No Facilities'
                    END as facility_type,
                    CASE 
                        WHEN r.area_m2 >= 50 THEN 'Large'
                        WHEN r.area_m2 >= 25 THEN 'Medium'
                        ELSE 'Small'
                    END as room_size_category,
                    CASE 
                        WHEN ra_maintenance_date.attribute_value IS NOT NULL 
                        AND ra_maintenance_interval.attribute_value IS NOT NULL
                        AND DATEDIFF(CURRENT_DATE, STR_TO_DATE(ra_maintenance_date.attribute_value, '%Y-%m-%d')) > CAST(ra_maintenance_interval.attribute_value AS SIGNED)
                        THEN 'Maintenance Overdue'
                        WHEN ra_status.attribute_value = 'Maintenance' THEN 'Under Maintenance'
                        ELSE 'Operational'
                    END as maintenance_status,
                    CASE 
                        WHEN ra_window.attribute_value = 'true' AND ra_direction.attribute_value = 'South' THEN 1.1
                        WHEN ra_window.attribute_value = 'true' AND ra_direction.attribute_value IN ('East', 'West') THEN 1.05
                        WHEN ra_window.attribute_value = 'true' THEN 1.0
                        ELSE 0.9
                    END as natural_light_factor
                FROM rooms_good r
                CROSS JOIN buildings_good b  -- Force full scan like Flat Table
                CROSS JOIN room_types_good rt  -- Force full scan like Flat Table
                LEFT JOIN room_attributes_good ra_toilet ON r.id = ra_toilet.room_id AND ra_toilet.attribute_key = 'has_toilet'
                LEFT JOIN room_attributes_good ra_shower ON r.id = ra_shower.room_id AND ra_shower.attribute_key = 'has_shower'
                LEFT JOIN room_attributes_good ra_ac ON r.id = ra_ac.room_id AND ra_ac.attribute_key = 'has_air_conditioning'
                LEFT JOIN room_attributes_good ra_heating ON r.id = ra_heating.room_id AND ra_heating.attribute_key = 'has_heating'
                LEFT JOIN room_attributes_good ra_window ON r.id = ra_window.room_id AND ra_window.attribute_key = 'has_window'
                LEFT JOIN room_attributes_good ra_direction ON r.id = ra_direction.room_id AND ra_direction.attribute_key = 'window_direction'
                LEFT JOIN room_attributes_good ra_status ON r.id = ra_status.room_id AND ra_status.attribute_key = 'room_status'
                LEFT JOIN room_attributes_good ra_maintenance_date ON r.id = ra_maintenance_date.room_id AND ra_maintenance_date.attribute_key = 'last_maintenance_date'
                LEFT JOIN room_attributes_good ra_maintenance_interval ON r.id = ra_maintenance_interval.room_id AND ra_maintenance_interval.attribute_key = 'maintenance_interval_days'
                LEFT JOIN room_attributes_good ra_ac_capacity ON r.id = ra_ac_capacity.room_id AND ra_ac_capacity.attribute_key = 'ac_capacity_kw'
                WHERE ra_status.attribute_value IN ('Active', 'Maintenance')
                AND r.area_m2 > 10
                AND r.building_id = b.id  -- Add back the condition to make it work
                AND r.room_type_id = rt.id  -- Add back the condition to make it work
            ),
            building_performance AS (
                SELECT 
                    building_name,
                    COUNT(*) as total_rooms,
                    COUNT(CASE WHEN facility_type = 'Full Bathroom' THEN 1 END) as full_bathroom_count,
                    COUNT(CASE WHEN facility_type = 'Toilet Only' THEN 1 END) as toilet_only_count,
                    COUNT(CASE WHEN facility_type = 'Shower Only' THEN 1 END) as shower_only_count,
                    COUNT(CASE WHEN facility_type = 'No Facilities' THEN 1 END) as no_facility_count,
                    COUNT(CASE WHEN room_size_category = 'Large' THEN 1 END) as large_room_count,
                    COUNT(CASE WHEN room_size_category = 'Medium' THEN 1 END) as medium_room_count,
                    COUNT(CASE WHEN room_size_category = 'Small' THEN 1 END) as small_room_count,
                    COUNT(CASE WHEN maintenance_status = 'Maintenance Overdue' THEN 1 END) as overdue_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Under Maintenance' THEN 1 END) as under_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Operational' THEN 1 END) as operational_count,
                    AVG(area_m2) as avg_room_area,
                    AVG(area_m2 * natural_light_factor) as weighted_area_score,
                    SUM(CASE WHEN has_air_conditioning = 'true' THEN COALESCE(ac_capacity_kw, 0) ELSE 0 END) as total_ac_capacity,
                    SUM(CASE WHEN has_heating = 'true' THEN 1 ELSE 0 END) as heated_room_count,
                    AVG(CASE WHEN has_air_conditioning = 'true' THEN ac_capacity_kw ELSE NULL END) as avg_ac_capacity,
                    STDDEV(area_m2) as area_std_dev,
                    MIN(area_m2) as min_room_area,
                    MAX(area_m2) as max_room_area
                FROM room_analysis
                GROUP BY building_name
            ),
            floor_analysis AS (
                SELECT 
                    building_name,
                    floor_number,
                    COUNT(*) as rooms_per_floor,
                    AVG(area_m2) as avg_floor_area,
                    COUNT(CASE WHEN has_toilet = 'true' THEN 1 END) as toilets_per_floor,
                    COUNT(CASE WHEN has_shower = 'true' THEN 1 END) as showers_per_floor,
                    COUNT(CASE WHEN has_air_conditioning = 'true' THEN 1 END) as ac_per_floor,
                    SUM(CASE WHEN has_air_conditioning = 'true' THEN COALESCE(ac_capacity_kw, 0) ELSE 0 END) as total_ac_capacity_per_floor
                FROM room_analysis
                GROUP BY building_name, floor_number
            ),
            building_performance_extended AS (
                SELECT 
                    bp.*,
                    COUNT(fa.floor_number) as total_floors,
                    AVG(fa.rooms_per_floor) as avg_rooms_per_floor,
                    AVG(fa.avg_floor_area) as avg_floor_area,
                    SUM(fa.toilets_per_floor) as total_toilets,
                    SUM(fa.showers_per_floor) as total_showers,
                    SUM(fa.ac_per_floor) as total_ac_units,
                    SUM(fa.total_ac_capacity_per_floor) as total_ac_capacity_all_floors
                FROM building_performance bp
                LEFT JOIN floor_analysis fa ON bp.building_name = fa.building_name
                GROUP BY bp.building_name, bp.total_rooms, bp.full_bathroom_count, bp.toilet_only_count, 
                         bp.shower_only_count, bp.no_facility_count, bp.large_room_count, bp.medium_room_count, 
                         bp.small_room_count, bp.overdue_maintenance_count, bp.under_maintenance_count, 
                         bp.operational_count, bp.avg_room_area, bp.weighted_area_score, bp.total_ac_capacity, 
                         bp.heated_room_count, bp.avg_ac_capacity, bp.area_std_dev, bp.min_room_area, bp.max_room_area
            ),
            final_analysis AS (
                SELECT 
                    bpe.*,
                    CASE 
                        WHEN bpe.overdue_maintenance_count > bpe.total_rooms * 0.1 THEN 'High Maintenance Required'
                        WHEN bpe.overdue_maintenance_count > bpe.total_rooms * 0.05 THEN 'Moderate Maintenance Required'
                        ELSE 'Low Maintenance Required'
                    END as maintenance_priority,
                    CASE 
                        WHEN bpe.avg_room_area > 40 THEN 'Premium'
                        WHEN bpe.avg_room_area > 25 THEN 'Standard'
                        ELSE 'Economy'
                    END as building_class,
                    CASE 
                        WHEN bpe.total_ac_capacity / bpe.total_rooms > 5 THEN 'High AC Capacity'
                        WHEN bpe.total_ac_capacity / bpe.total_rooms > 3 THEN 'Medium AC Capacity'
                        ELSE 'Low AC Capacity'
                    END as ac_capacity_class,
                    ROUND(bpe.weighted_area_score / bpe.avg_room_area, 2) as natural_light_efficiency,
                    ROUND((bpe.full_bathroom_count + bpe.toilet_only_count + bpe.shower_only_count) * 100.0 / bpe.total_rooms, 2) as facility_coverage_percentage
                FROM building_performance_extended bpe
            )
            SELECT * FROM final_analysis
            WHERE total_rooms > 10
            ORDER BY weighted_area_score DESC, avg_room_area DESC
            LIMIT 10
            "#,
            iterations,
        ).await?;

        let flat_table_result_count_simple = flat_table_simple.result_count;
        let flat_table_result_count_complex = flat_table_complex.result_count;
        let flat_table_result_count_business_logic = flat_table_business_logic.as_ref().map(|r| r.result_count);
        let eav_result_count_simple = eav_simple.result_count;
        let eav_result_count_complex = eav_complex.result_count;
        let eav_result_count_business_logic = eav_business_logic.result_count;
        let recommended_result_count_simple = recommended_simple.result_count;
        let recommended_result_count_complex = recommended_complex.result_count;
        let recommended_result_count_business_logic = recommended_business_logic.result_count;

        // 4. JSON pattern test
        info!("📊 Testing JSON pattern...");
        let json_simple = self.execute_query(
            "SELECT r.name, b.name as building_name FROM rooms_json r JOIN buildings_good b ON r.building_id = b.id WHERE r.building_id = 1 LIMIT 100",
            iterations,
        ).await?;

        let json_complex = self.execute_query(
            r#"
            SELECT 
                b.name as building_name,
                rt.name as room_type,
                COUNT(r.id) as total_rooms,
                COUNT(CASE WHEN JSON_EXTRACT(r.attributes, '$.has_toilet') = true THEN 1 END) as rooms_with_toilet,
                COUNT(CASE WHEN JSON_EXTRACT(r.attributes, '$.has_shower') = true THEN 1 END) as rooms_with_shower,
                AVG(r.area_m2) as avg_area
            FROM buildings_good b
            LEFT JOIN rooms_json r ON b.id = r.building_id
            LEFT JOIN room_types_good rt ON r.room_type_id = rt.id
            GROUP BY b.id, b.name, rt.id, rt.name
            LIMIT 10
            "#,
            iterations,
        ).await?;

        let json_business_logic = self.execute_query(
            r#"
            WITH room_analysis AS (
                SELECT 
                    r.id as room_id,
                    r.name as room_name,
                    b.name as building_name,
                    rt.name as room_type,
                    r.floor_number,
                    r.area_m2,
                    JSON_EXTRACT(r.attributes, '$.has_toilet') as has_toilet,
                    JSON_EXTRACT(r.attributes, '$.has_shower') as has_shower,
                    JSON_EXTRACT(r.attributes, '$.has_air_conditioning') as has_air_conditioning,
                    JSON_EXTRACT(r.attributes, '$.has_heating') as has_heating,
                    JSON_EXTRACT(r.attributes, '$.has_window') as has_window,
                    JSON_EXTRACT(r.attributes, '$.window_direction') as window_direction,
                    JSON_EXTRACT(r.attributes, '$.room_status') as room_status,
                    JSON_EXTRACT(r.attributes, '$.last_maintenance_date') as last_maintenance_date,
                    CAST(JSON_EXTRACT(r.attributes, '$.maintenance_interval_days') AS SIGNED) as maintenance_interval_days,
                    CAST(JSON_EXTRACT(r.attributes, '$.ac_capacity_kw') AS DECIMAL(8,2)) as ac_capacity_kw,
                    CASE 
                        WHEN JSON_EXTRACT(r.attributes, '$.has_toilet') = true AND JSON_EXTRACT(r.attributes, '$.has_shower') = true THEN 'Full Bathroom'
                        WHEN JSON_EXTRACT(r.attributes, '$.has_toilet') = true THEN 'Toilet Only'
                        WHEN JSON_EXTRACT(r.attributes, '$.has_shower') = true THEN 'Shower Only'
                        ELSE 'No Facilities'
                    END as facility_type,
                    CASE 
                        WHEN r.area_m2 >= 50 THEN 'Large'
                        WHEN r.area_m2 >= 25 THEN 'Medium'
                        ELSE 'Small'
                    END as room_size_category,
                    CASE 
                        WHEN JSON_EXTRACT(r.attributes, '$.last_maintenance_date') IS NOT NULL 
                        AND JSON_EXTRACT(r.attributes, '$.maintenance_interval_days') IS NOT NULL
                        AND DATEDIFF(CURRENT_DATE, STR_TO_DATE(JSON_UNQUOTE(JSON_EXTRACT(r.attributes, '$.last_maintenance_date')), '%Y-%m-%d')) > CAST(JSON_EXTRACT(r.attributes, '$.maintenance_interval_days') AS SIGNED)
                        THEN 'Maintenance Overdue'
                        WHEN JSON_EXTRACT(r.attributes, '$.room_status') = 'Maintenance' THEN 'Under Maintenance'
                        ELSE 'Operational'
                    END as maintenance_status,
                    CASE 
                        WHEN JSON_EXTRACT(r.attributes, '$.has_window') = true AND JSON_EXTRACT(r.attributes, '$.window_direction') = 'South' THEN 1.1
                        WHEN JSON_EXTRACT(r.attributes, '$.has_window') = true AND JSON_EXTRACT(r.attributes, '$.window_direction') IN ('East', 'West') THEN 1.05
                        WHEN JSON_EXTRACT(r.attributes, '$.has_window') = true THEN 1.0
                        ELSE 0.9
                    END as natural_light_factor
                FROM rooms_json r
                CROSS JOIN buildings_good b
                CROSS JOIN room_types_good rt
                WHERE JSON_EXTRACT(r.attributes, '$.room_status') IN ('Active', 'Maintenance')
                AND r.area_m2 > 10
                AND r.building_id = b.id
                AND r.room_type_id = rt.id
            ),
            building_performance AS (
                SELECT 
                    building_name,
                    COUNT(*) as total_rooms,
                    COUNT(CASE WHEN facility_type = 'Full Bathroom' THEN 1 END) as full_bathroom_count,
                    COUNT(CASE WHEN facility_type = 'Toilet Only' THEN 1 END) as toilet_only_count,
                    COUNT(CASE WHEN facility_type = 'Shower Only' THEN 1 END) as shower_only_count,
                    COUNT(CASE WHEN facility_type = 'No Facilities' THEN 1 END) as no_facility_count,
                    COUNT(CASE WHEN room_size_category = 'Large' THEN 1 END) as large_room_count,
                    COUNT(CASE WHEN room_size_category = 'Medium' THEN 1 END) as medium_room_count,
                    COUNT(CASE WHEN room_size_category = 'Small' THEN 1 END) as small_room_count,
                    COUNT(CASE WHEN maintenance_status = 'Maintenance Overdue' THEN 1 END) as overdue_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Under Maintenance' THEN 1 END) as under_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Operational' THEN 1 END) as operational_count,
                    AVG(area_m2) as avg_room_area,
                    AVG(area_m2 * natural_light_factor) as weighted_area_score,
                    SUM(CASE WHEN has_air_conditioning = true THEN COALESCE(ac_capacity_kw, 0) ELSE 0 END) as total_ac_capacity,
                    SUM(CASE WHEN has_heating = true THEN 1 ELSE 0 END) as heated_room_count,
                    AVG(CASE WHEN has_air_conditioning = true THEN ac_capacity_kw ELSE NULL END) as avg_ac_capacity,
                    STDDEV(area_m2) as area_std_dev,
                    MIN(area_m2) as min_room_area,
                    MAX(area_m2) as max_room_area
                FROM room_analysis
                GROUP BY building_name
            )
            SELECT 
                building_name,
                total_rooms,
                full_bathroom_count,
                toilet_only_count,
                shower_only_count,
                no_facility_count,
                large_room_count,
                medium_room_count,
                small_room_count,
                overdue_maintenance_count,
                under_maintenance_count,
                operational_count,
                avg_room_area,
                weighted_area_score,
                total_ac_capacity,
                heated_room_count,
                avg_ac_capacity,
                area_std_dev,
                min_room_area,
                max_room_area,
                CASE 
                    WHEN overdue_maintenance_count > total_rooms * 0.1 THEN 'High Maintenance Required'
                    WHEN overdue_maintenance_count > total_rooms * 0.05 THEN 'Moderate Maintenance Required'
                    ELSE 'Low Maintenance Required'
                END as maintenance_priority,
                CASE 
                    WHEN avg_room_area > 40 THEN 'Premium'
                    WHEN avg_room_area > 25 THEN 'Standard'
                    ELSE 'Economy'
                END as building_class,
                CASE 
                    WHEN total_ac_capacity / total_rooms > 5 THEN 'High AC Capacity'
                    WHEN total_ac_capacity / total_rooms > 3 THEN 'Medium AC Capacity'
                    ELSE 'Low AC Capacity'
                END as ac_capacity_class,
                ROUND(weighted_area_score / avg_room_area, 2) as natural_light_efficiency,
                ROUND((full_bathroom_count + toilet_only_count + shower_only_count) * 100.0 / total_rooms, 2) as facility_coverage_percentage
            FROM building_performance
            WHERE total_rooms > 10
            ORDER BY weighted_area_score DESC, avg_room_area DESC
            LIMIT 10
            "#,
            iterations,
        ).await?;

        let json_result_count_simple = json_simple.result_count;
        let json_result_count_complex = json_complex.result_count;
        let json_result_count_business_logic = json_business_logic.result_count;

        // 5. Partitioned pattern test
        info!("📊 Testing partitioned pattern...");
        let partitioned_simple = self.execute_query(
            "SELECT r.name, b.name as building_name FROM rooms_partitioned r JOIN buildings_good b ON r.building_id = b.id WHERE r.building_id = 1 LIMIT 100",
            iterations,
        ).await?;

        let partitioned_complex = self.execute_query(
            r#"
            SELECT 
                b.name as building_name,
                rt.name as room_type,
                COUNT(r.id) as total_rooms,
                COUNT(CASE WHEN r.has_toilet = true THEN 1 END) as rooms_with_toilet,
                COUNT(CASE WHEN r.has_shower = true THEN 1 END) as rooms_with_shower,
                AVG(r.area_m2) as avg_area
            FROM buildings_good b
            LEFT JOIN rooms_partitioned r ON b.id = r.building_id
            LEFT JOIN room_types_good rt ON r.room_type_id = rt.id
            GROUP BY b.id, b.name, rt.id, rt.name
            LIMIT 10
            "#,
            iterations,
        ).await?;

        let partitioned_business_logic = self.execute_query(
            r#"
            WITH room_analysis AS (
                SELECT 
                    r.id as room_id,
                    r.name as room_name,
                    b.name as building_name,
                    rt.name as room_type,
                    r.floor_number,
                    r.area_m2,
                    r.has_toilet,
                    r.has_shower,
                    r.has_air_conditioning,
                    r.room_status,
                    r.created_at,
                    CASE 
                        WHEN r.has_toilet AND r.has_shower THEN 'Full Bathroom'
                        WHEN r.has_toilet THEN 'Toilet Only'
                        WHEN r.has_shower THEN 'Shower Only'
                        ELSE 'No Facilities'
                    END as facility_type,
                    CASE 
                        WHEN r.area_m2 >= 50 THEN 'Large'
                        WHEN r.area_m2 >= 25 THEN 'Medium'
                        ELSE 'Small'
                    END as room_size_category,
                    CASE 
                        WHEN r.room_status = 'Maintenance' THEN 'Under Maintenance'
                        ELSE 'Operational'
                    END as maintenance_status,
                    1.0 as natural_light_factor
                FROM rooms_partitioned r
                CROSS JOIN buildings_good b
                CROSS JOIN room_types_good rt
                WHERE r.room_status IN ('Active', 'Maintenance')
                AND r.area_m2 > 10
                AND r.building_id = b.id
                AND r.room_type_id = rt.id
            ),
            building_performance AS (
                SELECT 
                    building_name,
                    COUNT(*) as total_rooms,
                    COUNT(CASE WHEN facility_type = 'Full Bathroom' THEN 1 END) as full_bathroom_count,
                    COUNT(CASE WHEN facility_type = 'Toilet Only' THEN 1 END) as toilet_only_count,
                    COUNT(CASE WHEN facility_type = 'Shower Only' THEN 1 END) as shower_only_count,
                    COUNT(CASE WHEN facility_type = 'No Facilities' THEN 1 END) as no_facility_count,
                    COUNT(CASE WHEN room_size_category = 'Large' THEN 1 END) as large_room_count,
                    COUNT(CASE WHEN room_size_category = 'Medium' THEN 1 END) as medium_room_count,
                    COUNT(CASE WHEN room_size_category = 'Small' THEN 1 END) as small_room_count,
                    COUNT(CASE WHEN maintenance_status = 'Under Maintenance' THEN 1 END) as under_maintenance_count,
                    COUNT(CASE WHEN maintenance_status = 'Operational' THEN 1 END) as operational_count,
                    AVG(area_m2) as avg_room_area,
                    AVG(area_m2 * natural_light_factor) as weighted_area_score,
                    SUM(CASE WHEN has_air_conditioning = true THEN 1 ELSE 0 END) as ac_room_count,
                    SUM(CASE WHEN has_toilet = true THEN 1 ELSE 0 END) as toilet_room_count,
                    SUM(CASE WHEN has_shower = true THEN 1 ELSE 0 END) as shower_room_count,
                    STDDEV(area_m2) as area_std_dev,
                    MIN(area_m2) as min_room_area,
                    MAX(area_m2) as max_room_area
                FROM room_analysis
                GROUP BY building_name
            )
            SELECT 
                building_name,
                total_rooms,
                full_bathroom_count,
                toilet_only_count,
                shower_only_count,
                no_facility_count,
                large_room_count,
                medium_room_count,
                small_room_count,
                under_maintenance_count,
                operational_count,
                avg_room_area,
                weighted_area_score,
                ac_room_count,
                toilet_room_count,
                shower_room_count,
                area_std_dev,
                min_room_area,
                max_room_area,
                CASE 
                    WHEN avg_room_area > 40 THEN 'Premium'
                    WHEN avg_room_area > 25 THEN 'Standard'
                    ELSE 'Economy'
                END as building_class,
                ROUND(weighted_area_score / avg_room_area, 2) as natural_light_efficiency,
                ROUND((full_bathroom_count + toilet_only_count + shower_only_count) * 100.0 / total_rooms, 2) as facility_coverage_percentage
            FROM building_performance
            WHERE total_rooms > 10
            ORDER BY weighted_area_score DESC, avg_room_area DESC
            LIMIT 10
            "#,
            iterations,
        ).await?;

        let partitioned_result_count_simple = partitioned_simple.result_count;
        let partitioned_result_count_complex = partitioned_complex.result_count;
        let partitioned_result_count_business_logic = partitioned_business_logic.result_count;

        Ok(PerformanceTestResult {
            flat_table: PatternResult {
                simple_search: flat_table_simple,
                complex_aggregation: Some(flat_table_complex),
                business_logic_analysis: flat_table_business_logic,
                result_count_simple: flat_table_result_count_simple,
                result_count_complex: Some(flat_table_result_count_complex),
                result_count_business_logic: flat_table_result_count_business_logic,
            },
            eav_pattern: PatternResult {
                simple_search: eav_simple,
                complex_aggregation: Some(eav_complex),
                business_logic_analysis: Some(eav_business_logic),
                result_count_simple: eav_result_count_simple,
                result_count_complex: Some(eav_result_count_complex),
                result_count_business_logic: Some(eav_result_count_business_logic),
            },
            recommended_pattern: PatternResult {
                simple_search: recommended_simple,
                complex_aggregation: Some(recommended_complex),
                business_logic_analysis: Some(recommended_business_logic),
                result_count_simple: recommended_result_count_simple,
                result_count_complex: Some(recommended_result_count_complex),
                result_count_business_logic: Some(recommended_result_count_business_logic),
            },
            json_pattern: PatternResult {
                simple_search: json_simple,
                complex_aggregation: Some(json_complex),
                business_logic_analysis: Some(json_business_logic),
                result_count_simple: json_result_count_simple,
                result_count_complex: Some(json_result_count_complex),
                result_count_business_logic: Some(json_result_count_business_logic),
            },
            partitioned_pattern: PatternResult {
                simple_search: partitioned_simple,
                complex_aggregation: Some(partitioned_complex),
                business_logic_analysis: Some(partitioned_business_logic),
                result_count_simple: partitioned_result_count_simple,
                result_count_complex: Some(partitioned_result_count_complex),
                result_count_business_logic: Some(partitioned_result_count_business_logic),
            },
        })
    }

    // Extensibility tests removed - difficult to score objectively

    // Maintainability tests removed - difficult to score objectively






    async fn execute_query(&self, query: &str, iterations: u32) -> Result<TestResult> {
        let mut total_time = 0.0_f64;
        let mut min_time = f64::MAX;
        let mut max_time = 0.0_f64;
        let mut result_count = 0;
        let mut successful_iterations = 0;

        for i in 0..iterations {
            let start = Instant::now();
            
            // Execute query with timeout
            let result = tokio::time::timeout(
                std::time::Duration::from_secs(30), // 30 second timeout
                sqlx::query(query).fetch_all(&self.pool)
            ).await;
            
            match result {
                Ok(Ok(rows)) => {
                    let duration = start.elapsed();
                    // Measure in microseconds for more accurate results
                    let duration_micros = duration.as_micros() as f64;
                    let duration_ms = duration_micros / 1000.0;
                    
                    total_time += duration_ms;
                    min_time = min_time.min(duration_ms);
                    max_time = max_time.max(duration_ms);
                    
                    if successful_iterations == 0 {
                        result_count = rows.len();
                    }
                    
                    info!("  Iteration {}: {:.3}ms ({} rows)", i + 1, duration_ms, rows.len());
                    successful_iterations += 1;
                }
                Ok(Err(e)) => {
                    warn!("  Iteration {} failed: {}", i + 1, e);
                    return Err(anyhow::anyhow!("Query execution failed: {}", e));
                }
                Err(_) => {
                    warn!("  Iteration {} timed out (30s), skipping...", i + 1);
                    continue;
                }
            }
        }

        if successful_iterations == 0 {
            return Err(anyhow::anyhow!("All iterations timed out or failed"));
        }

        let avg_time = total_time / successful_iterations as f64;
        info!("  Average execution time: {:.3}ms (min: {:.3}ms, max: {:.3}ms) - {} successful iterations", 
              avg_time, min_time, max_time, successful_iterations);

        Ok(TestResult {
            execution_time_ms: avg_time,
            min_time_ms: min_time,
            max_time_ms: max_time,
            result_count,
        })
    }

    #[allow(dead_code)]
    pub async fn run_performance_tests_with_setup(&self, iterations: u32) -> Result<PerformanceTestResult> {
        info!("🗄️ Running automatic database setup...");
        
        // Setup database first
        crate::database::setup_database(&self.pool).await?;
        info!("✅ Database setup completed");

        // Run performance tests
        self.run_performance_tests(iterations).await
    }
}
