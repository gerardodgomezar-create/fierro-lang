#!/usr/bin/env python3
# ============================================================
# 🏁 BENCHMARK COMPARATIVO DE FIERRO
# ============================================================
# Mismo workload en todos los lenguajes: sumar 1..N con un bucle.
# Mide tiempo de compilación y de ejecución, verifica el resultado
# y genera docs/benchmark.md + docs/benchmark.json.
#
# Uso:
#   python3 bench_comparativo.py
#   python3 bench_comparativo.py --n 50000000 --runs 7
#   python3 bench_comparativo.py --solo fierro,c,rust,python3
# ============================================================

import argparse
import json
import os
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

RAIZ = Path(__file__).resolve().parent
DIR_BENCH = RAIZ / "benches"
DIR_DOCS = RAIZ / "docs"

# ------------------------------------------------------------
# Definición de cada lenguaje: archivo, código y comandos.
# El token __N__ se reemplaza por el valor de N.
# ------------------------------------------------------------
LENGUAJES = [
    {
        "nombre": "Fierro",
        "clave": "fierro",
        "archivo": "bench_fierro.fi",
        "binario_requerido": None,
        "compilar": ["{fierro}", "build", "{src}"],
        "cwd_compilar": RAIZ,
        "codigo": """laburo inicio(): vacio {
    crear suma: i64 = 0
    desde i = 1 hasta __N__ {
        suma = suma + i
    }
    imprimir_i64(suma)
}
""",
    },
    {
        "nombre": "C (clang -O2)",
        "clave": "c",
        "archivo": "bench_c.c",
        "binario_requerido": "clang",
        "compilar": ["clang", "-O2", "-o", "{out}", "{src}"],
        "codigo": """#include <stdio.h>
int main(void) {
    long long s = 0;
    for (long long i = 1; i <= __N__LL; i++) s += i;
    printf("%lld\\n", s);
    return 0;
}
""",
    },
    {
        "nombre": "Rust (rustc -O)",
        "clave": "rust",
        "archivo": "bench_rust.rs",
        "binario_requerido": "rustc",
        "compilar": ["rustc", "-O", "-o", "{out}", "{src}"],
        "codigo": """fn main() {
    let mut s: i64 = 0;
    for i in 1..=__N__i64 { s += i; }
    println!("{}", s);
}
""",
    },
    {
        "nombre": "Go",
        "clave": "go",
        "archivo": "bench_go.go",
        "binario_requerido": "go",
        "compilar": ["go", "build", "-o", "{out}", "{src}"],
        "codigo": """package main

import "fmt"

func main() {
    var s int64 = 0
    for i := int64(1); i <= __N__; i++ { s += i }
