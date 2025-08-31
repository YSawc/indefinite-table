use anyhow::Result;
use sqlx::{MySqlPool, mysql::MySqlPoolOptions};
use std::time::Duration;
use tracing::info;

#[derive(Clone)]
#[allow(dead_code)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
}

impl DatabaseConfig {
    #[allow(dead_code)]
    pub fn connection_string(&self) -> String {
        format!(
            "mysql://{}:{}@{}:{}/{}",
            self.username, self.password, self.host, self.port, self.database
        )
    }
}

#[allow(dead_code)]
pub async fn create_pool(config: &DatabaseConfig) -> Result<MySqlPool> {
    let connection_string = config.connection_string();
    
    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(30))
        .connect(&connection_string)
        .await?;

    info!("Database pool created");
    Ok(pool)
}

pub async fn setup_database(pool: &MySqlPool) -> Result<()> {
    info!("Creating database tables...");

    // Drop existing tables to ensure clean setup
    info!("Dropping existing tables...");
    
    // Disable foreign key checks temporarily
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0").execute(pool).await?;
    
    // Drop tables in correct order to avoid foreign key constraints
    let drop_queries = vec![
        "DROP TABLE IF EXISTS entity_values",
        "DROP TABLE IF EXISTS attributes", 
        "DROP TABLE IF EXISTS entities",
        "DROP TABLE IF EXISTS room_attributes_good",
        "DROP TABLE IF EXISTS room_facilities_good",
        "DROP TABLE IF EXISTS rooms_json",
        "DROP TABLE IF EXISTS rooms_partitioned",
        "DROP TABLE IF EXISTS rooms_good",
        "DROP TABLE IF EXISTS room_types_good",
        "DROP TABLE IF EXISTS buildings_good",
        "DROP TABLE IF EXISTS room_layout_flat",
    ];
    
    for drop_query in drop_queries {
        sqlx::query(drop_query).execute(pool).await?;
    }
    
    // Re-enable foreign key checks
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1").execute(pool).await?;

    // Flat table design (bad pattern)
    info!("Creating flat table...");
    sqlx::query(
        r#"
        CREATE TABLE room_layout_flat (
            id INT AUTO_INCREMENT PRIMARY KEY,
            building_name VARCHAR(255),
            room_name VARCHAR(255),
            room_type VARCHAR(100),
            area_m2 DECIMAL(8,2),
            floor_number INT,
            
            -- Toilet related
            has_toilet BOOLEAN,
            toilet_count INT,
            toilet_brand VARCHAR(100),
            toilet_model VARCHAR(100),
            toilet_position_x DECIMAL(8,2),
            toilet_position_y DECIMAL(8,2),
            
            -- Shower related
            has_shower BOOLEAN,
            shower_count INT,
            shower_brand VARCHAR(100),
            shower_position_x DECIMAL(8,2),
            shower_position_y DECIMAL(8,2),
            
            -- Sink related
            has_sink BOOLEAN,
            sink_count INT,
            sink_brand VARCHAR(100),
            sink_position_x DECIMAL(8,2),
            sink_position_y DECIMAL(8,2),
            
            -- Additional complex attributes
            has_air_conditioning BOOLEAN,
            ac_brand VARCHAR(100),
            ac_capacity_kw DECIMAL(4,2),
            has_heating BOOLEAN,
            heating_type VARCHAR(50),
            has_lighting BOOLEAN,
            light_count INT,
            light_type VARCHAR(50),
            has_window BOOLEAN,
            window_count INT,
            window_direction VARCHAR(20),
            has_door BOOLEAN,
            door_count INT,
            door_type VARCHAR(50),
            room_status VARCHAR(20),
            last_maintenance_date DATE,
            maintenance_interval_days INT,
            
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    // EAV pattern (bad pattern)
    info!("Creating EAV tables...");
    sqlx::query(
        r#"
        CREATE TABLE entities (
            id INT AUTO_INCREMENT PRIMARY KEY,
            entity_type VARCHAR(100),
            name VARCHAR(255)
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE attributes (
            id INT AUTO_INCREMENT PRIMARY KEY,
            name VARCHAR(100)
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE entity_values (
            id INT AUTO_INCREMENT PRIMARY KEY,
            entity_id INT,
            attribute_id INT,
            value TEXT,
            FOREIGN KEY (entity_id) REFERENCES entities(id),
            FOREIGN KEY (attribute_id) REFERENCES attributes(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Recommended pattern (normalized flexible design)
    info!("Creating recommended pattern tables...");
    sqlx::query(
        r#"
        CREATE TABLE buildings_good (
            id INT AUTO_INCREMENT PRIMARY KEY,
            name VARCHAR(255) NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE room_types_good (
            id INT AUTO_INCREMENT PRIMARY KEY,
            name VARCHAR(100) NOT NULL,
            category VARCHAR(50) NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE rooms_good (
            id INT AUTO_INCREMENT PRIMARY KEY,
            building_id INT,
            room_type_id INT,
            name VARCHAR(255),
            floor_number INT,
            area_m2 DECIMAL(8,2),
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (building_id) REFERENCES buildings_good(id),
            FOREIGN KEY (room_type_id) REFERENCES room_types_good(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE room_attributes_good (
            id INT AUTO_INCREMENT PRIMARY KEY,
            room_id INT,
            attribute_key VARCHAR(100) NOT NULL,
            attribute_value TEXT,
            attribute_type VARCHAR(50) DEFAULT 'string',
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (room_id) REFERENCES rooms_good(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE room_facilities_good (
            id INT AUTO_INCREMENT PRIMARY KEY,
            room_id INT,
            facility_type VARCHAR(100) NOT NULL,
            specifications JSON,
            position_x DECIMAL(8,2),
            position_y DECIMAL(8,2),
            width DECIMAL(8,2),
            height DECIMAL(8,2),
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (room_id) REFERENCES rooms_good(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // JSON/JSONB design pattern
    info!("Creating JSON design pattern tables...");
    sqlx::query(
        r#"
        CREATE TABLE rooms_json (
            id INT AUTO_INCREMENT PRIMARY KEY,
            building_id INT,
            room_type_id INT,
            name VARCHAR(255),
            floor_number INT,
            area_m2 DECIMAL(8,2),
            attributes JSON,
            facilities JSON,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (building_id) REFERENCES buildings_good(id),
            FOREIGN KEY (room_type_id) REFERENCES room_types_good(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Partitioned design pattern
    info!("Creating partitioned design pattern tables...");
    sqlx::query(
        r#"
        CREATE TABLE rooms_partitioned (
            id INT AUTO_INCREMENT,
            building_id INT,
            room_type_id INT,
            name VARCHAR(255),
            floor_number INT,
            area_m2 DECIMAL(8,2),
            has_toilet BOOLEAN,
            has_shower BOOLEAN,
            has_air_conditioning BOOLEAN,
            room_status VARCHAR(20),
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            PRIMARY KEY (id, created_at)
        ) PARTITION BY RANGE (UNIX_TIMESTAMP(created_at)) (
            PARTITION p2023 VALUES LESS THAN (UNIX_TIMESTAMP('2024-01-01 00:00:00')),
            PARTITION p2024 VALUES LESS THAN (UNIX_TIMESTAMP('2025-01-01 00:00:00')),
            PARTITION p2025 VALUES LESS THAN (UNIX_TIMESTAMP('2026-01-01 00:00:00')),
            PARTITION p_future VALUES LESS THAN MAXVALUE
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Create indexes
    info!("Creating indexes...");
    
    let indexes = vec![
        "CREATE INDEX IF NOT EXISTS idx_flat_building_name ON room_layout_flat(building_name)",
        "CREATE INDEX IF NOT EXISTS idx_flat_room_type ON room_layout_flat(room_type)",
        "CREATE INDEX IF NOT EXISTS idx_flat_has_toilet ON room_layout_flat(has_toilet)",
        "CREATE INDEX IF NOT EXISTS idx_entity_values_entity_id ON entity_values(entity_id)",
        "CREATE INDEX IF NOT EXISTS idx_entity_values_attribute_id ON entity_values(attribute_id)",
        "CREATE INDEX IF NOT EXISTS idx_rooms_good_building_id ON rooms_good(building_id)",
        "CREATE INDEX IF NOT EXISTS idx_rooms_good_room_type_id ON rooms_good(room_type_id)",
        "CREATE INDEX IF NOT EXISTS idx_room_attributes_good_room_id ON room_attributes_good(room_id)",
        "CREATE INDEX IF NOT EXISTS idx_room_attributes_good_key ON room_attributes_good(attribute_key)",
        "CREATE INDEX IF NOT EXISTS idx_room_facilities_good_room_id ON room_facilities_good(room_id)",
        "CREATE INDEX IF NOT EXISTS idx_room_facilities_good_type ON room_facilities_good(facility_type)",
        "CREATE INDEX IF NOT EXISTS idx_rooms_json_building_id ON rooms_json(building_id)",
        "CREATE INDEX IF NOT EXISTS idx_rooms_json_room_type_id ON rooms_json(room_type_id)",
        "CREATE INDEX IF NOT EXISTS idx_rooms_partitioned_building_id ON rooms_partitioned(building_id)",
        "CREATE INDEX IF NOT EXISTS idx_rooms_partitioned_room_type_id ON rooms_partitioned(room_type_id)",
        "CREATE INDEX IF NOT EXISTS idx_rooms_partitioned_created_at ON rooms_partitioned(created_at)",
        // GIN index removed for MariaDB compatibility
        // "CREATE INDEX IF NOT EXISTS idx_room_facilities_good_specs_gin ON room_facilities_good USING gin(specifications)",
    ];

    for index_sql in indexes {
        sqlx::query(index_sql).execute(pool).await?;
    }

    // Insert test data
    info!("Inserting test data...");
    
    // Clear existing data first
    info!("Clearing existing data...");
    sqlx::query("DELETE FROM room_layout_flat").execute(pool).await?;
    sqlx::query("DELETE FROM entity_values").execute(pool).await?;
    sqlx::query("DELETE FROM entities").execute(pool).await?;
    sqlx::query("DELETE FROM attributes").execute(pool).await?;
    sqlx::query("DELETE FROM room_attributes_good").execute(pool).await?;
    sqlx::query("DELETE FROM room_facilities_good").execute(pool).await?;
    sqlx::query("DELETE FROM rooms_good").execute(pool).await?;
    sqlx::query("DELETE FROM rooms_json").execute(pool).await?;
    sqlx::query("DELETE FROM rooms_partitioned").execute(pool).await?;
    sqlx::query("DELETE FROM room_types_good").execute(pool).await?;
    sqlx::query("DELETE FROM buildings_good").execute(pool).await?;
    
    // Flat table data
    info!("Inserting flat table data...");
    for i in 1..=100000 {
        let room_type = match i % 8 {
            0 => "Living Room",
            1 => "Bedroom",
            2 => "Bathroom",
            3 => "Kitchen",
            4 => "Dining Room",
            5 => "Study Room",
            6 => "Storage Room",
            _ => "Utility Room",
        };
        
        let has_toilet = i % 2 == 0;
        let toilet_count = if has_toilet { 1 } else { 0 };
        let toilet_brand = if has_toilet { Some("TOTO") } else { None };
        let toilet_model = if has_toilet { Some("CS354B") } else { None };
        let toilet_pos_x = if has_toilet { Some(0.5) } else { None };
        let toilet_pos_y = if has_toilet { Some(0.3) } else { None };
        
        let has_shower = i % 3 == 0;
        let shower_count = if has_shower { 1 } else { 0 };
        let shower_brand = if has_shower { Some("Panasonic") } else { None };
        let shower_pos_x = if has_shower { Some(1.2) } else { None };
        let shower_pos_y = if has_shower { Some(0.8) } else { None };
        
        let has_sink = i % 2 == 1;
        let sink_count = if has_sink { 1 } else { 0 };
        let sink_brand = if has_sink { Some("LIXIL") } else { None };
        let sink_pos_x = if has_sink { Some(0.8) } else { None };
        let sink_pos_y = if has_sink { Some(0.6) } else { None };

        // Additional complex data generation
        let has_ac = i % 4 == 0;
        let ac_brand = if has_ac { Some("Daikin") } else { None };
        let ac_capacity = if has_ac { Some(2.5 + (i % 5) as f64 * 0.5) } else { None };
        
        let has_heating = i % 3 == 0;
        let heating_type = if has_heating { Some(match i % 3 { 0 => "Electric", 1 => "Gas", _ => "Oil" }) } else { None };
        
        let has_lighting = i % 2 == 0;
        let light_count = if has_lighting { (i % 4) + 1 } else { 0 };
        let light_type = if has_lighting { Some(match i % 4 { 0 => "LED", 1 => "Fluorescent", 2 => "Incandescent", _ => "Halogen" }) } else { None };
        
        let has_window = i % 5 != 0;
        let window_count = if has_window { (i % 3) + 1 } else { 0 };
        let window_direction = if has_window { Some(match i % 4 { 0 => "North", 1 => "South", 2 => "East", _ => "West" }) } else { None };
        
        let has_door = true; // All rooms have doors
        let door_count = (i % 2) + 1;
        let door_type = match i % 3 { 0 => "Sliding", 1 => "Swing", _ => "Folding" };
        
        let room_status = match i % 5 { 0 => "Active", 1 => "Maintenance", 2 => "Renovation", 3 => "Vacant", _ => "Reserved" };
        let last_maintenance = chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap() + chrono::Duration::days((i % 365) as i64);
        let maintenance_interval = 30 + (i % 60);

        sqlx::query(
            r#"
            INSERT IGNORE INTO room_layout_flat 
            (building_name, room_name, room_type, area_m2, floor_number, 
             has_toilet, toilet_count, toilet_brand, toilet_model, toilet_position_x, toilet_position_y,
             has_shower, shower_count, shower_brand, shower_position_x, shower_position_y,
             has_sink, sink_count, sink_brand, sink_position_x, sink_position_y,
             has_air_conditioning, ac_brand, ac_capacity_kw, has_heating, heating_type,
             has_lighting, light_count, light_type, has_window, window_count, window_direction,
             has_door, door_count, door_type, room_status, last_maintenance_date, maintenance_interval_days)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(format!("Building {}", i))
        .bind(format!("Room {}", i))
        .bind(room_type)
        .bind(10.0 + (i % 20) as f64)
        .bind((i % 3) + 1)
        .bind(has_toilet)
        .bind(toilet_count)
        .bind(toilet_brand)
        .bind(toilet_model)
        .bind(toilet_pos_x)
        .bind(toilet_pos_y)
        .bind(has_shower)
        .bind(shower_count)
        .bind(shower_brand)
        .bind(shower_pos_x)
        .bind(shower_pos_y)
        .bind(has_sink)
        .bind(sink_count)
        .bind(sink_brand)
        .bind(sink_pos_x)
        .bind(sink_pos_y)
        .bind(has_ac)
        .bind(ac_brand)
        .bind(ac_capacity)
        .bind(has_heating)
        .bind(heating_type)
        .bind(has_lighting)
        .bind(light_count)
        .bind(light_type)
        .bind(has_window)
        .bind(window_count)
        .bind(window_direction)
        .bind(has_door)
        .bind(door_count)
        .bind(door_type)
        .bind(room_status)
        .bind(last_maintenance)
        .bind(maintenance_interval)
        .execute(pool)
        .await?;
    }

    // EAV pattern data
    info!("Inserting EAV pattern data...");
    for i in 1..=100000 {
        sqlx::query(
            "INSERT IGNORE INTO entities (entity_type, name) VALUES (?, ?)"
        )
        .bind("room")
        .bind(format!("Room {}", i))
        .execute(pool)
        .await?;
    }

    let attributes = vec![
        "room_type", "area", "floor", "has_toilet", "toilet_brand", "toilet_model",
        "has_shower", "shower_brand", "has_sink", "sink_brand", "has_air_conditioning",
        "ac_brand", "ac_capacity", "has_heating", "heating_type", "has_lighting",
        "light_count", "light_type", "has_window", "window_count", "window_direction",
        "has_door", "door_count", "door_type", "room_status", "last_maintenance_date",
        "maintenance_interval"
    ];
    for attr in attributes {
        sqlx::query(
            "INSERT IGNORE INTO attributes (name) VALUES (?)"
        )
        .bind(attr)
        .execute(pool)
        .await?;
    }

    // Recommended pattern data
    info!("Inserting recommended pattern data...");
    for i in 1..=1000 {
        sqlx::query(
            "INSERT IGNORE INTO buildings_good (name) VALUES (?)"
        )
        .bind(format!("Building {}", i))
        .execute(pool)
        .await?;
    }

    let room_types = vec![
        ("Living Room", "Living Space"),
        ("Bedroom", "Living Space"),
        ("Bathroom", "Facility"),
        ("Kitchen", "Facility"),
        ("Dining Room", "Living Space"),
        ("Study Room", "Living Space"),
        ("Storage Room", "Utility"),
        ("Utility Room", "Utility"),
    ];
    for (name, category) in room_types {
        sqlx::query(
            "INSERT IGNORE INTO room_types_good (name, category) VALUES (?, ?)"
        )
        .bind(name)
        .bind(category)
        .execute(pool)
        .await?;
    }

    for i in 1..=100000 {
        sqlx::query(
            "INSERT IGNORE INTO rooms_good (building_id, room_type_id, name, floor_number, area_m2) VALUES (?, ?, ?, ?, ?)"
        )
        .bind((i % 100) + 1)
        .bind((i % 4) + 1)
        .bind(format!("Room {}", i))
        .bind((i % 3) + 1)
        .bind(10.0 + (i % 20) as f64)
        .execute(pool)
        .await?;
    }

    // JSON design pattern data
    info!("Inserting JSON design pattern data...");
    for i in 1..=100000 {
        let attributes = serde_json::json!({
            "has_toilet": i % 2 == 0,
            "has_shower": i % 3 == 0,
            "has_air_conditioning": i % 4 == 0,
            "has_heating": i % 3 == 0,
            "has_window": i % 2 == 0,
            "window_direction": match i % 4 { 0 => "North", 1 => "South", 2 => "East", _ => "West" },
            "room_status": if i % 10 == 0 { "Maintenance" } else { "Active" },
            "last_maintenance_date": format!("2024-{:02}-{:02}", (i % 12) + 1, (i % 28) + 1),
            "maintenance_interval_days": 30 + (i % 60),
            "ac_capacity_kw": if i % 4 == 0 { serde_json::Value::Number(serde_json::Number::from_f64(2.5 + (i % 5) as f64 * 0.5).unwrap()) } else { serde_json::Value::Null }
        });

        let facilities = serde_json::json!({
            "toilet": if i % 2 == 0 {
                serde_json::json!({
                    "brand": "TOTO",
                    "model": "CS354B",
                    "position": {"x": 0.5, "y": 0.3}
                })
            } else { serde_json::Value::Null },
            "shower": if i % 3 == 0 {
                serde_json::json!({
                    "brand": "Panasonic",
                    "position": {"x": 1.2, "y": 0.8}
                })
            } else { serde_json::Value::Null },
            "sink": if i % 2 == 1 {
                serde_json::json!({
                    "brand": "LIXIL",
                    "position": {"x": 0.8, "y": 0.6}
                })
            } else { serde_json::Value::Null }
        });

        sqlx::query(
            "INSERT IGNORE INTO rooms_json (building_id, room_type_id, name, floor_number, area_m2, attributes, facilities) VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind((i % 100) + 1)
        .bind((i % 4) + 1)
        .bind(format!("Room {}", i))
        .bind((i % 3) + 1)
        .bind(10.0 + (i % 20) as f64)
        .bind(serde_json::to_string(&attributes).unwrap())
        .bind(serde_json::to_string(&facilities).unwrap())
        .execute(pool)
        .await?;
    }

    // Partitioned design pattern data
    info!("Inserting partitioned design pattern data...");
    for i in 1..=100000 {
        let created_at = match i % 3 {
            0 => "2023-06-15 10:00:00",
            1 => "2024-06-15 10:00:00",
            _ => "2025-06-15 10:00:00",
        };

        sqlx::query(
            "INSERT IGNORE INTO rooms_partitioned (building_id, room_type_id, name, floor_number, area_m2, has_toilet, has_shower, has_air_conditioning, room_status, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind((i % 100) + 1)
        .bind((i % 4) + 1)
        .bind(format!("Room {}", i))
        .bind((i % 3) + 1)
        .bind(10.0 + (i % 20) as f64)
        .bind(i % 2 == 0)
        .bind(i % 3 == 0)
        .bind(i % 4 == 0)
        .bind(if i % 10 == 0 { "Maintenance" } else { "Active" })
        .bind(created_at)
        .execute(pool)
        .await?;
    }

    info!("✅ Database setup completed");
    info!("Database setup completed successfully");
    info!("All tables created and test data inserted");
    Ok(())
}
