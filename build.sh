#!/bin/bash
set -e

echo "Building SVG Combat WASM..."
wasm-pack build --target web

echo "Build complete! Files in ./pkg/"
echo ""
echo "To run locally:"
echo "  basic-http-server -a 0.0.0.0:5555"
echo "  Open http://localhost:5555"
