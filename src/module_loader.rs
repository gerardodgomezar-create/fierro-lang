use std::fs;
use std::path::Path;

pub fn cargar_modulo(nombre: &str) -> Result<String, String> {
    let ruta = format!("src/std/{}.fi", nombre);
    
    if !Path::new(&ruta).exists() {
        return Err(format!("Módulo '{}' no encontrado en {}", nombre, ruta));
    }
    
    fs::read_to_string(&ruta)
        .map_err(|e| format!("Error al leer módulo '{}': {}", nombre, e))
}

pub fn preprocesar_usar(codigo: &str) -> Result<String, String> {
    let mut resultado = String::new();
    let mut modulos_cargados = std::collections::HashSet::new();
    
    for linea in codigo.lines() {
        let linea_trim = linea.trim();
        
        if linea_trim.starts_with("usar \"") && linea_trim.ends_with("\";") {
            let nombre = &linea_trim[6..linea_trim.len()-2];
            
            if modulos_cargados.contains(nombre) {
                continue; // Ya cargado, saltar
            }
            
            let contenido_modulo = cargar_modulo(nombre)?;
            resultado.push_str(&contenido_modulo);
            resultado.push('\n');
            modulos_cargados.insert(nombre.to_string());
        } else {
            resultado.push_str(linea);
            resultado.push('\n');
        }
    }
    
    Ok(resultado)
}
