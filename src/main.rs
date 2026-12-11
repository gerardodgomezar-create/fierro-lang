// ==========================================
// 🚀 FIERRO LANG - COMPILADOR PRINCIPAL
// ==========================================
// Punto de entrada del compilador.
// Coordina las fases: Lexer → Parser → TypeChecker → Codegen → LLVM → Ejecutable.
// Con optimización LLVM integrada (-O2).
// Todo en español latino nativo.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::collections::HashSet;

mod ast;
mod lexer;
mod parser;
mod codegen;
mod type_checker;
mod builtins;

use lexer::Lexer;
use parser::Parser;
use codegen::GeneradorCodigoLLVM;
use type_checker::TypeChecker;

// ==========================================
// 📦 PREPROCESADOR DE MÓDULOS (MEJORADO)
// ==========================================
// Resuelve las directivas 'usar "modulo"' de forma recursiva,
// evitando duplicados y buscando en:
//   1. Ruta relativa al archivo fuente
//   2. Directorio actual de trabajo
//   3. 🆕 src/std/ (librería estándar de Fierro)
// Si el nombre no tiene extensión .fi, se agrega automáticamente.
// ==========================================
fn preprocesar(codigo: &str, ruta_base: &Path, importados: &mut HashSet<PathBuf>) -> String {
    let mut resultado = String::new();
    
    for linea in codigo.lines() {
        let linea_trim = linea.trim();
        
        // Detectar directiva 'usar "modulo"'
        if linea_trim.starts_with("usar ") && linea_trim.ends_with('"') {
            if let (Some(inicio), Some(fin)) = (linea_trim.find('"'), linea_trim.rfind('"')) {
                if inicio < fin {
                    let nombre_modulo = &linea_trim[inicio + 1..fin];
                    
                    // 🆕 Si no tiene extensión .fi, agregarla automáticamente
                    let nombre_con_ext = if nombre_modulo.ends_with(".fi") {
                        nombre_modulo.to_string()
                    } else {
                        format!("{}.fi", nombre_modulo)
                    };
                    
                    // Buscar el archivo en múltiples ubicaciones (en orden de prioridad)
                    let mut ruta_completa = None;
                    let mut rutas_probadas: Vec<PathBuf> = Vec::new();
                    
                    // 1. Ruta relativa al archivo actual
                    let ruta_relativa = ruta_base.join(&nombre_con_ext);
                    rutas_probadas.push(ruta_relativa.clone());
                    if ruta_relativa.exists() {
                        ruta_completa = Some(ruta_relativa);
                    }
                    
                    // 2. Desde el directorio actual de trabajo
                    if ruta_completa.is_none() {
                        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                        let ruta_cwd = cwd.join(&nombre_con_ext);
                        rutas_probadas.push(ruta_cwd.clone());
                        if ruta_cwd.exists() {
                            ruta_completa = Some(ruta_cwd);
                        }
                    }
                    
                    // 3. 🆕 En la librería estándar src/std/
                    if ruta_completa.is_none() {
                        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                        let ruta_std = cwd.join("src").join("std").join(&nombre_con_ext);
                        rutas_probadas.push(ruta_std.clone());
                        if ruta_std.exists() {
                            ruta_completa = Some(ruta_std);
                        }
                    }
                    
                    match ruta_completa {
                        Some(ruta) => {
                            let ruta_canonica = ruta.canonicalize().unwrap_or(ruta.clone());
                            
                            // ✅ CORREGIDO: Solo advertir si es un ciclo real, no un módulo compartido
                            if importados.contains(&ruta_canonica) {
                                // Silencioso: el módulo ya fue cargado, no es un error
                                // Solo sería un ciclo si estuviéramos dentro del proceso de carga de ese mismo módulo
                                continue;
                            }
                            
                            importados.insert(ruta_canonica);
                            
                            // Leer y preprocesar recursivamente el módulo
                            if let Ok(contenido) = fs::read_to_string(&ruta) {
                                let nueva_base = ruta.parent().unwrap_or(Path::new(".")).to_path_buf();
                                resultado.push_str(&preprocesar(&contenido, &nueva_base, importados));
                                resultado.push('\n');
                            } else {
                                eprintln!("❌ Error: No se pudo leer el módulo '{}'", nombre_modulo);
                                std::process::exit(1);
                            }
                        }
                        None => {
                            eprintln!("❌ Error: No se encontró el módulo '{}'", nombre_modulo);
                            eprintln!("   Buscado en:");
                            for (i, ruta) in rutas_probadas.iter().enumerate() {
                                let descripcion = match i {
                                    0 => "relativo al archivo",
                                    1 => "raíz del proyecto",
                                    2 => "librería estándar (src/std/)",
                                    _ => "ubicación desconocida",
                                };
                                eprintln!("   {} - {} ({})", i + 1, ruta.display(), descripcion);
                            }
                            std::process::exit(1);
                        }
                    }
                    continue;
                }
            }
        }
        
        resultado.push_str(linea);
        resultado.push('\n');
    }
    
    resultado
}

// ==========================================
// 🚀 PUNTO DE ENTRADA PRINCIPAL
// ==========================================
fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Validar argumentos de línea de comandos
    if args.len() < 3 {
        println!("Uso: fierro-lang <build|run> <archivo.fi> [--sin-opt]");
        println!("  --sin-opt   Desactiva la optimización LLVM (útil para debug)");
        return;
    }
    
    let comando = &args[1];
    let archivo = &args[2];
    let sin_optimizacion = args.contains(&"--sin-opt".to_string());
    
    if comando != "build" && comando != "run" {
        println!("Comando desconocido. Usá 'build' o 'run'.");
        return;
    }
    
    let ruta_archivo = Path::new(archivo);
    let ruta_base = ruta_archivo.parent().unwrap_or(Path::new(".")).to_path_buf();
    
    // ==========================================
    // 📖 LECTURA DEL ARCHIVO FUENTE
    // ==========================================
    let codigo_crudo = match fs::read_to_string(ruta_archivo) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ Error al leer '{}': {}", archivo, e);
            std::process::exit(1);
        }
    };
    
    // ==========================================
    // 🔗 PREPROCESAMIENTO (resolución de 'usar')
    // ==========================================
    let mut importados = HashSet::new();
    let codigo = preprocesar(&codigo_crudo, &ruta_base, &mut importados);
    
    println!("🔍 Iniciando Fierro Compiler...");
    
    // ==========================================
    // 🔤 FASE 1: ANÁLISIS LÉXICO
    // ==========================================
    let mut lexer = Lexer::nuevo(&codigo);
    let tokens = lexer.tokenizar_todo();
    println!("   ✔ Lexer: {} tokens", tokens.len());
    
    // ==========================================
    // 🌳 FASE 2: ANÁLISIS SINTÁCTICO (PARSER)
    // ==========================================
    let mut parser = Parser::nuevo(tokens);
    let programa = parser.parsear();
    println!("   ✔ Parser: {} funciones", programa.funciones.len());
    
    // ==========================================
    // 🛡️ FASE 3: VERIFICACIÓN DE TIPOS
    // ==========================================
    let mut type_checker = TypeChecker::nuevo();
    if let Err(errores) = type_checker.verificar_programa(&programa) {
        eprintln!("\n❌ ERRORES DE TIPO DETECTADOS:");
        for error in &errores {
            eprintln!("   {}", error);
        }
        eprintln!("\n   Total: {} error(es)", errores.len());
        std::process::exit(1);
    }
    println!("   ✔ Type Checker: tipos verificados");
    
    // ==========================================
    // ⚙️ FASE 4: GENERACIÓN DE CÓDIGO LLVM IR
    // ==========================================
    let mut codegen = GeneradorCodigoLLVM::nuevo();
    let ir_codigo = codegen.generar(&programa);
    println!("   ✔ Codegen: {} bytes de LLVM IR", ir_codigo.len());
    
    // ==========================================
    // 📁 PREPARACIÓN DE RUTAS DE SALIDA
    // ==========================================
    let base_name = ruta_archivo.file_stem().unwrap().to_str().unwrap();
    let parent_dir = ruta_archivo.parent().unwrap_or(Path::new("."));
    let ir_path = parent_dir.join("output.ll");
    let ir_opt_path = parent_dir.join("output.opt.ll");
    let obj_path = parent_dir.join(format!("{}.o", base_name));
    let out_exec = parent_dir.join(base_name);
    let stdlib_c = Path::new("src/fierro_std.c");
    let stdlib_obj = Path::new("src/fierro_std.o");
    
    // ==========================================
    // 🔨 COMPILACIÓN DE LA LIBRERÍA ESTÁNDAR
    // ==========================================
    if stdlib_c.exists() {
        println!("⚙️  Compilando Librería Estándar (fierro_std)...");
        let std_status = Command::new("clang")
            .args(&["-c", stdlib_c.to_str().unwrap(), "-o", stdlib_obj.to_str().unwrap()])
            .status();
        if !std_status.as_ref().map(|s| s.success()).unwrap_or(false) {
            eprintln!("❌ Error al compilar la librería estándar");
            std::process::exit(1);
        }
    }
    
    // ==========================================
    // 💾 ESCRITURA DEL LLVM IR (sin optimizar)
    // ==========================================
    if let Err(e) = codegen.guardar_archivo(ir_path.to_str().unwrap(), &ir_codigo) {
        eprintln!("❌ Error al escribir LLVM IR: {}", e);
        std::process::exit(1);
    }
    
    println!("\n--- 📜 CÓDIGO LLVM IR GENERADO ---");
    println!("{}", ir_codigo);
    println!("----------------------------------\n");
    
    // ==========================================
    // ⚡ FASE 5: OPTIMIZACIÓN LLVM (opt -O2)
    // ==========================================
    let ir_final_path;
    if sin_optimizacion {
        println!("⚠️  Optimización desactivada (--sin-opt)");
        ir_final_path = ir_path.clone();
    } else {
        println!("⚡ Optimizando con LLVM opt -O2...");
        let opt_status = Command::new("opt")
            .args(&[
                "-O2",
                ir_path.to_str().unwrap(),
                "-o",
                ir_opt_path.to_str().unwrap(),
            ])
            .status();
        if opt_status.as_ref().map(|s| s.success()).unwrap_or(false) {
            println!("   ✔ Optimización completada");
            ir_final_path = ir_opt_path.clone();
        } else {
            eprintln!("⚠️  Advertencia: opt no disponible, usando IR sin optimizar");
            eprintln!("   Instalá LLVM tools: sudo apt install llvm");
            ir_final_path = ir_path.clone();
        }
    }
    
    // ==========================================
    // 🏗️ FASE 6: COMPILACIÓN A CÓDIGO OBJETO (llc)
    // ==========================================
    println!("⚙️  Compilando a objeto (llc)...");
    let llc_status = Command::new("llc")
        .args(&[
            "-filetype=obj",
            "-relocation-model=pic",
            ir_final_path.to_str().unwrap(),
            "-o",
            obj_path.to_str().unwrap(),
        ])
        .status();
    if !llc_status.as_ref().map(|s| s.success()).unwrap_or(false) {
        eprintln!("❌ Error en llc");
        std::process::exit(1);
    }
    
    // ==========================================
    // 🔗 FASE 7: ENLAZADO FINAL (clang)
    // ==========================================
    println!("⚙️  Enlazando (clang)...");
    let mut link_args = vec![
        "-fPIE".to_string(),
        "-pie".to_string(),
        obj_path.to_str().unwrap().to_string(),
        "-o".to_string(),
        out_exec.to_str().unwrap().to_string(),
    ];
    
    // Agregar la librería estándar si existe
    if stdlib_obj.exists() {
        link_args.push(stdlib_obj.to_str().unwrap().to_string());
    }
    
    // Bibliotecas del sistema (Raylib, OpenGL, etc.)
    link_args.extend_from_slice(&[
        "-lraylib".to_string(),
        "-lGL".to_string(),
        "-lm".to_string(),
        "-lpthread".to_string(),
        "-ldl".to_string(),
        "-lrt".to_string(),
        "-lX11".to_string(),
    ]);
    
    let clang_status = Command::new("clang")
        .args(&link_args)
        .status();
    if !clang_status.as_ref().map(|s| s.success()).unwrap_or(false) {
        eprintln!("❌ Error en clang");
        std::process::exit(1);
    }
    
    println!("🚀 ¡Éxito: {}!", out_exec.display());
    
    // ==========================================
    // ▶️ EJECUCIÓN DEL PROGRAMA (si se pidió 'run')
    // ==========================================
    if comando == "run" {
        println!("▶️  Ejecutando...\n");
        let _ = Command::new(out_exec.to_str().unwrap()).status();
    }
    
    // ==========================================
    // 🧹 LIMPIEZA DE ARCHIVOS TEMPORALES
    // ==========================================
    let _ = fs::remove_file(ir_path);
    let _ = fs::remove_file(ir_opt_path);
    let _ = fs::remove_file(obj_path);
    println!("✅ Proceso finalizado.");
}
