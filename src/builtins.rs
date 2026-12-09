#![allow(unused_doc_comments)]
// ============================================
// 📋 REGISTRO CENTRAL DE BUILT-INS DEL RUNTIME C
// ============================================
use std::collections::HashMap;
use crate::ast::TipoDato;

pub fn registrar_builtins(
    retornos: &mut HashMap<String, String>,
    parametros: &mut HashMap<String, Vec<String>>,
) {
    macro_rules! builtin {
        ($nombre:expr, $ret:expr, [$($p:expr),*]) => {
            retornos.insert($nombre.to_string(), $ret.to_string());
            parametros.insert($nombre.to_string(), vec![$($p.to_string()),*]);
        };
        ($nombre:expr, $ret:expr) => {
            retornos.insert($nombre.to_string(), $ret.to_string());
            parametros.insert($nombre.to_string(), vec![]);
        };
    }

    // --- I/O básico ---
    builtin!("imprimir_i64", "void", ["i64"]);
    builtin!("imprimir_texto", "void", ["i8*"]);
    builtin!("imprimir_f64", "void", ["double"]);
    builtin!("imprimir_sin_salto", "void", ["i8*"]);
    builtin!("leer_i64", "i64");
    builtin!("leer_f64", "double");

    // --- Archivos ---
    builtin!("leer_archivo", "i8*", ["i8*"]);
    builtin!("escribir_archivo", "i64", ["i8*", "i8*"]);

    // --- Conversiones ---
    builtin!("texto_a_i64", "i64", ["i8*"]);
    builtin!("texto_a_f64", "double", ["i8*"]);
    builtin!("f64_a_texto", "i8*", ["double"]);
    builtin!("i64_a_texto", "i8*", ["i64"]);
    builtin!("f64_a_texto_prec", "i8*", ["double", "i64"]);
    builtin!("texto_temporal", "i8*", ["i8*"]);

    // --- Texto Dinámico ---
    builtin!("td_nuevo", "handle");
    builtin!("td_desde_texto", "handle", ["i8*"]);
    builtin!("td_liberar", "void", ["handle"]);
    builtin!("td_agregar", "void", ["handle", "i8*"]);
    builtin!("td_agregar_char", "void", ["handle", "i64"]);
    builtin!("td_longitud", "i64", ["handle"]);
    builtin!("td_obtener_char", "i64", ["handle", "i64"]);
    builtin!("td_como_texto", "i8*", ["handle"]);
    builtin!("td_buscar", "i64", ["handle", "i8*"]);
    builtin!("td_contiene", "i64", ["handle", "i8*"]);
    builtin!("td_reemplazar", "void", ["handle", "i8*", "i8*"]);
    builtin!("td_substring", "handle", ["handle", "i64", "i64"]);
    builtin!("longitud_texto", "i64", ["i8*"]);

    // --- Listas ---
    builtin!("lista_nueva_i64", "handle");
    builtin!("lista_agregar_i64", "void", ["handle", "i64"]);
    builtin!("lista_obtener_i64", "i64", ["handle", "i64"]);
    builtin!("lista_asignar_i64", "void", ["handle", "i64", "i64"]);
    builtin!("lista_quitar_ultimo", "void", ["handle"]);
    builtin!("lista_longitud_i64", "i64", ["handle"]);
    builtin!("lista_liberar", "void", ["handle"]);

    // --- HashMap ---
    builtin!("mapa_nuevo", "handle");
    builtin!("mapa_liberar", "void", ["handle"]);
    builtin!("mapa_insertar_i64", "void", ["handle", "i8*", "i64"]);
    builtin!("mapa_insertar_texto", "void", ["handle", "i8*", "i8*"]);
    builtin!("mapa_obtener_i64", "i64", ["handle", "i8*"]);
    builtin!("mapa_obtener_texto", "i8*", ["handle", "i8*"]);
    builtin!("mapa_contiene", "i64", ["handle", "i8*"]);
    builtin!("mapa_eliminar", "void", ["handle", "i8*"]);
    builtin!("mapa_tamano", "i64", ["handle"]);
    
    // --- 🔎 HashMap: puentes para serializador JSON nativo (SIN DUPLICADOS) ---
    builtin!("mapa_clave_indice", "i64", ["handle", "i64"]);
    builtin!("mapa_valor_i64_indice", "i64", ["handle", "i64"]);
    builtin!("mapa_valor_tipo", "i64", ["handle", "i8*"]);
    builtin!("ptr_a_texto", "i8*", ["i64"]);

    // --- Matemáticas ---
    builtin!("seno", "double", ["double"]);
    builtin!("coseno", "double", ["double"]);
    builtin!("tangente", "double", ["double"]);
    builtin!("raiz_cuadrada", "double", ["double"]);
    builtin!("potencia", "double", ["double", "double"]);
    builtin!("logaritmo", "double", ["double"]);
    builtin!("redondear", "i64", ["double"]);
    builtin!("valor_absoluto", "double", ["double"]);

    // --- Fecha ---
    builtin!("tiempo_unix", "i64");
    builtin!("fecha_parte", "i64", ["i64", "i64"]);

    // --- Raylib ---
    builtin!("ray_init_window", "void", ["i64", "i64", "i8*"]);
    builtin!("ray_window_should_close", "i64");
    builtin!("ray_begin_drawing", "void");
    builtin!("ray_end_drawing", "void");
    builtin!("ray_clear_background", "void", ["i64", "i64", "i64", "i64"]);
    builtin!("ray_draw_text", "void", ["i8*", "i64", "i64", "i64", "i64", "i64", "i64", "i64"]);
    builtin!("ray_close_window", "void");
    builtin!("ray_draw_rectangle", "void", ["i64", "i64", "i64", "i64", "i64", "i64", "i64", "i64"]);
    builtin!("ray_get_mouse_x", "i64");
    builtin!("ray_get_mouse_y", "i64");
    builtin!("ray_is_mouse_pressed", "i64");
    builtin!("ray_get_key_pressed", "i64");
    builtin!("ray_get_key_pressed_raw", "i64");
    builtin!("ray_get_mouse_wheel", "i64");
    builtin!("ray_is_key_down", "i64", ["i64"]);
    builtin!("ray_is_mouse_button_pressed", "i64", ["i64"]);
    builtin!("ray_is_mouse_button_down", "i64", ["i64"]);
    builtin!("ray_get_char_pressed", "i64");
    builtin!("cargar_fuente_ttf", "i64", ["i8*", "i64"]);
    builtin!("dibujar_texto_fuente", "void", ["i64", "i8*", "i64", "i64", "i64", "i64", "i64", "i64", "i64"]);
    builtin!("medir_texto_fuente", "i64", ["i64", "i8*", "i64"]);
    builtin!("liberar_fuente", "void", ["i64"]);

    // --- Networking ---
    builtin!("crear_socket_tcp", "i64");
    builtin!("conectar_socket", "i64", ["i64", "i8*", "i64"]);
    builtin!("enviar_datos", "i64", ["i64", "i8*"]);
    builtin!("recibir_datos", "i64", ["i64", "i8*", "i64"]);
    builtin!("cerrar_socket", "void", ["i64"]);
    builtin!("crear_buffer", "i8*", ["i64"]);
    builtin!("liberar_buffer", "void", ["i8*"]);
    builtin!("obtener_texto_buffer", "i8*", ["i8*"]);
    builtin!("escuchar_socket", "i64", ["i64"]);
    builtin!("aceptar_conexion", "i64", ["i64"]);

    // --- JSON (Runtime C) ---
    // ⚠️ NOTA: json_a_texto se mantiene por compatibilidad, pero usamos json_serializar (nativo).
    builtin!("json_parse", "handle", ["i8*"]);
    builtin!("json_tipo", "i64", ["handle"]);
    builtin!("json_a_numero", "double", ["handle"]);
    builtin!("json_a_texto", "i8*", ["handle"]);
    builtin!("json_obtener", "handle", ["handle", "i8*"]);
    builtin!("json_indice", "handle", ["handle", "i64"]);
    builtin!("json_longitud", "i64", ["handle"]);
    builtin!("json_liberar", "void", ["handle"]);

    // --- Regex ---
    builtin!("regex_coincide", "i64", ["i8*", "i8*"]);
    builtin!("regex_buscar", "i64", ["i8*", "i8*"]);
    builtin!("regex_es_email", "i64", ["i8*"]);
    builtin!("regex_es_url", "i64", ["i8*"]);
    builtin!("regex_es_telefono", "i64", ["i8*"]);
    builtin!("regex_es_numero", "i64", ["i8*"]);

    // --- Motor de expresiones ---
    builtin!("expresiones_evaluar", "double", ["i8*"]);
    builtin!("expresiones_valida", "i64", ["i8*"]);
    builtin!("expresiones_error", "i8*");
    builtin!("expresiones_a_texto", "i8*", ["i8*"]);
    builtin!("expresiones_modo_grados", "void", ["i64"]);
    builtin!("expresiones_es_grados", "i64");
    builtin!("expresiones_cantidad_tokens", "i64", ["i8*"]);

    // --- Sistema de archivos ---
    builtin!("fs_ruta_actual", "i8*");
    builtin!("fs_existe", "i64", ["i8*"]);
    builtin!("fs_es_carpeta", "i64", ["i8*"]);
    builtin!("fs_crear_carpeta", "i64", ["i8*"]);
    builtin!("fs_listar_directorio", "handle", ["i8*"]);
    builtin!("fs_lista_longitud", "i64", ["handle"]);
    builtin!("fs_lista_nombre", "i8*", ["handle", "i64"]);
    builtin!("fs_lista_liberar", "void", ["handle"]);

    // --- Procesos ---
    builtin!("procesos_ejecutar", "i8*", ["i8*"]);
    builtin!("procesos_codigo_salida", "i64", ["i8*"]);

    // --- Centinela ---
    builtin!("memoria_vivos_textos", "i64");
    builtin!("memoria_vivos_mapas", "i64");
    builtin!("memoria_vivos_listas", "i64");
    builtin!("memoria_vivos_json", "i64");
    builtin!("memoria_bytes_usados", "i64");
    builtin!("memoria_reporte", "void");

    // --- Criptografía ---
    builtin!("crypto_generar_claves", "void", ["i8*", "i8*"]);
    builtin!("crypto_firmar", "void", ["i8*", "i8*", "i64", "i8*"]);
    builtin!("crypto_verificar", "i64", ["i8*", "i8*", "i64", "i8*"]);

    // --- 🎲 Aleatorios ---
    builtin!("aleatoria_semilla", "void", ["i64"]);
    builtin!("aleatoria_entre", "i64", ["i64", "i64"]);
    builtin!("aleatoria_decimal", "double");
}

// ==========================================
// 🔄 CONVERSIÓN DE TIPOS LLVM → TipoDato
// ==========================================
pub fn llvm_a_tipo_dato(tipo: &str) -> TipoDato {
    match tipo {
        "void" => TipoDato::Vacio,
        "i32" => TipoDato::I32,
        "i64" => TipoDato::I64,
        "float" => TipoDato::F32,
        "double" => TipoDato::F64,
        "i8*" => TipoDato::Texto,
        "handle" => TipoDato::I64,
        _ => TipoDato::I64,
    }
}

// ==========================================
// 🔄 CONVERSIÓN DE TIPO "handle" → "i8*"
// ==========================================
pub fn tipo_llvm_real(tipo: &str) -> String {
    if tipo == "handle" {
        "i8*".to_string()
    } else {
        tipo.to_string()
    }
}
