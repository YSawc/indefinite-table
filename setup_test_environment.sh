#!/bin/bash

# Performance test environment setup script

echo "🚀 Setting up performance test environment..."

# Check if PostgreSQL is installed
if ! command -v psql &> /dev/null; then
    echo "❌ PostgreSQL is not installed"
    echo "Please install it using the following commands:"
    echo "  macOS: brew install postgresql"
    echo "  Ubuntu: sudo apt-get install postgresql postgresql-contrib"
    exit 1
fi

# Create database
echo "📊 Creating test database..."
psql -U postgres -c "CREATE DATABASE performance_test;" 2>/dev/null || echo "Database already exists"

# Create tables and insert test data
echo "🗄️ Creating tables and inserting test data..."
psql -U postgres -d performance_test -f performance_test.sql

# Install Python dependencies
echo "🐍 Installing Python dependencies..."
pip install psycopg2-binary

echo "✅ Setup completed!"
echo ""
echo "You can run tests with the following command:"
echo "  python performance_benchmark.py"
echo ""
echo "Note: Please adjust database connection settings according to your environment"
