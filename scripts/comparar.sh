#!/bin/bash

echo "=========================================="
echo "🏁 BENCHMARK: Fierro vs Python"
echo "   Algoritmo: suma del 1 al 10,000,000"
echo "=========================================="
echo ""

# Compilar Fierro (una sola vez)
echo "⚙️  Compilando Fierro..."
cargo run -- build benchmark.fi 2>/dev/null
echo ""

# Benchmark Fierro
echo "🔵 FIERRO (ejecución):"
/usr/bin/time -f "   ⏱️  Tiempo real: %e segundos" ./benchmark
echo ""

# Benchmark Python
echo "🐍 PYTHON (ejecución):"
/usr/bin/time -f "   ⏱️  Tiempo real: %e segundos" python3 benchmark.py
echo ""

echo "=========================================="
echo "✅ Comparativa completada"
echo "=========================================="
