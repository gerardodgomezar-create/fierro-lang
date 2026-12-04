#!/bin/bash

echo "=========================================="
echo "🏁 BENCHMARK EXTREMO: Fierro vs Python"
echo "=========================================="
echo ""

# Compilar todos los benchmarks de Fierro
echo "⚙️  Compilando benchmarks de Fierro..."
for f in bench_01_suma bench_02_fibonacci bench_03_strings bench_04_mapas bench_05_json bench_06_sockets; do
    cargo run -- build ${f}.fi 2>/dev/null | grep "Éxito" || echo "  ❌ Error en ${f}"
done
echo "✅ Compilación completa"
echo ""

# Función para ejecutar benchmark
ejecutar_bench() {
    local nombre=$1
    local fi_file=$2
    local py_file=$3
    
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo "📊 $nombre"
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    
    # Fierro
    echo "🔵 FIERRO:"
    ./${fi_file%.fi} 2>&1 | grep -v "🛡️\|Textos\|Mapas\|Listas\|FsListas\|JSON\|Bytes\|fugas\|====" | grep -E "(Tiempo|length|suma|Mensajes|Fibonacci|100M|[0-9]+)"
    echo ""
    
    # Python
    echo "🐍 PYTHON:"
    python3 ${py_file} 2>&1 | grep -E "(Tiempo|length|suma|Mensajes|Fibonacci|100M|[0-9]+)"
    echo ""
}

ejecutar_bench "1. Suma 100M números" "bench_01_suma.fi" "bench_01_suma.py"
ejecutar_bench "2. Fibonacci iterativo (n=50)" "bench_02_fibonacci.fi" "bench_02_fibonacci.py"
ejecutar_bench "3. Manipulación de strings (10K)" "bench_03_strings.fi" "bench_03_strings.py"
ejecutar_bench "4. Mapas (100K inserts + 100K gets)" "bench_04_mapas.fi" "bench_04_mapas.py"
ejecutar_bench "5. JSON parse (10K iteraciones)" "bench_05_json.fi" "bench_05_json.py"

# Benchmark de sockets (requiere servidor aparte)
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "📊 6. Sockets TCP (10K mensajes)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "⚠️  Iniciando servidor echo en puerto 8888..."
python3 servidor_echo.py &
SERVIDOR_PID=$!
sleep 1

echo "🔵 FIERRO (cliente):"
./bench_06_sockets 2>&1 | grep -v "🛡️\|Textos\|Mapas\|Listas\|FsListas\|JSON\|Bytes\|fugas\|====" | grep -E "(Tiempo|Mensajes|[0-9]+)"
echo ""

# Reiniciar servidor para Python
kill $SERVIDOR_PID 2>/dev/null
sleep 1
python3 servidor_echo.py &
SERVIDOR_PID=$!
sleep 1

echo "🐍 PYTHON (cliente):"
python3 bench_06_sockets.py 2>&1 | grep -E "(Tiempo|Mensajes|[0-9]+)"
echo ""

# Limpiar servidor
kill $SERVIDOR_PID 2>/dev/null

echo "=========================================="
echo "✅ Benchmark extremo completado"
echo "=========================================="
