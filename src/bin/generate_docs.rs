// src/bin/generate_docs.rs
// ============================================
// 📚 GENERADOR DE DOCUMENTACIÓN DE FIERRO (NIVEL 2)
// ============================================
// Lee src/builtins.rs, extrae los comentarios /// y genera docs/builtins.md.
// ============================================

use regex::Regex;
use std::fs;
use std::path::Path;

fn main() {
    let builtins_path = "src/builtins.rs";
    let docs_dir = "docs";
    let output_path = format!("{}/builtins.md", docs_dir);

    if !Path::new(builtins_path).exists() {
        eprintln!("❌ Error: No se encontró {}. Asegurate de ejecutar esto desde la raíz del proyecto.", builtins_path);
        return;
    }

    if !Path::new(docs_dir).exists() {
        fs::create_dir_all(docs_dir).expect("❌ Error al crear la carpeta docs/");
    }

    let content = fs::read_to_string(builtins_path).expect("❌ Error al leer builtins.rs");

    // Regex mejorada: captura bloques de comentarios /// (Grupo 1) y luego el builtin! (Grupos 2, 3, 4)
    let re = Regex::new(
        r#"(?m)^(?:(?:\s*///\s*(.*)(?:\r?\n))+)?\s*builtin!\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*(?:,\s*\[([^\]]*)\])?\s*\)"#
    ).expect("❌ Error al compilar la expresión regular");

    let mut md_content = String::new();
    md_content.push_str("# 📚 Documentación de Builtins de Fierro\n\n");
    md_content.push_str("> ⚠️ **Nota:** Este documento se genera automáticamente a partir de `src/builtins.rs`.\n");
    md_content.push_str("> Para mejorar una descripción, agrega comentarios `///` justo encima de la función en `builtins.rs`.\n\n");
    
    md_content.push_str("## 📋 Índice de Funciones del Runtime\n\n");
    md_content.push_str("| Función | Retorno | Parámetros | Descripción |\n");
    md_content.push_str("|---------|---------|------------|-------------|\n");

    let mut count = 0;
    for cap in re.captures_iter(&content) {
        let comments_opt = cap.get(1);
        let name = cap.get(2).unwrap().as_str();
        let ret_type = cap.get(3).unwrap().as_str();
        let params_opt = cap.get(4);
        
        let description = match comments_opt {
            Some(c) => {
                // Unir múltiples líneas de comentarios /// y convertirlas en saltos de línea HTML para Markdown
                c.as_str().replace("\n", "<br>").replace("\r", "").trim().to_string()
            }
            None => String::from("Función nativa del runtime en C."),
        };

        let params = match params_opt {
            Some(p) => {
                let p_str = p.as_str().trim();
                if p_str.is_empty() {
                    String::from("*ninguno*")
                } else {
                    p_str.split(',')
                        .map(|s| format!("`{}`", s.trim()))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            }
            None => String::from("*ninguno*"),
        };

        md_content.push_str(&format!(
            "| `{}` | `{}` | {} | {} |\n",
            name, ret_type, params, description
        ));
        count += 1;
    }

    md_content.push_str(&format!("\n---\n*Generado automáticamente. Total de funciones documentadas: **{}***\n", count));

    fs::write(&output_path, md_content).expect("❌ Error al escribir docs/builtins.md");
    
    println!("✅ ¡Éxito! Documentación generada en: {}", output_path);
    println!("📊 Se documentaron {} funciones del runtime con descripciones detalladas.", count);
}
