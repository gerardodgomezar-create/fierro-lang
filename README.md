# 🧉 Fierro Lang

[![Estado](https://img.shields.io/badge/Fase-2C%20Completada-brightgreen)](#)
[![Licencia](https://img.shields.io/badge/Licencia-MIT-blue)](#)

**Fierro** es un lenguaje de programación compilado, de tipado estático y propósito general, con sintaxis en español latino y backend en LLVM. Diseñado para ser robusto, expresivo y soberano.

## 🚀 Características Principales

- **Compilación Nativa:** Genera código máquina optimizado a través de LLVM (`llc` + `clang`).
- **Tipado Estático Fuerte:** Incluye tipos primitivos, estructuras, listas dinámicas y tipos opcionales (`quizas T`).
- **Seguridad en Tiempo de Compilación:** Pattern matching exhaustivo (`segun`) y manejo explícito de errores (`intentar`/`atrapar`/`lanzar`).
- **Testing Nativo:** Framework de pruebas integrado en el lenguaje (`probar` / `afirmar`).
- **Expresividad Moderna:** Funciones anónimas (`laburo_anonimo`), iteradores (`para cada ... en`) y módulos (`usar`).

## 🛠️ Instalación y Uso

Fierro está escrito en Rust. Necesitas tener `rustc`, `cargo`, `llvm` y `clang` instalados en tu sistema.

1. Clona el repositorio:
   ```bash
   git clone https://github.com/tu-usuario/fierro-lang.git
   cd fierro-lang
