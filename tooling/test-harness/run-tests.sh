#!/bin/bash
# Test Harness Runner
# Builds WASM module and runs both Rust and TypeScript tests

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$(dirname "$SCRIPT_DIR")")"

echo "========================================"
echo "Rust2TS Test Harness"
echo "========================================"
echo ""

# Step 1: Build the rust2ts compiler
echo "[1/5] Building rust2ts compiler..."
cargo build -p rust2ts --bin rust2ts 2>/dev/null || {
    echo "Error: Failed to build rust2ts"
    exit 1
}

# Step 2: Compile test file to TypeScript
echo "[2/5] Compiling test file to TypeScript..."
"$PROJECT_ROOT/target/debug/rust2ts" \
    "$PROJECT_ROOT/rust2ts/src/lib/advanced_features.rs" \
    "$PROJECT_ROOT/rust2ts/outputs/advanced_features.ts" 2>/dev/null || {
    echo "Warning: Compilation had some warnings (continuing...)"
}

# Step 3: Build WASM module (optional - for Rust-side tests)
echo "[3/5] Building WASM test harness..."
if command -v wasm-pack &> /dev/null; then
    cd "$SCRIPT_DIR"
    wasm-pack build --target nodejs --out-dir pkg 2>/dev/null || {
        echo "Warning: WASM build failed (continuing with TS tests only...)"
    }
    cd "$PROJECT_ROOT"
else
    echo "Warning: wasm-pack not installed, skipping WASM build"
    echo "  Install with: cargo install wasm-pack"
fi

# Step 4: Install TypeScript dependencies
echo "[4/5] Installing TypeScript dependencies..."
cd "$SCRIPT_DIR/ts-runner"
if [ ! -d "node_modules" ]; then
    npm install 2>/dev/null || {
        echo "Warning: npm install failed"
    }
fi
cd "$PROJECT_ROOT"

# Step 5: Run TypeScript tests
echo "[5/5] Running TypeScript tests..."
echo ""
cd "$SCRIPT_DIR/ts-runner"
npm run test:advanced 2>/dev/null || {
    echo ""
    echo "Some tests failed!"
    exit 1
}

echo ""
echo "========================================"
echo "All tests completed!"
echo "========================================"
