-- Performance measurement and maintainability comparison test
-- PostgreSQL 14+ assumed

-- ========================================
-- 1. Flat table design (bad pattern)
-- ========================================

CREATE TABLE room_layout_flat (
    id SERIAL PRIMARY KEY,
    building_name VARCHAR(255),
    room_name VARCHAR(255),
    room_type VARCHAR(100),
    area_m2 DECIMAL(8,2),
    floor_number INTEGER,
    
    -- Toilet related
    has_toilet BOOLEAN,
    toilet_count INTEGER,
    toilet_brand VARCHAR(100),
    toilet_model VARCHAR(100),
    toilet_position_x DECIMAL(8,2),
    toilet_position_y DECIMAL(8,2),
    
    -- Shower related
    has_shower BOOLEAN,
    shower_count INTEGER,
    shower_brand VARCHAR(100),
    shower_position_x DECIMAL(8,2),
    shower_position_y DECIMAL(8,2),
    
    -- Sink related
    has_sink BOOLEAN,
    sink_count INTEGER,
    sink_brand VARCHAR(100),
    sink_position_x DECIMAL(8,2),
    sink_position_y DECIMAL(8,2),
    
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Indexes
CREATE INDEX idx_flat_building_name ON room_layout_flat(building_name);
CREATE INDEX idx_flat_room_type ON room_layout_flat(room_type);
CREATE INDEX idx_flat_has_toilet ON room_layout_flat(has_toilet);

-- ========================================
-- 2. EAV pattern (bad pattern)
-- ========================================

CREATE TABLE entities (
    id SERIAL PRIMARY KEY,
    entity_type VARCHAR(100),
    name VARCHAR(255)
);

CREATE TABLE attributes (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100)
);

CREATE TABLE entity_values (
    id SERIAL PRIMARY KEY,
    entity_id INTEGER REFERENCES entities(id),
    attribute_id INTEGER REFERENCES attributes(id),
    value TEXT
);

-- Indexes
CREATE INDEX idx_entity_values_entity_id ON entity_values(entity_id);
CREATE INDEX idx_entity_values_attribute_id ON entity_values(attribute_id);

-- ========================================
-- 3. String concatenation pattern (bad pattern)
-- ========================================

CREATE TABLE rooms_string (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255),
    facilities TEXT
);

-- Indexes (for full-text search)
CREATE INDEX idx_rooms_string_facilities_gin ON rooms_string USING gin(to_tsvector('english', facilities));

-- ========================================
-- 4. Over-normalization pattern (bad pattern)
-- ========================================

CREATE TABLE buildings_normalized (id SERIAL PRIMARY KEY, name VARCHAR(255));
CREATE TABLE floors_normalized (id SERIAL PRIMARY KEY, building_id INTEGER, floor_number INTEGER);
CREATE TABLE room_types_normalized (id SERIAL PRIMARY KEY, name VARCHAR(100));
CREATE TABLE room_sizes_normalized (id SERIAL PRIMARY KEY, width DECIMAL(8,2), height DECIMAL(8,2));

CREATE TABLE rooms_normalized (
    id SERIAL PRIMARY KEY,
    building_id INTEGER REFERENCES buildings_normalized(id),
    floor_id INTEGER REFERENCES floors_normalized(id),
    room_type_id INTEGER REFERENCES room_types_normalized(id),
    size_id INTEGER REFERENCES room_sizes_normalized(id),
    name VARCHAR(255)
);

-- Indexes
CREATE INDEX idx_rooms_normalized_building_id ON rooms_normalized(building_id);
CREATE INDEX idx_rooms_normalized_room_type_id ON rooms_normalized(room_type_id);

-- ========================================
-- 5. Recommended pattern (normalized flexible design)
-- ========================================

CREATE TABLE buildings_good (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE room_types_good (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    category VARCHAR(50) NOT NULL
);

CREATE TABLE rooms_good (
    id SERIAL PRIMARY KEY,
    building_id INTEGER REFERENCES buildings_good(id),
    room_type_id INTEGER REFERENCES room_types_good(id),
    name VARCHAR(255),
    floor_number INTEGER,
    area_m2 DECIMAL(8,2),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE room_attributes_good (
    id SERIAL PRIMARY KEY,
    room_id INTEGER REFERENCES rooms_good(id),
    attribute_key VARCHAR(100) NOT NULL,
    attribute_value TEXT,
    attribute_type VARCHAR(50) DEFAULT 'string',
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE room_facilities_good (
    id SERIAL PRIMARY KEY,
    room_id INTEGER REFERENCES rooms_good(id),
    facility_type VARCHAR(100) NOT NULL,
    specifications JSONB,
    position_x DECIMAL(8,2),
    position_y DECIMAL(8,2),
    width DECIMAL(8,2),
    height DECIMAL(8,2),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Indexes
CREATE INDEX idx_rooms_good_building_id ON rooms_good(building_id);
CREATE INDEX idx_rooms_good_room_type_id ON rooms_good(room_type_id);
CREATE INDEX idx_room_attributes_good_room_id ON room_attributes_good(room_id);
CREATE INDEX idx_room_attributes_good_key ON room_attributes_good(attribute_key);
CREATE INDEX idx_room_facilities_good_room_id ON room_facilities_good(room_id);
CREATE INDEX idx_room_facilities_good_type ON room_facilities_good(facility_type);
CREATE INDEX idx_room_facilities_good_specs_gin ON room_facilities_good USING gin(specifications);

-- ========================================
-- Test data generation
-- ========================================

-- Flat table data
INSERT INTO room_layout_flat (building_name, room_name, room_type, area_m2, floor_number, 
                             has_toilet, toilet_count, toilet_brand, toilet_model, toilet_position_x, toilet_position_y,
                             has_shower, shower_count, shower_brand, shower_position_x, shower_position_y,
                             has_sink, sink_count, sink_brand, sink_position_x, sink_position_y)
SELECT 
    'Building ' || i,
    'Room ' || i,
    CASE (i % 4) 
        WHEN 0 THEN 'Living Room'
        WHEN 1 THEN 'Bedroom'
        WHEN 2 THEN 'Bathroom'
        WHEN 3 THEN 'Kitchen'
    END,
    10 + (i % 20),
    (i % 3) + 1,
    (i % 2) = 0,
    CASE WHEN (i % 2) = 0 THEN 1 ELSE 0 END,
    CASE WHEN (i % 2) = 0 THEN 'TOTO' ELSE NULL END,
    CASE WHEN (i % 2) = 0 THEN 'CS354B' ELSE NULL END,
    CASE WHEN (i % 2) = 0 THEN 0.5 ELSE NULL END,
    CASE WHEN (i % 2) = 0 THEN 0.3 ELSE NULL END,
    (i % 3) = 0,
    CASE WHEN (i % 3) = 0 THEN 1 ELSE 0 END,
    CASE WHEN (i % 3) = 0 THEN 'Panasonic' ELSE NULL END,
    CASE WHEN (i % 3) = 0 THEN 1.2 ELSE NULL END,
    CASE WHEN (i % 3) = 0 THEN 0.8 ELSE NULL END,
    (i % 2) = 1,
    CASE WHEN (i % 2) = 1 THEN 1 ELSE 0 END,
    CASE WHEN (i % 2) = 1 THEN 'LIXIL' ELSE NULL END,
    CASE WHEN (i % 2) = 1 THEN 0.8 ELSE NULL END,
    CASE WHEN (i % 2) = 1 THEN 0.6 ELSE NULL END
FROM generate_series(1, 10000) i;

-- EAV pattern data
INSERT INTO entities (entity_type, name)
SELECT 'room', 'Room ' || i
FROM generate_series(1, 10000) i;

INSERT INTO attributes (name) VALUES 
('room_type'), ('area'), ('floor'), ('has_toilet'), ('toilet_brand');

-- Recommended pattern data
INSERT INTO buildings_good (name)
SELECT 'Building ' || i
FROM generate_series(1, 100) i;

INSERT INTO room_types_good (name, category) VALUES 
('Living Room', 'Living Space'),
('Bedroom', 'Living Space'),
('Bathroom', 'Facility'),
('Kitchen', 'Facility');

INSERT INTO rooms_good (building_id, room_type_id, name, floor_number, area_m2)
SELECT 
    (i % 100) + 1,
    (i % 4) + 1,
    'Room ' || i,
    (i % 3) + 1,
    10 + (i % 20)
FROM generate_series(1, 10000) i;

-- ========================================
-- Performance measurement queries
-- ========================================

-- 1. Flat table search
EXPLAIN ANALYZE
SELECT * FROM room_layout_flat 
WHERE building_name = 'Building 1' AND has_toilet = true;

-- 2. EAV pattern search
EXPLAIN ANALYZE
SELECT e.name, ev.value
FROM entities e
JOIN entity_values ev ON e.id = ev.entity_id
JOIN attributes a ON ev.attribute_id = a.id
WHERE e.entity_type = 'room' AND a.name = 'has_toilet' AND ev.value = 'true';

-- 3. Recommended pattern search
EXPLAIN ANALYZE
SELECT r.name, ra.attribute_value
FROM rooms_good r
JOIN room_attributes_good ra ON r.id = ra.room_id
WHERE r.building_id = 1 AND ra.attribute_key = 'has_toilet' AND ra.attribute_value = 'true';

-- ========================================
-- Extensibility test (adding new attributes)
-- ========================================

-- Add new attribute to flat table (ALTER TABLE required)
-- ALTER TABLE room_layout_flat ADD COLUMN has_balcony BOOLEAN;
-- ALTER TABLE room_layout_flat ADD COLUMN balcony_size DECIMAL(8,2);

-- Add new attribute to EAV pattern
INSERT INTO attributes (name) VALUES ('has_balcony');
INSERT INTO entity_values (entity_id, attribute_id, value)
SELECT e.id, a.id, CASE WHEN (e.id % 2) = 0 THEN 'true' ELSE 'false' END
FROM entities e, attributes a
WHERE a.name = 'has_balcony';

-- Add new attribute to recommended pattern
INSERT INTO room_attributes_good (room_id, attribute_key, attribute_value, attribute_type)
SELECT id, 'has_balcony', CASE WHEN (id % 2) = 0 THEN 'true' ELSE 'false' END, 'boolean'
FROM rooms_good;

-- ========================================
-- Maintainability test (complex queries)
-- ========================================

-- Complex aggregation in flat table
EXPLAIN ANALYZE
SELECT 
    building_name,
    COUNT(*) as total_rooms,
    COUNT(CASE WHEN has_toilet THEN 1 END) as rooms_with_toilet,
    COUNT(CASE WHEN has_shower THEN 1 END) as rooms_with_shower,
    AVG(area_m2) as avg_area
FROM room_layout_flat
GROUP BY building_name;

-- Complex aggregation in recommended pattern
EXPLAIN ANALYZE
SELECT 
    b.name as building_name,
    COUNT(r.id) as total_rooms,
    COUNT(CASE WHEN ra.attribute_value = 'true' THEN 1 END) as rooms_with_toilet,
    AVG(r.area_m2) as avg_area
FROM buildings_good b
LEFT JOIN rooms_good r ON b.id = r.building_id
LEFT JOIN room_attributes_good ra ON r.id = ra.room_id AND ra.attribute_key = 'has_toilet'
GROUP BY b.id, b.name;
