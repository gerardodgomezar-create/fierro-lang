use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

/// Extrae los nombres de módulos que un archivo importa (sentencias `usar "..."`)
fn extraer_dependencias(codigo: &str) -> Vec<String> {
    let mut deps = Vec::new();
    for linea in codigo.lines() {
        let linea_trim = linea.trim();
        if linea_trim.starts_with("usar \"") && linea_trim.ends_with('"') {
            // Extraer el nombre entre comillas
            let nombre = &linea_trim[6..linea_trim.len() - 1];
            deps.push(nombre.to_string());
        }
    }
    deps
}

/// Carga el contenido de un módulo desde src/std/
fn cargar_modulo(nombre: &str) -> Result<String, String> {
    let ruta = format!("src/std/{}.fi", nombre);
    if !Path::new(&ruta).exists() {
        return Err(format!("Módulo '{}' no encontrado en {}", nombre, ruta));
    }
    fs::read_to_string(&ruta)
        .map_err(|e| format!("Error al leer módulo '{}': {}", nombre, e))
}

/// Construye el grafo de dependencias de todos los módulos involucrados
fn construir_grafo(
    modulo_inicial: &str,
    grafo: &mut HashMap<String, Vec<String>>,
    visitados: &mut HashSet<String>,
) -> Result<(), String> {
    if visitados.contains(modulo_inicial) {
        return Ok(());
    }
    visitados.insert(modulo_inicial.to_string());

    let contenido = cargar_modulo(modulo_inicial)?;
    let deps = extraer_dependencias(&contenido);
    grafo.insert(modulo_inicial.to_string(), deps.clone());

    for dep in &deps {
        construir_grafo(dep, grafo, visitados)?;
    }
    Ok(())
}

/// Detecta ciclos en el grafo usando DFS con 3 colores (blanco/gris/negro)
fn detectar_ciclos(grafo: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut ciclos = Vec::new();
    let mut color: HashMap<&str, u8> = HashMap::new(); // 0=blanco, 1=gris, 2=black

    for nodo in grafo.keys() {
        color.insert(nodo.as_str(), 0);
    }

    fn dfs(
        nodo: &str,
        grafo: &HashMap<String, Vec<String>>,
        color: &mut HashMap<&str, u8>,
        ciclos: &mut Vec<String>,
        ruta: &mut Vec<String>,
    ) {
        color.insert(nodo, 1); // Gris: en proceso
        ruta.push(nodo.to_string());

        if let Some(vecinos) = grafo.get(nodo) {
            for vecino in vecinos {
                match color.get(vecino.as_str()).copied().unwrap_or(0) {
                    0 => dfs(vecino, grafo, color, ciclos, ruta),
                    1 => {
                        // Ciclo detectado
                        let ciclo_str = ruta.join(" → ");
                        ciclos.push(format!("Ciclo detectado: {}", ciclo_str));
                    }
                    2 => {} // Negro: ya procesado, sin ciclo
                }
            }
        }

        color.insert(nodo, 2); // Negro: procesado
        ruta.pop();
    }

    for nodo in grafo.keys() {
        if color.get(nodo.as_str()).copied().unwrap_or(0) == 0 {
            let mut ruta = Vec::new();
            dfs(nodo, grafo, &mut color, &mut ciclos, &mut ruta);
        }
    }

    ciclos
}

/// Orden topológico: devuelve los módulos en orden de carga (dependencias primero)
fn orden_topologico(grafo: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut orden = Vec::new();
    let mut visitados = HashSet::new();

    fn dfs(
        nodo: &str,
        grafo: &HashMap<String, Vec<String>>,
        visitados: &mut HashSet<String>,
        orden: &mut Vec<String>,
    ) {
        if visitados.contains(nodo) {
            return;
        }
        visitados.insert(nodo.to_string());

        if let Some(vecinos) = grafo.get(nodo) {
            for vecino in vecinos {
                dfs(vecino, grafo, visitados, orden);
            }
        }
        orden.push(nodo.to_string());
    }

    for nodo in grafo.keys() {
        dfs(nodo, grafo, &mut visitados, &mut orden);
    }

    orden
}

/// Función principal: preprocessa un archivo resolviendo TODAS sus dependencias
pub fn preprocessar(codigo: &str, modulo_raiz: &str) -> Result<String, String> {
    // 1. Construir grafo de dependencias
    let mut grafo = HashMap::new();
    let mut visitados = HashSet::new();
    construir_grafo(modulo_raiz, &mut grafo, &mut visitados)?;

    // 2. Detectar ciclos
    let ciclos = detectar_ciclos(&grafo);
    for ciclo in &ciclos {
        eprintln!("⚠️  {}", ciclo);
    }

    // 3. Obtener orden de carga (dependencias primero)
    let orden = orden_topologico(&grafo);

    // 4. Cargar módulos en orden
    let mut resultado = String::new();
    for modulo in &orden {
        let contenido = cargar_modulo(modulo)?;
        resultado.push_str(&contenido);
        resultado.push('\n');
        resultado.push('\n');
    }

    // 5. Agregar el código del archivo raíz (sin sus sentencias `usar`)
    for linea in codigo.lines() {
        let linea_trim = linea.trim();
        if !(linea_trim.starts_with("usar \"") && linea_trim.ends_with('"')) {
            resultado.push_str(linea);
            resultado.push('\n');
        }
    }

    Ok(resultado)
}

/// Versión simple para compatibilidad (solo carga un módulo)
pub fn cargar_modulo_simple(nombre: &str) -> Result<String, String> {
    cargar_modulo(nombre)
}
