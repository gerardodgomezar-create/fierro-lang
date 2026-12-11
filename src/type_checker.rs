use crate::ast::{ProgramaAST, StmtAST, ExprAST, TipoDato};
use std::collections::HashMap;
// ============================================
// TYPE CHECKER SEMÁNTICO — FASE 1 + 2A + BOOLEANOS + ERRORES
// ============================================
pub struct TypeChecker  {
scopes: Vec <HashMap <String, TipoDato > >,
funciones: HashMap <String, (Vec <TipoDato >, TipoDato) >,
builtins_retorno: HashMap <String, TipoDato >,
builtins_params: HashMap <String, Vec <TipoDato > >,
struct_layouts: HashMap <String, Vec <(String, TipoDato) > >,
tipo_retorno_actual: Option <TipoDato >,
funcion_actual: Option <String >,
errores: Vec <String >,
// 🆕 Contador de profundidad de bucles (para validar romper/continuar)
profundidad_loop: usize,
}
impl TypeChecker {
pub fn nuevo() -> Self {
// 🎯 REFACTORIZADO: delega el registro a builtins.rs
let mut retornos_str: HashMap<String, String> = HashMap::new();
let mut params_str: HashMap<String, Vec<String>> = HashMap::new();
crate::builtins::registrar_builtins(&mut retornos_str, &mut params_str);
    let mut builtins_retorno_final: HashMap<String, TipoDato> = HashMap::new();
     for (nombre, ret) in &retornos_str {
         builtins_retorno_final.insert(nombre.clone(), crate::builtins::llvm_a_tipo_dato(ret));
     }
     let mut builtins_params_final: HashMap<String, Vec<TipoDato>> = HashMap::new();
     for (nombre, params) in &params_str {
         let params_tipo: Vec<TipoDato> = params.iter()
             .map(|p| crate::builtins::llvm_a_tipo_dato(p))
             .collect();
         builtins_params_final.insert(nombre.clone(), params_tipo);
     }
     TypeChecker {
         scopes: Vec::new(),
         funciones: HashMap::new(),
         builtins_retorno: builtins_retorno_final,
         builtins_params: builtins_params_final,
         struct_layouts: HashMap::new(),
         tipo_retorno_actual: None,
         funcion_actual: None,
         errores: Vec::new(),
         profundidad_loop: 0,
     }
 }
 fn push_scope(&mut self) { self.scopes.push(HashMap::new()); }
 fn pop_scope(&mut self) { self.scopes.pop(); }
 fn buscar_variable(&self, nombre: &str) -> Option<TipoDato> {
     for scope in self.scopes.iter().rev() {
         if let Some(t) = scope.get(nombre) { return Some(t.clone()); }
     }
     None
 }
 fn existe_en_scope_actual(&self, nombre: &str) -> bool {
     self.scopes.last().map_or(false, |s| s.contains_key(nombre))
 }
 fn declarar_variable(&mut self, nombre: &str, tipo: TipoDato) {
     if let Some(scope) = self.scopes.last_mut() {
         scope.insert(nombre.to_string(), tipo);
     }
 }
 fn buscar_funcion(&self, nombre: &str) -> Option<(Vec<TipoDato>, TipoDato)> {
     if let Some(f) = self.funciones.get(nombre) { return Some(f.clone()); }
     if let Some(ret) = self.builtins_retorno.get(nombre) {
         let params = self.builtins_params.get(nombre).cloned().unwrap_or_default();
         return Some((params, ret.clone()));
     }
     None
 }
 // ✅ FIX: Ahora reconoce Intentar como bloque cerrado
 fn es_bloque_cerrado(stmts: &[StmtAST]) -> bool {
     if stmts.is_empty() { return false; }
     match stmts.last().unwrap() {
         StmtAST::Devolver(_) | StmtAST::Lanzar(_) => true,
         // 🆕 Romper y continuar también cierran el flujo
         StmtAST::Romper | StmtAST::Continuar => true,
         StmtAST::Si { entonces, sino, .. } => {
             let ent = Self::es_bloque_cerrado(entonces);
             let sin = sino.as_ref().map_or(false, |s| Self::es_bloque_cerrado(s));
             ent && sin
         }
         StmtAST::Segun { casos, default, .. } => {
             let todos = casos.iter().all(|(_, b)| Self::es_bloque_cerrado(b));
             let def = default.as_ref().map_or(false, |(_, b)| Self::es_bloque_cerrado(b));
             todos && def
         }
         // 🆕 Intentar es cerrado si el cuerpo es cerrado O todos los atrapadores son cerrados
         StmtAST::Intentar { cuerpo, atrapadores } => {
             let cuerpo_cerrado = Self::es_bloque_cerrado(cuerpo);
             let todos_atrapadores_cerrados = atrapadores.iter().all(|a| Self::es_bloque_cerrado(&a.cuerpo));
             cuerpo_cerrado || todos_atrapadores_cerrados
         }
         _ => false,
     }
 }
 pub fn verificar_programa(&mut self, programa: &ProgramaAST) -> Result<(), Vec<String>> {
     // Primera pasada: registrar firmas
     for func in &programa.funciones {
         match func {
             StmtAST::Funcion { nombre, parametros, tipo_retorno, .. } => {
                 if self.funciones.contains_key(nombre) {
                     self.agregar_error(format!("Función '{}' ya está definida", nombre));
                 }
                 let params: Vec<TipoDato> = parametros.iter().map(|(_, t)| t.clone()).collect();
                 self.funciones.insert(nombre.clone(), (params, tipo_retorno.clone()));
             }
             StmtAST::FuncionExterna { nombre, parametros, tipo_retorno } => {
                 let params: Vec<TipoDato> = parametros.iter().map(|(_, t)| t.clone()).collect();
                 self.funciones.insert(nombre.clone(), (params, tipo_retorno.clone()));
             }
             StmtAST::Estructura { nombre, campos } => {
                 let layout: Vec<(String, TipoDato)> = campos.iter().map(|(c, t)| (c.clone(), t.clone())).collect();
                 self.struct_layouts.insert(nombre.clone(), layout);
             }
             _ => {}
         }
     }
     // Segunda pasada: verificar cuerpos
     for func in &programa.funciones {
         if let StmtAST::Funcion { nombre, parametros, tipo_retorno, cuerpo } = func {
             self.funcion_actual = Some(nombre.clone());
             self.tipo_retorno_actual = Some(tipo_retorno.clone());
             self.scopes.clear();
             self.push_scope();
             self.profundidad_loop = 0;
             let mut vistos: HashMap<String, usize> = HashMap::new();
             for (param_name, param_type) in parametros {
                 if let Some(_prev_idx) = vistos.get(param_name) {
                     self.agregar_error(format!("Parámetro '{}' duplicado en función '{}'", param_name, nombre));
                 } else {
                     vistos.insert(param_name.clone(), vistos.len());
                     self.declarar_variable(param_name, param_type.clone());
                 }
             }
             for stmt in cuerpo { self.verificar_stmt(stmt); }
             if !matches!(tipo_retorno, TipoDato::Vacio) {
                 if !Self::es_bloque_cerrado(cuerpo) {
                     self.agregar_error(format!("La función '{}' debe devolver un valor en todas sus rutas (retorna '{}')", nombre, self.nombre_tipo(tipo_retorno)));
                 }
             }
             self.scopes.clear();
             self.funcion_actual = None;
             self.tipo_retorno_actual = None;
             self.profundidad_loop = 0;
         }
     }
     if self.errores.is_empty() { Ok(()) } else { Err(self.errores.clone()) }
 }
 fn agregar_error(&mut self, mensaje: String) {
     let func = self.funcion_actual.as_deref().unwrap_or("(global)");
     self.errores.push(format!("❌ [en {}] {}", func, mensaje));
 }
 fn verificar_stmt(&mut self, stmt: &StmtAST) {
     match stmt {
         StmtAST::Declaracion { nombre, tipo, valor } => {
             if matches!(tipo, TipoDato::Vacio) {
                 self.agregar_error(format!("No se puede declarar variable '{}' de tipo 'vacio'", nombre));
             }
             if self.existe_en_scope_actual(nombre) {
                 self.agregar_error(format!("Variable '{}' ya declarada en este ámbito", nombre));
             }
             if let Some(valor_expr) = valor {
                 let tipo_valor = self.inferir_tipo_expr(valor_expr);
                 if !self.tipos_compatibles(tipo, &tipo_valor) {
                     self.agregar_error(format!("No se puede asignar '{}' a variable '{}' de tipo '{}'", self.nombre_tipo(&tipo_valor), nombre, self.nombre_tipo(tipo)));
                 }
                 self.declarar_variable(nombre, tipo.clone());
             } else {
                 self.declarar_variable(nombre, tipo.clone());
             }
         }
         StmtAST::Asignacion { nombre, valor } => {
             if let Some(tipo_var) = self.buscar_variable(nombre) {
                 if matches!(tipo_var, TipoDato::Vacio) {
                     self.agregar_error(format!("No se puede asignar a variable '{}' de tipo 'vacio'", nombre));
                 }
                 let tipo_valor = self.inferir_tipo_expr(valor);
                 if !self.tipos_compatibles(&tipo_var, &tipo_valor) {
                     self.agregar_error(format!("No se puede asignar '{}' a variable '{}' de tipo '{}'", self.nombre_tipo(&tipo_valor), nombre, self.nombre_tipo(&tipo_var)));
                 }
             } else {
                 self.agregar_error(format!("Variable '{}' no declarada (¿faltó 'crear'?)", nombre));
             }
         }
         StmtAST::AsignacionIndice { nombre, indice, valor } => {
             if let Some(tipo_var) = self.buscar_variable(nombre) {
                 if let TipoDato::ArregloFijo(tipo_elem, _) = &tipo_var {
                     let tipo_idx = self.inferir_tipo_expr(indice);
                     if !self.es_entero(&tipo_idx) {
                         self.agregar_error(format!("Índice de array debe ser entero, encontrado '{}'", self.nombre_tipo(&tipo_idx)));
                     }
                     let tipo_valor = self.inferir_tipo_expr(valor);
                     if !self.tipos_compatibles(tipo_elem, &tipo_valor) {
                         self.agregar_error(format!("No se puede asignar '{}' a array '{}' de tipo '{}'", self.nombre_tipo(&tipo_valor), nombre, self.nombre_tipo(tipo_elem)));
                     }
                 } else {
                     self.agregar_error(format!("'{}' no es un array, no se puede indexar", nombre));
                 }
             } else {
                 self.agregar_error(format!("Variable '{}' no declarada", nombre));
             }
         }
         StmtAST::AsignacionMiembro { objeto, miembro, valor } => {
             let tipo_obj = self.inferir_tipo_expr(objeto);
             if let TipoDato::Personalizado(struct_name) = &tipo_obj {
                 let layout_cloned = self.struct_layouts.get(struct_name).cloned();
                 if let Some(layout) = layout_cloned {
                     if let Some((_, tipo_campo)) = layout.iter().find(|(c, _)| c == miembro) {
                         let tipo_campo_cloned = tipo_campo.clone();
                         let tipo_valor = self.inferir_tipo_expr(valor);
                         if !self.tipos_compatibles(&tipo_campo_cloned, &tipo_valor) {
                             self.agregar_error(format!("No se puede asignar '{}' al miembro '{}' de tipo '{}'", self.nombre_tipo(&tipo_valor), miembro, self.nombre_tipo(&tipo_campo_cloned)));
                         }
                     } else {
                         self.agregar_error(format!("El struct '{}' no tiene el miembro '{}'", struct_name, miembro));
                     }
                 }
             } else {
                 let _ = self.inferir_tipo_expr(valor);
             }
         }
         StmtAST::Devolver(expr) => {
             if let Some(tipo_retorno) = self.tipo_retorno_actual.clone() {
                 if matches!(tipo_retorno, TipoDato::Vacio) {
                     if !matches!(expr, ExprAST::Nada) {
                         self.agregar_error("No se puede devolver un valor desde una función 'vacio'".to_string());
                     }
                 } else {
                     let tipo_valor = self.inferir_tipo_expr(expr);
                     if !self.tipos_compatibles(&tipo_retorno, &tipo_valor) {
                         self.agregar_error(format!("No se puede devolver '{}' de una función que retorna '{}'", self.nombre_tipo(&tipo_valor), self.nombre_tipo(&tipo_retorno)));
                     }
                 }
             }
         }
         StmtAST::Si { condicion, entonces, sino } => {
             let tipo_cond = self.inferir_tipo_expr(condicion);
             // 🆕 Acepta numérico, booleano u opcional
             if !self.es_numerico(&tipo_cond) && !self.es_booleano(&tipo_cond) && !matches!(tipo_cond, TipoDato::Opcional(_)) {
                 self.agregar_error(format!("Condición del 'si' debe ser numérica, booleana u opcional, encontrado '{}'", self.nombre_tipo(&tipo_cond)));
             }
             self.push_scope();
             for s in entonces { self.verificar_stmt(s); }
             self.pop_scope();
             if let Some(sino_stmts) = sino {
                 self.push_scope();
                 for s in sino_stmts { self.verificar_stmt(s); }
                 self.pop_scope();
             }
         }
         StmtAST::Mientras { condicion, cuerpo } => {
             let tipo_cond = self.inferir_tipo_expr(condicion);
             // 🆕 Acepta numérico o booleano
             if !self.es_numerico(&tipo_cond) && !self.es_booleano(&tipo_cond) {
                 self.agregar_error(format!("Condición del 'mientras' debe ser numérica o booleana, encontrado '{}'", self.nombre_tipo(&tipo_cond)));
             }
             self.push_scope();
             self.profundidad_loop += 1;
             for s in cuerpo { self.verificar_stmt(s); }
             self.profundidad_loop -= 1;
             self.pop_scope();
         }
         StmtAST::DesdeHasta { variable, inicio, fin, cuerpo } => {
             let tipo_inicio = self.inferir_tipo_expr(inicio);
             let tipo_fin = self.inferir_tipo_expr(fin);
             if !self.es_entero(&tipo_inicio) {
                 self.agregar_error(format!("Inicio del 'desde' debe ser entero, encontrado '{}'", self.nombre_tipo(&tipo_inicio)));
             }
             if !self.es_entero(&tipo_fin) {
                 self.agregar_error(format!("Fin del 'hasta' debe ser entero, encontrado '{}'", self.nombre_tipo(&tipo_fin)));
             }
             self.push_scope();
             self.declarar_variable(variable, TipoDato::I64);
             self.profundidad_loop += 1;
             for s in cuerpo { self.verificar_stmt(s); }
             self.profundidad_loop -= 1;
             self.pop_scope();
         }
         StmtAST::Segun { valor, casos, default } => {
             let _ = self.inferir_tipo_expr(valor);
             for (_, cuerpo) in casos {
                 self.push_scope();
                 for s in cuerpo { self.verificar_stmt(s); }
                 self.pop_scope();
             }
             if let Some((_, cuerpo)) = default {
                 self.push_scope();
                 for s in cuerpo { self.verificar_stmt(s); }
                 self.pop_scope();
             }
         }
         StmtAST::ParaCada { variable, iterable, cuerpo } => {
             let tipo_iter = self.inferir_tipo_expr(iterable);
             let tipo_elem = match &tipo_iter {
                 TipoDato::Lista(inner) => *inner.clone(),
                 TipoDato::ArregloFijo(inner, _) => *inner.clone(),
                 _ => {
                     self.agregar_error(format!("'para cada' requiere lista o arreglo, encontrado '{}'", self.nombre_tipo(&tipo_iter)));
                     TipoDato::I64
                 }
             };
             self.push_scope();
             self.declarar_variable(variable, tipo_elem);
             self.profundidad_loop += 1;
             for s in cuerpo { self.verificar_stmt(s); }
             self.profundidad_loop -= 1;
             self.pop_scope();
         }
         // 🆕 INTENTAR con múltiples ATRAPADORES TIPADOS
         StmtAST::Intentar { cuerpo, atrapadores } => {
             self.push_scope();
             for s in cuerpo { self.verificar_stmt(s); }
             self.pop_scope();
             // Verificar cada atrapador con su variable tipada
             for atr in atrapadores {
                 self.push_scope();
                 self.declarar_variable(&atr.variable, atr.tipo.clone());
                 for s in &atr.cuerpo { self.verificar_stmt(s); }
                 self.pop_scope();
             }
         }
         StmtAST::Lanzar(expr) => { let _ = self.inferir_tipo_expr(expr); }
         StmtAST::Expresion(expr) => { let _ = self.inferir_tipo_expr(expr); }
         StmtAST::Probar { cuerpo, .. } => {
             self.push_scope();
             for s in cuerpo { self.verificar_stmt(s); }
             self.pop_scope();
         }
         StmtAST::Afirmar(cond) => {
             let tipo_cond = self.inferir_tipo_expr(cond);
             // 🆕 Acepta numérico o booleano
             if !self.es_numerico(&tipo_cond) && !self.es_booleano(&tipo_cond) {
                 self.agregar_error(format!("Condición de 'afirmar' debe ser numérica o booleana, encontrado '{}'", self.nombre_tipo(&tipo_cond)));
             }
         }
         StmtAST::Romper => {
             if self.profundidad_loop == 0 {
                 self.agregar_error("'romper' solo puede usarse dentro de un bucle (mientras, desde/hasta, para cada)".to_string());
             }
         }
         StmtAST::Continuar => {
             if self.profundidad_loop == 0 {
                 self.agregar_error("'continuar' solo puede usarse dentro de un bucle (mientras, desde/hasta, para cada)".to_string());
             }
         }
         _ => {}
     }
 }
 fn inferir_tipo_expr(&mut self, expr: &ExprAST) -> TipoDato {
     match expr {
         ExprAST::Entero(_) => TipoDato::I64,
         ExprAST::Flotante(_) => TipoDato::F64,
         ExprAST::Texto(_) => TipoDato::Texto,
         ExprAST::Booleano(_) => TipoDato::Booleano,  // 🆕
         ExprAST::Nada => TipoDato::Vacio,
         ExprAST::Identificador(id) => {
             if let Some(tipo) = self.buscar_variable(id) { return tipo; }
             // ✅ FIX 1: Reportar error si el identificador no existe
             self.agregar_error(format!("Identificador '{}' no declarado", id));
             TipoDato::I64
         }
         ExprAST::Negacion(interna) => {
             let tipo_interno = self.inferir_tipo_expr(interna);
             if !self.es_numerico(&tipo_interno) {
                 self.agregar_error(format!("Operador '-' unario requiere operando numérico, encontrado '{}'", self.nombre_tipo(&tipo_interno)));
             }
             tipo_interno
         }
         ExprAST::Binaria { izq, op, der } => {
             let tipo_izq = self.inferir_tipo_expr(izq);
             let tipo_der = self.inferir_tipo_expr(der);
             match op.as_str() {
                 "==" | "!=" | "<" | ">" | "<=" | ">=" => {
                     if !self.comparables(&tipo_izq, &tipo_der) {
                         self.agregar_error(format!("No se puede comparar '{}' con '{}'", self.nombre_tipo(&tipo_izq), self.nombre_tipo(&tipo_der)));
                     }
                     // 🆕 Comparación entre booleanos devuelve booleano
                     if self.es_booleano(&tipo_izq) && self.es_booleano(&tipo_der) {
                         TipoDato::Booleano
                     } else {
                         TipoDato::I64
                     }
                 }
                 "+" | "-" | "*" | "/" | "%" => {
                     if !self.es_numerico(&tipo_izq) || !self.es_numerico(&tipo_der) {
                         self.agregar_error(format!("Operador '{}' requiere operandos numéricos, encontrado '{}' {} '{}'", op, self.nombre_tipo(&tipo_izq), op, self.nombre_tipo(&tipo_der)));
                     }
                     if self.es_flotante(&tipo_izq) || self.es_flotante(&tipo_der) { TipoDato::F64 }
                     else if self.es_i32(&tipo_izq) || self.es_i32(&tipo_der) { TipoDato::I64 }
                     else { tipo_izq }
                 }
                 // 🆕 Operadores lógicos: aceptan booleanos O enteros (0/1)
                 "&" | "|" | "^" => {
                     let izq_valido = self.es_entero(&tipo_izq) || self.es_booleano(&tipo_izq);
                     let der_valido = self.es_entero(&tipo_der) || self.es_booleano(&tipo_der);
                     if !izq_valido || !der_valido {
                         self.agregar_error(format!("Operador '{}' requiere operandos enteros o booleanos, encontrado '{}' {} '{}'", op, self.nombre_tipo(&tipo_izq), op, self.nombre_tipo(&tipo_der)));
                     }
                     // Si ambos son booleanos, el resultado es booleano
                     if self.es_booleano(&tipo_izq) && self.es_booleano(&tipo_der) {
                         TipoDato::Booleano
                     } else if self.es_i32(&tipo_izq) || self.es_i32(&tipo_der) {
                         TipoDato::I64
                     } else {
                         tipo_izq
                     }
                 }
                 "<<" | ">>" | "<<<" | ">>>" => {
                     if !self.es_entero(&tipo_izq) || !self.es_entero(&tipo_der) {
                         self.agregar_error(format!("Operador de desplazamiento '{}' requiere operandos enteros, encontrado '{}' {} '{}'", op, self.nombre_tipo(&tipo_izq), op, self.nombre_tipo(&tipo_der)));
                     }
                     if self.es_i32(&tipo_izq) || self.es_i32(&tipo_der) { TipoDato::I64 }
                     else { tipo_izq }
                 }
                 _ => tipo_izq,
             }
         }
         ExprAST::NoBitwise(interna) => {
             let tipo_int = self.inferir_tipo_expr(interna);
             // 🆕 Acepta enteros o booleanos
             if !self.es_entero(&tipo_int) && !self.es_booleano(&tipo_int) {
                 self.agregar_error(format!("Operador '~' requiere operando entero o booleano, encontrado '{}'", self.nombre_tipo(&tipo_int)));
             }
             if self.es_booleano(&tipo_int) { TipoDato::Booleano }
             else if self.es_i32(&tipo_int) { TipoDato::I64 }
             else { tipo_int }
         }
         ExprAST::LlamadaFuncion { nombre, argumentos } => {
             if let Some((params, retorno)) = self.buscar_funcion(nombre) {
                 // ✅ FIX 2: Validar cantidad y tipos de argumentos
                 if argumentos.len() != params.len() {
                     self.agregar_error(format!("Función '{}' espera {} argumentos, pero se pasaron {}", nombre, params.len(), argumentos.len()));
                 } else {
                     for (i, arg) in argumentos.iter().enumerate() {
                         let tipo_arg = self.inferir_tipo_expr(arg);
                         let tipo_esperado = &params[i];
                         if !self.tipos_compatibles(tipo_esperado, &tipo_arg) {
                             self.agregar_error(format!("Argumento {} de '{}' debe ser '{}', encontrado '{}'", i + 1, nombre, self.nombre_tipo(tipo_esperado), self.nombre_tipo(&tipo_arg)));
                         }
                     }
                 }
                 retorno
             } else {
                 // ✅ FIX 2: Reportar error si la función no existe
                 self.agregar_error(format!("Función '{}' no existe (no está definida ni es builtin del runtime)", nombre));
                 TipoDato::I64
             }
         }
         ExprAST::AccesoMiembro { objeto, miembro } => {
             let tipo_obj = self.inferir_tipo_expr(objeto);
             if let TipoDato::Personalizado(struct_name) = &tipo_obj {
                 let layout_cloned = self.struct_layouts.get(struct_name).cloned();
                 if let Some(layout) = layout_cloned {
                     if let Some((_, tipo_campo)) = layout.iter().find(|(c, _)| c == miembro) {
                         return tipo_campo.clone();
                     }
                     self.agregar_error(format!("El struct '{}' no tiene el miembro '{}'", struct_name, miembro));
                     return TipoDato::I64;
                 }
                 self.agregar_error(format!("Struct '{}' desconocido", struct_name));
                 return TipoDato::I64;
             }
             self.agregar_error(format!("No se puede acceder a miembro '{}' de un valor de tipo '{}'", miembro, self.nombre_tipo(&tipo_obj)));
             TipoDato::I64
         }
         ExprAST::Indexar { objeto, indice } => {
             let tipo_obj = self.inferir_tipo_expr(objeto);
             let tipo_idx = self.inferir_tipo_expr(indice);
             if !self.es_entero(&tipo_idx) {
                 self.agregar_error(format!("Índice debe ser entero, encontrado '{}'", self.nombre_tipo(&tipo_idx)));
             }
             match &tipo_obj {
                 TipoDato::ArregloFijo(tipo_elem, _) => *tipo_elem.clone(),
                 TipoDato::Lista(tipo_elem) => *tipo_elem.clone(),
                 _ => {
                     self.agregar_error(format!("No se puede indexar un valor de tipo '{}'", self.nombre_tipo(&tipo_obj)));
                     TipoDato::I64
                 }
             }
         }
         ExprAST::Lista(elementos) => {
             if elementos.is_empty() { return TipoDato::Lista(Box::new(TipoDato::I64)); }
             let primer_tipo = self.inferir_tipo_expr(&elementos[0]);
             for elem in elementos.iter().skip(1) {
                 let t = self.inferir_tipo_expr(elem);
                 if !self.tipos_compatibles(&primer_tipo, &t) {
                     self.agregar_error(format!("Lista heterogénea: se esperaba '{}' pero se encontró '{}'", self.nombre_tipo(&primer_tipo), self.nombre_tipo(&t)));
                 }
             }
             TipoDato::Lista(Box::new(primer_tipo))
         }
         ExprAST::LaburoAnonimo { tipo_retorno, .. } => tipo_retorno.clone(),
         // 🆕 Propagar: el tipo resultante es el tipo interno de quizas T
         ExprAST::Propagar(interna) => {
             let tipo_interno = self.inferir_tipo_expr(interna);
             if let TipoDato::Opcional(inner) = tipo_interno {
                 *inner
             } else {
                 self.agregar_error(format!("El operador '?' solo puede usarse con valores de tipo 'quizas T', encontrado '{}'", self.nombre_tipo(&tipo_interno)));
                 tipo_interno
             }
         }
     }
 }
 // ==========================================
 // ✅ FIX APLICADO: Soporte completo para Opcional
 // ==========================================
 fn tipos_compatibles(&self, esperado: &TipoDato, actual: &TipoDato) -> bool {
     // Igualdad exacta
     if esperado == actual { return true; }
     // Vacio es compatible con todo (para nada/void)
     if matches!(esperado, TipoDato::Vacio) || matches!(actual, TipoDato::Vacio) { return true; }
     // 🆕 OPCIONAL: auto-boxing (T → quizas<T>)
     if let TipoDato::Opcional(inner) = esperado {
         // quizas<T> acepta T directamente (auto-boxing)
         if self.tipos_compatibles(inner, actual) { return true; }
         // quizas<T1> acepta quizas<T2> si T1 compatible con T2
         if let TipoDato::Opcional(inner2) = actual {
             return self.tipos_compatibles(inner, inner2);
         }
     }
     // Enteros compatibles entre sí
     if matches!((esperado, actual), 
         (TipoDato::I64, TipoDato::I32) | (TipoDato::I32, TipoDato::I64) | 
         (TipoDato::I64, TipoDato::U64) | (TipoDato::U64, TipoDato::I64)) { return true; }
     // Flotantes compatibles entre sí
     if matches!((esperado, actual), 
         (TipoDato::F32, TipoDato::F64) | (TipoDato::F64, TipoDato::F32)) { return true; }
     // Flotante acepta entero
     if self.es_flotante(esperado) && self.es_entero(actual) { return true; }
     // Entero NO acepta flotante (pérdida de precisión)
     if self.es_entero(esperado) && self.es_flotante(actual) { return false; }
     // Booleano compatible consigo mismo
     if matches!((esperado, actual), (TipoDato::Booleano, TipoDato::Booleano)) { return true; }
     // Booleano puede recibir entero (0/1)
     if matches!(esperado, TipoDato::Booleano) && self.es_entero(actual) { return true; }
     if matches!(actual, TipoDato::Booleano) && self.es_entero(esperado) { return true; }
     // Arreglos fijos
     if let (TipoDato::ArregloFijo(t1, s1), TipoDato::ArregloFijo(t2, s2)) = (esperado, actual) { 
         return s1 == s2 && self.tipos_compatibles(t1, t2); 
     }
     // Tipos personalizados
     if let (TipoDato::Personalizado(n1), TipoDato::Personalizado(n2)) = (esperado, actual) { 
         return n1 == n2; 
     }
     // Listas
     if let (TipoDato::Lista(i1), TipoDato::Lista(i2)) = (esperado, actual) { 
         return self.tipos_compatibles(i1, i2); 
     }
     false
 }
 fn comparables(&self, a: &TipoDato, b: &TipoDato) -> bool {
     if self.es_numerico(a) && self.es_numerico(b) { return true; }
     if matches!(a, TipoDato::Texto) && matches!(b, TipoDato::Texto) { return true; }
     // 🆕 Booleanos son comparables entre sí
     if self.es_booleano(a) && self.es_booleano(b) { return true; }
     // 🆕 Booleano comparable con entero (0/1)
     if self.es_booleano(a) && self.es_entero(b) { return true; }
     if self.es_entero(a) && self.es_booleano(b) { return true; }
     a == b
 }
 fn es_numerico(&self, tipo: &TipoDato) -> bool {
     matches!(tipo, TipoDato::I32 | TipoDato::I64 | TipoDato::U64 | TipoDato::F32 | TipoDato::F64)
 }
 fn es_entero(&self, tipo: &TipoDato) -> bool {
     matches!(tipo, TipoDato::I32 | TipoDato::I64 | TipoDato::U64)
 }
 fn es_flotante(&self, tipo: &TipoDato) -> bool {
     matches!(tipo, TipoDato::F32 | TipoDato::F64)
 }
 fn es_i32(&self, tipo: &TipoDato) -> bool {
     matches!(tipo, TipoDato::I32)
 }
 // 🆕 Helper para detectar tipo booleano
 fn es_booleano(&self, tipo: &TipoDato) -> bool {
     matches!(tipo, TipoDato::Booleano)
 }
 fn nombre_tipo(&self, tipo: &TipoDato) -> String {
     match tipo {
         TipoDato::I32 => "i32".to_string(),
         TipoDato::I64 => "i64".to_string(),
         TipoDato::U64 => "u64".to_string(),
         TipoDato::F32 => "f32".to_string(),
         TipoDato::F64 => "f64".to_string(),
         TipoDato::Texto => "texto".to_string(),
         TipoDato::Vacio => "vacio".to_string(),
         TipoDato::Booleano => "booleano".to_string(),  // 🆕
         TipoDato::Personalizado(nombre) => nombre.clone(),
         TipoDato::Opcional(inner) => format!("quizas {}", self.nombre_tipo(inner)),
         TipoDato::Lista(inner) => format!("Lista<{}>", self.nombre_tipo(inner)),
         TipoDato::ArregloFijo(inner, tamano) => format!("[{}, {}]", self.nombre_tipo(inner), tamano),
     }
 }
}
