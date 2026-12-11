use crate::ast::{ProgramaAST, StmtAST, ExprAST, TipoDato};
use crate::builtins;
use std::collections::HashSet;
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
pub struct GeneradorCodigoLLVM {
buffer: String,
contador_temp: usize,
contador_str: usize,
constantes_globales: String,
extern_retornos: HashMap <String, String >,
extern_parametros: HashMap <String, Vec <String > >,
tipo_retorno_actual: String,
tipo_retorno_ast: Option <TipoDato >,
variables_locales: HashMap <String, String >,
variables_tipos: HashMap <String, TipoDato >,
struct_layouts: HashMap <String, Vec <(String, String, usize) > >,
struct_sizes: HashMap <String, usize >,
try_stack: Vec <String >,
contador_anonimo: usize,
canary_var: Option <String >,
declaradas: HashSet <String >,
loop_stack: Vec <(String, String, String) >,
}
impl GeneradorCodigoLLVM {
pub fn nuevo() -> Self {
let mut extern_retornos = HashMap::new();
let mut extern_parametros = HashMap::new();
builtins::registrar_builtins(&mut extern_retornos, &mut extern_parametros);
GeneradorCodigoLLVM {
buffer: String::new(),
contador_temp: 0,
contador_str: 0,
constantes_globales: String::new(),
extern_retornos,
extern_parametros,
tipo_retorno_actual: "void".to_string(),
tipo_retorno_ast: None,
variables_locales: HashMap::new(),
variables_tipos: HashMap::new(),
struct_layouts: HashMap::new(),
struct_sizes: HashMap::new(),
try_stack: Vec::new(),
contador_anonimo: 0,
canary_var: None,
declaradas: HashSet::new(),
loop_stack: Vec::new(),
}
}
fn nuevo_temp(&mut self) -> String {
     self.contador_temp += 1;
     format!("%t{}", self.contador_temp)
 }
 fn declarar_funcion(&mut self, buffer: &mut String, ret: &str, nombre: &str, params: &[String]) {
     if self.declaradas.contains(nombre) { return; }
     self.declaradas.insert(nombre.to_string());
     let ret_llvm = builtins::tipo_llvm_real(ret);
     let params_llvm: Vec<String> = params.iter().map(|p| builtins::tipo_llvm_real(p)).collect();
     buffer.push_str(&format!("declare {} @{}({})\n", ret_llvm, nombre, params_llvm.join(", ")));
 }
 fn convertir_valor(&mut self, valor: &str, tipo_actual: &str, tipo_destino: &str) -> String {
     if tipo_actual == tipo_destino { return valor.to_string(); }
     let es_temp = valor.starts_with('%');
     let es_literal_i64 = !es_temp && !valor.contains(' ') && (valor.parse::<i64>().is_ok() || valor == "null");
     if tipo_destino == "i8*" && (tipo_actual == "i64" || es_literal_i64) {
         let t = self.nuevo_temp();
         self.buffer.push_str(&format!("  {} = inttoptr i64 {} to i8*\n", t, valor));
         return t;
     }
     if tipo_destino == "i64" && tipo_actual == "i8*" && es_temp {
         let t = self.nuevo_temp();
         self.buffer.push_str(&format!("  {} = ptrtoint i8* {} to i64\n", t, valor));
         return t;
     }
     valor.to_string()
 }
 fn es_bloque_cerrado(stmts: &[StmtAST]) -> bool {
     if stmts.is_empty() { return false; }
     match stmts.last().unwrap() {
         StmtAST::Devolver(_) | StmtAST::Lanzar(_) => true,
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
         _ => false,
     }
 }
 fn tipo_a_llvm(t: &TipoDato) -> String {
     match t {
         TipoDato::I32 => "i32".to_string(),
         TipoDato::I64 => "i64".to_string(),
         TipoDato::U64 => "i64".to_string(),
         TipoDato::F32 => "float".to_string(),
         TipoDato::F64 => "double".to_string(),
         TipoDato::Texto => "i8*".to_string(),
         TipoDato::Vacio => "void".to_string(),
         TipoDato::Booleano => "i64".to_string(),
         TipoDato::Personalizado(_) => "i8*".to_string(),
         TipoDato::Opcional(inner) => format!("{{ i1, {} }}", Self::tipo_a_llvm(inner)),
         TipoDato::Lista(_) => "i8*".to_string(),
         TipoDato::ArregloFijo(tipo_interno, tamano) => {
             format!("[{} x {}]", tamano, Self::tipo_a_llvm(tipo_interno))
         }
     }
 }
 fn tipo_a_llvm_param(t: &TipoDato) -> String {
     match t {
         TipoDato::ArregloFijo(tipo_interno, tamano) => {
             format!("[{} x {}]*", tamano, Self::tipo_a_llvm(tipo_interno))
         }
         _ => Self::tipo_a_llvm(t),
     }
 }
 fn tipo_size(t: &TipoDato) -> usize {
     match t {
         TipoDato::I32 | TipoDato::F32 => 4,
         _ => 8,
     }
 }
 fn codigo_tipo_error(t: &TipoDato) -> i64 {
     match t {
         TipoDato::Vacio => 0,
         TipoDato::Booleano => 1,
         TipoDato::I32 | TipoDato::I64 | TipoDato::U64 => 2,
         TipoDato::F32 | TipoDato::F64 => 3,
         TipoDato::Texto => 4,
         _ => 5,
     }
 }
 fn llvm_str_a_tipo_dato(s: &str) -> TipoDato {
     if s.starts_with("{ i1, ") {
         let inner = s.trim_start_matches("{ i1, ").trim_end_matches(" }");
         let inner_tipo = match inner {
             "i64" => TipoDato::I64,
             "i32" => TipoDato::I32,
             "double" => TipoDato::F64,
             "float" => TipoDato::F32,
             "i8*" => TipoDato::Texto,
             _ => TipoDato::I64,
         };
         TipoDato::Opcional(Box::new(inner_tipo))
     } else {
         match s {
             "i32" => TipoDato::I32,
             "i64" => TipoDato::I64,
             "float" => TipoDato::F32,
             "double" => TipoDato::F64,
             "i8*" => TipoDato::Texto,
             "void" => TipoDato::Vacio,
             "handle" => TipoDato::I64,
             _ => TipoDato::I64,
         }
     }
 }
 fn inferir_tipo_expr(&self, expr: &ExprAST) -> TipoDato {
     match expr {
         ExprAST::Entero(_) => TipoDato::I64,
         ExprAST::Flotante(_) => TipoDato::F64,
         ExprAST::Texto(_) => TipoDato::Texto,
         ExprAST::Booleano(_) => TipoDato::Booleano,
         ExprAST::Identificador(id) => {
             self.variables_tipos.get(id).cloned().unwrap_or(TipoDato::I64)
         }
         ExprAST::Binaria { izq, der, op } => {
             let ti = self.inferir_tipo_expr(izq);
             let td = self.inferir_tipo_expr(der);
             if matches!(op.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=") {
                 if matches!(ti, TipoDato::Booleano) && matches!(td, TipoDato::Booleano) {
                     return TipoDato::Booleano;
                 }
                 return TipoDato::I64;
             }
             if matches!(op.as_str(), "&" | "|" | "^") {
                 if matches!(ti, TipoDato::Booleano) && matches!(td, TipoDato::Booleano) {
                     return TipoDato::Booleano;
                 }
             }
             if matches!(ti, TipoDato::F64) || matches!(td, TipoDato::F64) { TipoDato::F64 }
             else if matches!(ti, TipoDato::F32) || matches!(td, TipoDato::F32) { TipoDato::F32 }
             else { ti }
         }
         ExprAST::NoBitwise(interna) => {
             let t = self.inferir_tipo_expr(interna);
             if matches!(t, TipoDato::Booleano) { TipoDato::Booleano } else { t }
         }
         ExprAST::Negacion(interna) => self.inferir_tipo_expr(interna),
         ExprAST::LlamadaFuncion { nombre, .. } => {
             if let Some(ret_str) = self.extern_retornos.get(nombre) {
                 Self::llvm_str_a_tipo_dato(ret_str)
             } else { 
                 TipoDato::I64 
             }
         }
         ExprAST::AccesoMiembro { objeto, miembro } => {
             if let ExprAST::Identificador(obj_name) = objeto.as_ref() {
                 if let Some(tipo_obj) = self.variables_tipos.get(obj_name) {
                     if let TipoDato::Personalizado(struct_name) = tipo_obj {
                         if let Some(layout) = self.struct_layouts.get(struct_name) {
                             for (campo, tipo_campo_str, _) in layout {
                                 if campo == miembro {
                                     return match tipo_campo_str.as_str() {
                                         "i32" => TipoDato::I32,
                                         "i64" => TipoDato::I64,
                                         "float" => TipoDato::F32,
                                         "double" => TipoDato::F64,
                                         "i8*" => TipoDato::Texto,
                                         _ => TipoDato::I64,
                                     };
                                 }
                             }
                         }
                     }
                 }
             }
             TipoDato::I64
         }
         ExprAST::Nada => TipoDato::Vacio,
         ExprAST::Lista(_) => TipoDato::Lista(Box::new(TipoDato::I64)),
         ExprAST::Indexar { objeto, .. } => {
             if let ExprAST::Identificador(nombre) = objeto.as_ref() {
                 if let Some(tipo_var) = self.variables_tipos.get(nombre) {
                     if let TipoDato::ArregloFijo(tipo_interno, _) = tipo_var {
                         return *tipo_interno.clone();
                     }
                     if let TipoDato::Lista(tipo_interno) = tipo_var {
                         return *tipo_interno.clone();
                     }
                 }
             }
             TipoDato::I64
         }
         ExprAST::LaburoAnonimo { tipo_retorno, .. } => tipo_retorno.clone(),
         ExprAST::Propagar(interna) => {
             let t = self.inferir_tipo_expr(interna);
             if let TipoDato::Opcional(inner) = t { *inner } else { t }
         }
     }
 }
 fn generar_bounds_check(&mut self, indice: &str, tamano: usize) -> String {
     let id = self.contador_temp;
     self.contador_temp += 2;
     let lbl_ok = format!("bounds_ok_{}", id);
     let lbl_fail = format!("bounds_fail_{}", id);
     let cmp = self.nuevo_temp();
     self.buffer.push_str(&format!("  {} = icmp ult i64 {}, {}\n", cmp, indice, tamano));
     self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n", cmp, lbl_ok, lbl_fail));
     self.buffer.push_str(&format!("{}:\n", lbl_fail));
     self.buffer.push_str(&format!("  call void @__fierro_panic_bounds(i64 {}, i64 {})\n", indice, tamano));
     self.buffer.push_str("  unreachable\n");
     self.buffer.push_str(&format!("{}:\n", lbl_ok));
     lbl_ok
 }
 fn generar_canary_prologue(&mut self) {
     let canary_ptr = self.nuevo_temp();
     self.buffer.push_str(&format!("  {} = alloca i64, align 8\n", canary_ptr));
     let canary_val = self.nuevo_temp();
     self.buffer.push_str(&format!("  {} = call i64 @__fierro_canary_get()\n", canary_val));
     self.buffer.push_str(&format!("  store i64 {}, i64* {}\n", canary_val, canary_ptr));
     self.canary_var = Some(canary_ptr);
 }
 fn generar_canary_epilogue(&mut self) {
     if let Some(canary_ptr) = &self.canary_var.clone() {
         let saved_val = self.nuevo_temp();
         self.buffer.push_str(&format!("  {} = load i64, i64* {}\n", saved_val, canary_ptr));
         self.buffer.push_str(&format!("  call void @__fierro_canary_check(i64 {})\n", saved_val));
     }
 }
 fn es_opcional(&self, expr: &ExprAST) -> bool {
     match expr {
         ExprAST::Identificador(id) => self.variables_tipos.get(id).map_or(false, |t| matches!(t, TipoDato::Opcional(_))),
         ExprAST::LlamadaFuncion { nombre, .. } => self.extern_retornos.get(nombre).map_or(false, |t| t.starts_with("{ i1,")),
         _ => false,
     }
 }
 fn emitir_guardar_error(&mut self, expr: &ExprAST) {
     let v = self.compilar_expr(expr);
     let tipo = self.inferir_tipo_expr(expr);
     let v_i64 = match &tipo {
         TipoDato::Texto => {
             let t = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = ptrtoint i8* {} to i64\n", t, v));
             t
         }
         TipoDato::F64 => {
             let t = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = bitcast double {} to i64\n", t, v));
             t
         }
         TipoDato::F32 => {
             let t = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = bitcast float {} to i64\n", t, v));
             t
         }
         _ => v.clone(),
     };
     self.buffer.push_str(&format!("  store i64 {}, i64* @__fierro_err_valor\n", v_i64));
     self.buffer.push_str(&format!("  store i64 {}, i64* @__fierro_err_tipo\n", Self::codigo_tipo_error(&tipo)));
     self.buffer.push_str("  store i1 true, i1* @__fierro_err\n");
 }
 pub fn generar(&mut self, programa: &ProgramaAST) -> String {
     let mut buffer_externs = String::new();
     buffer_externs.push_str("; --- FIERRO LANG: CÓDIGO LLVM IR ---\n");
     buffer_externs.push_str("target triple = \"x86_64-pc-linux-gnu\"\n\n");
     buffer_externs.push_str("@__fierro_err = global i1 false\n");
     buffer_externs.push_str("@__fierro_err_valor = global i64 0\n");
     buffer_externs.push_str("@__fierro_err_tipo = global i64 0\n\n");
     let builtins_a_declarar: Vec<(String, String, Vec<String>)> = self.extern_retornos.iter()
         .map(|(nombre, ret)| {
             let params = self.extern_parametros.get(nombre).cloned().unwrap_or_default();
             (nombre.clone(), ret.clone(), params)
         })
         .collect();
     for (nombre, ret, params) in &builtins_a_declarar {
         self.declarar_funcion(&mut buffer_externs, ret, nombre, params);
     }
     self.declarar_funcion(&mut buffer_externs, "i64", "llvm.fshl.i64", &["i64".to_string(), "i64".to_string(), "i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "i64", "llvm.fshr.i64", &["i64".to_string(), "i64".to_string(), "i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "void", "__fierro_test_start", &["i8*".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "void", "__fierro_assert", &["i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "void", "__fierro_test_end", &[]);
     self.declarar_funcion(&mut buffer_externs, "void", "__fierro_panic_bounds", &["i64".to_string(), "i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "void", "__fierro_canary_init", &[]);
     self.declarar_funcion(&mut buffer_externs, "i64", "__fierro_canary_get", &[]);
     self.declarar_funcion(&mut buffer_externs, "void", "__fierro_canary_check", &["i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "i64", "__fierro_add_i64", &["i64".to_string(), "i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "i64", "__fierro_sub_i64", &["i64".to_string(), "i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "i64", "__fierro_mul_i64", &["i64".to_string(), "i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "i64", "__fierro_div_i64", &["i64".to_string(), "i64".to_string()]);
     self.declarar_funcion(&mut buffer_externs, "i64", "__fierro_neg_i64", &["i64".to_string()]);
     buffer_externs.push_str("\n");
     for func in &programa.funciones {
         match func {
             StmtAST::FuncionExterna { nombre, parametros, tipo_retorno } => {
                 let ret = Self::tipo_a_llvm(tipo_retorno);
                 self.extern_retornos.insert(nombre.clone(), ret.to_string());
                 let params: Vec<String> = parametros.iter().map(|(_, t)| Self::tipo_a_llvm_param(t)).collect();
                 self.extern_parametros.insert(nombre.clone(), params.clone());
                 self.declarar_funcion(&mut buffer_externs, &ret, nombre, &params);
             }
             StmtAST::Funcion { nombre, parametros, tipo_retorno, .. } => {
                 let ret = Self::tipo_a_llvm(tipo_retorno);
                 self.extern_retornos.insert(nombre.clone(), ret.to_string());
                 let params: Vec<String> = parametros.iter().map(|(_, t)| Self::tipo_a_llvm_param(t)).collect();
                 self.extern_parametros.insert(nombre.clone(), params.clone());
             }
             StmtAST::Estructura { nombre, campos } => {
                 let mut offset = 0;
                 let mut layout = Vec::new();
                 for (campo, tipo) in campos {
                     let size = Self::tipo_size(tipo);
                     layout.push((campo.clone(), Self::tipo_a_llvm(tipo), offset));
                     offset += size;
                 }
                 self.struct_layouts.insert(nombre.clone(), layout);
                 self.struct_sizes.insert(nombre.clone(), offset);
             }
             _ => {}
         }
     }
     buffer_externs.push_str("\n");
     let mut buffer_cuerpo = String::new();
     for func in &programa.funciones {
         if let StmtAST::Funcion { nombre, parametros, cuerpo, tipo_retorno } = func {
             let nombre_llvm = if nombre == "inicio" { "main" } else { nombre };
             let ret = Self::tipo_a_llvm(tipo_retorno);
             self.tipo_retorno_actual = ret.to_string();
             self.tipo_retorno_ast = Some(tipo_retorno.clone());
             self.variables_locales.clear();
             self.variables_tipos.clear();
             self.buffer.clear();
             self.try_stack.clear();
             self.loop_stack.clear();
             self.canary_var = None;
             if nombre_llvm == "main" {
                 self.buffer.push_str("  call void @__fierro_canary_init()\n");
             }
             let mut args_ir = Vec::new();
             for (i, (param_name, param_type)) in parametros.iter().enumerate() {
                 let llvm_type = Self::tipo_a_llvm_param(param_type);
                 let arg_name = format!("%arg{}", i);
                 args_ir.push(format!("{} {}", llvm_type, arg_name));
                 if matches!(param_type, TipoDato::Personalizado(_) | TipoDato::ArregloFijo(_, _)) {
                     self.variables_locales.insert(param_name.clone(), arg_name);
                     self.variables_tipos.insert(param_name.clone(), param_type.clone());
                 } else {
                     let ptr = self.nuevo_temp();
                     self.buffer.push_str(&format!("  {} = alloca {}, align 8\n", ptr, llvm_type));
                     self.buffer.push_str(&format!("  store {} {}, {}* {}\n", llvm_type, arg_name, llvm_type, ptr));
                     self.variables_locales.insert(param_name.clone(), ptr);
                     self.variables_tipos.insert(param_name.clone(), param_type.clone());
                 }
             }
             self.generar_canary_prologue();
             buffer_cuerpo.push_str(&format!("define {} @{}({}) {{\nentry:\n", ret, nombre_llvm, args_ir.join(", ")));
             for stmt in cuerpo { self.compilar_stmt(stmt); }
             buffer_cuerpo.push_str(&self.buffer);
             let ultima = self.buffer.lines().last().unwrap_or("");
             if !ultima.trim().starts_with("ret ") && !ultima.trim().starts_with("unreachable") && !ultima.trim().starts_with("br label") {
                 self.generar_canary_epilogue();
                 if ret == "void" {
                     buffer_cuerpo.push_str("  ret void\n");
                 } else if let Some(TipoDato::Opcional(inner)) = &self.tipo_retorno_ast {
                     let inner_type = Self::tipo_a_llvm(inner);
                     let default_val = if inner_type == "i8*" { "null" } else { "0" };
                     buffer_cuerpo.push_str(&format!("  ret {} {{ i1 false, {} {} }}\n", ret, inner_type, default_val));
                 } else if ret == "i8*" {
                     buffer_cuerpo.push_str("  ret i8* null\n");
                 } else {
                     buffer_cuerpo.push_str(&format!("  ret {} 0\n", ret));
                 }
             }
             buffer_cuerpo.push_str("}\n\n");
         }
     }
     format!("{}{}\n{}", buffer_externs, self.constantes_globales, buffer_cuerpo)
 }
 fn compilar_stmt(&mut self, stmt: &StmtAST) {
     match stmt {
         StmtAST::Declaracion { nombre, tipo, valor } => {
             if let TipoDato::Personalizado(struct_name) = tipo {
                 let size_val = self.struct_sizes.get(struct_name).cloned().unwrap_or(8);
                 let ptr = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = alloca i8, i64 {}, align 8\n", ptr, size_val));
                 self.variables_locales.insert(nombre.clone(), ptr);
                 self.variables_tipos.insert(nombre.clone(), tipo.clone());
                 if let Some(val) = valor { let _ = self.compilar_expr(val); }
                 return;
             }
             let mut tipo_llvm = Self::tipo_a_llvm(tipo);
             if matches!(tipo, TipoDato::Vacio) {
                 if let Some(ExprAST::LaburoAnonimo { .. }) = valor { tipo_llvm = "i8*".to_string(); }
             }
             let ptr = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = alloca {}, align 8\n", ptr, tipo_llvm));
             self.variables_locales.insert(nombre.clone(), ptr.clone());
             self.variables_tipos.insert(nombre.clone(), tipo.clone());
             if let Some(val) = valor {
                 if let ExprAST::Nada = val {
                     self.buffer.push_str(&format!("  store {} zeroinitializer, {}* {}\n", tipo_llvm, tipo_llvm, ptr));
                 } else {
                     let v = self.compilar_expr(val);
                     let tipo_val = self.inferir_tipo_expr(val);
                     let llvm_val = Self::tipo_a_llvm_param(&tipo_val);
                     let v_final = self.convertir_valor(&v, &llvm_val, &tipo_llvm);
                     self.buffer.push_str(&format!("  store {} {}, {}* {}\n", tipo_llvm, v_final, tipo_llvm, ptr));
                 }
             } else if tipo_llvm != "void" {
                 self.buffer.push_str(&format!("  store {} zeroinitializer, {}* {}\n", tipo_llvm, tipo_llvm, ptr));
             }
         }
         StmtAST::Asignacion { nombre, valor } => {
             if let Some(ptr) = self.variables_locales.get(nombre).cloned() {
                 let t = self.variables_tipos.get(nombre).cloned().unwrap_or(TipoDato::I64);
                 let tipo_llvm = Self::tipo_a_llvm(&t);
                 let v = self.compilar_expr(valor);
                 let tipo_val = self.inferir_tipo_expr(valor);
                 let llvm_val = Self::tipo_a_llvm_param(&tipo_val);
                 let v_final = self.convertir_valor(&v, &llvm_val, &tipo_llvm);
                 self.buffer.push_str(&format!("  store {} {}, {}* {}\n", tipo_llvm, v_final, tipo_llvm, ptr));
             }
         }
         StmtAST::AsignacionIndice { nombre, indice, valor } => {
             if let Some(ptr) = self.variables_locales.get(nombre).cloned() {
                 if let Some(tipo_var) = self.variables_tipos.get(nombre).cloned() {
                     if let TipoDato::ArregloFijo(ref tipo_interno, tamano) = tipo_var {
                         let idx = self.compilar_expr(indice);
                         let val = self.compilar_expr(valor);
                         let tipo_elem = Self::tipo_a_llvm(tipo_interno);
                         self.generar_bounds_check(&idx, tamano);
                         let elem_ptr = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = getelementptr inbounds [{} x {}], [{} x {}]* {}, i64 0, i64 {}\n",
                             elem_ptr, tamano, Self::tipo_a_llvm(tipo_interno), tamano, Self::tipo_a_llvm(tipo_interno), ptr, idx));
                         self.buffer.push_str(&format!("  store {} {}, {}* {}\n", tipo_elem, val, tipo_elem, elem_ptr));
                     }
                 }
             }
         }
         StmtAST::AsignacionMiembro { objeto, miembro, valor } => {
             if let ExprAST::Identificador(obj_name) = objeto.as_ref() {
                 if let Some(ptr) = self.variables_locales.get(obj_name).cloned() {
                     let tipo_obj = self.variables_tipos.get(obj_name).map_or("i8*".to_string(), |t| Self::tipo_a_llvm(t));
                     let mut encontrado = None;
                     if let Some(tipo_var) = self.variables_tipos.get(obj_name) {
                         if let TipoDato::Personalizado(struct_name) = tipo_var {
                             if let Some(layout) = self.struct_layouts.get(struct_name) {
                                 for (campo, tipo_campo, offset) in layout {
                                     if campo == miembro { encontrado = Some((tipo_campo.clone(), *offset)); break; }
                                 }
                             }
                         }
                     }
                     if let Some((tipo_campo, offset)) = encontrado {
                         let tmp_ptr = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = getelementptr i8, {} {}, i64 {}\n", tmp_ptr, tipo_obj, ptr, offset));
                         let tmp_cast = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = bitcast i8* {} to {}*\n", tmp_cast, tmp_ptr, tipo_campo));
                         let v = self.compilar_expr(valor);
                         self.buffer.push_str(&format!("  store {} {}, {}* {}\n", tipo_campo, v, tipo_campo, tmp_cast));
                     }
                 }
             }
         }
         StmtAST::Expresion(expr) => { let _ = self.compilar_expr(expr); }
         StmtAST::Devolver(expr) => {
             self.generar_canary_epilogue();
             if self.tipo_retorno_actual == "void" {
                 self.buffer.push_str("  ret void\n");
             } else if let Some(TipoDato::Opcional(inner)) = &self.tipo_retorno_ast {
                 let inner_type = Self::tipo_a_llvm(inner);
                 if let ExprAST::Nada = expr {
                     let tmp = self.nuevo_temp();
                     self.buffer.push_str(&format!("  {} = insertvalue {{ i1, {} }} zeroinitializer, i1 false, 0\n", tmp, inner_type));
                     let tmp2 = self.nuevo_temp();
                     self.buffer.push_str(&format!("  {} = insertvalue {{ i1, {} }} {}, {} 0, 1\n", tmp2, inner_type, tmp, inner_type));
                     self.buffer.push_str(&format!("  ret {{ i1, {} }} {}\n", inner_type, tmp2));
                 } else {
                     let v = self.compilar_expr(expr);
                     let tmp = self.nuevo_temp();
                     self.buffer.push_str(&format!("  {} = insertvalue {{ i1, {} }} zeroinitializer, i1 true, 0\n", tmp, inner_type));
                     let tmp2 = self.nuevo_temp();
                     self.buffer.push_str(&format!("  {} = insertvalue {{ i1, {} }} {}, {} {}, 1\n", tmp2, inner_type, tmp, inner_type, v));
                     self.buffer.push_str(&format!("  ret {{ i1, {} }} {}\n", inner_type, tmp2));
                 }
             } else {
                 let v = self.compilar_expr(expr);
                 let tipo_val = self.inferir_tipo_expr(expr);
                 let llvm_val = Self::tipo_a_llvm_param(&tipo_val);
                 let ret_actual = self.tipo_retorno_actual.clone();
                 let v_final = self.convertir_valor(&v, &llvm_val, &ret_actual);
                 self.buffer.push_str(&format!("  ret {} {}\n", self.tipo_retorno_actual, v_final));
             }
         }
         StmtAST::Intentar { cuerpo, atrapadores } => {
             let id = self.contador_temp + 1;
             self.contador_temp += 2 + atrapadores.len() * 2;
             let lbl_dispatch = format!("dispatch_{}", id);
             let lbl_fin = format!("fin_{}", id);
             let lbl_cuerpos: Vec<String> = (0..atrapadores.len())
                 .map(|i| format!("atrap_cuerpo_{}_{}", id, i))
                 .collect();
             let lbl_checks: Vec<String> = (0..atrapadores.len())
                 .map(|i| format!("atrap_check_{}_{}", id, i))
                 .collect();
             self.buffer.push_str("  store i1 false, i1* @__fierro_err\n");
             self.try_stack.push(lbl_dispatch.clone());
             let mut bloque_cerrado = false;
             for (idx, s) in cuerpo.iter().enumerate() {
                 self.compilar_stmt(s);
                 if matches!(s, StmtAST::Lanzar(_) | StmtAST::Devolver(_) | StmtAST::Romper | StmtAST::Continuar) {
                     bloque_cerrado = true;
                     break;
                 }
                 let lbl_continuar = format!("intentar_cont_{}_{}", id, idx);
                 let flag = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = load i1, i1* @__fierro_err\n", flag));
                 self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n", flag, lbl_dispatch, lbl_continuar));
                 self.buffer.push_str(&format!("{}:\n", lbl_continuar));
             }
             self.try_stack.pop();
             if !bloque_cerrado {
                 self.buffer.push_str(&format!("  br label %{}\n", lbl_fin));
             }
             self.buffer.push_str(&format!("{}:\n", lbl_dispatch));
             if !atrapadores.is_empty() {
                 self.buffer.push_str(&format!("  br label %{}\n", lbl_checks[0]));
             } else {
                 self.buffer.push_str(&format!("  br label %{}\n", lbl_fin));
             }
             for (i, atr) in atrapadores.iter().enumerate() {
                 self.buffer.push_str(&format!("{}:\n", lbl_checks[i]));
                 let tipo_cod = Self::codigo_tipo_error(&atr.tipo);
                 let tipo_actual = self.nuevo_temp();
                 let coincide = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = load i64, i64* @__fierro_err_tipo\n", tipo_actual));
                 self.buffer.push_str(&format!("  {} = icmp eq i64 {}, {}\n", coincide, tipo_actual, tipo_cod));
                 let siguiente = if i + 1 < atrapadores.len() {
                     lbl_checks[i + 1].clone()
                 } else {
                     lbl_fin.clone()
                 };
                 self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n", coincide, lbl_cuerpos[i], siguiente));
             }
             for (i, atr) in atrapadores.iter().enumerate() {
                 self.buffer.push_str(&format!("{}:\n", lbl_cuerpos[i]));
                 
                 if !matches!(atr.tipo, TipoDato::Vacio) {
                     let v_i64 = self.nuevo_temp();
                     self.buffer.push_str(&format!("  {} = load i64, i64* @__fierro_err_valor\n", v_i64));
                     let tipo_llvm = Self::tipo_a_llvm(&atr.tipo);
                     let v_final = match &atr.tipo {
                         TipoDato::Texto => {
                             let t = self.nuevo_temp();
                             self.buffer.push_str(&format!("  {} = inttoptr i64 {} to i8*\n", t, v_i64));
                             t
                         }
                         TipoDato::F64 => {
                             let t = self.nuevo_temp();
                             self.buffer.push_str(&format!("  {} = bitcast i64 {} to double\n", t, v_i64));
                             t
                         }
                         TipoDato::F32 => {
                             let t = self.nuevo_temp();
                             self.buffer.push_str(&format!("  {} = bitcast i64 {} to float\n", t, v_i64));
                             t
                         }
                         _ => v_i64.clone(),
                     };
                     let var_ptr = self.nuevo_temp();
                     self.buffer.push_str(&format!("  {} = alloca {}, align 8\n", var_ptr, tipo_llvm));
                     self.buffer.push_str(&format!("  store {} {}, {}* {}\n", tipo_llvm, v_final, tipo_llvm, var_ptr));
                     self.variables_locales.insert(atr.variable.clone(), var_ptr);
                     self.variables_tipos.insert(atr.variable.clone(), atr.tipo.clone());
                 }
                 
                 for s in &atr.cuerpo { self.compilar_stmt(s); }
                 self.buffer.push_str(&format!("  br label %{}\n", lbl_fin));
             }
             self.buffer.push_str(&format!("{}:\n", lbl_fin));
         }
         StmtAST::Lanzar(expr) => {
             self.emitir_guardar_error(expr);
             if let Some(lbl) = self.try_stack.last() {
                 self.buffer.push_str(&format!("  br label %{}\n", lbl));
             } else if self.tipo_retorno_actual == "void" {
                 self.buffer.push_str("  ret void\n");
             } else if self.tipo_retorno_actual == "i8*" {
                 self.buffer.push_str("  ret i8* null\n");
             } else {
                 self.buffer.push_str(&format!("  ret {} 0\n", self.tipo_retorno_actual));
             }
         }
         StmtAST::Romper => {
             if let Some((_, _, lf)) = self.loop_stack.last() {
                 self.buffer.push_str(&format!("  br label %{}\n", lf));
             }
         }
         StmtAST::Continuar => {
             if let Some((_, lcont, _)) = self.loop_stack.last() {
                 self.buffer.push_str(&format!("  br label %{}\n", lcont));
             }
         }
         StmtAST::Segun { valor, casos, default } => {
             let id = self.contador_temp + 1;
             self.contador_temp += 20;
             let lbl_fin = format!("segun_fin_{}", id);
             let val_str = self.compilar_expr(valor);
             let es_opc = self.es_opcional(valor);
             if es_opc {
                 let flag = self.nuevo_temp();
                 let inner = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = extractvalue {{ i1, i64 }} {}, 0\n", flag, val_str));
                 self.buffer.push_str(&format!("  {} = extractvalue {{ i1, i64 }} {}, 1\n", inner, val_str));
                 let lbl_nada = format!("segun_nada_{}", id);
                 let lbl_alguno = format!("segun_alguno_{}", id);
                 self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n", flag, lbl_alguno, lbl_nada));
                 self.buffer.push_str(&format!("{}:\n", lbl_nada));
                 let mut caso_nada_cerrado = false;
                 let mut caso_nada_encontrado = false;
                 for (p, body) in casos {
                     if matches!(p, ExprAST::Nada) {
                         caso_nada_cerrado = Self::es_bloque_cerrado(body);
                         for s in body { self.compilar_stmt(s); }
                         caso_nada_encontrado = true;
                         break;
                     }
                 }
                 if !caso_nada_encontrado {
                     if let Some((_, ref body)) = default {
                         caso_nada_cerrado = Self::es_bloque_cerrado(body);
                         for s in body { self.compilar_stmt(s); }
                     }
                 }
                 if !caso_nada_cerrado { self.buffer.push_str(&format!("  br label %{}\n", lbl_fin)); }
                 self.buffer.push_str(&format!("{}:\n", lbl_alguno));
                 let mut caso_alguno_cerrado = false;
                 let mut caso_alguno_encontrado = false;
                 for (patron, body) in casos {
                     if !matches!(patron, ExprAST::Nada) {
                         if let ExprAST::Identificador(var_name) = patron {
                             let var_ptr = self.nuevo_temp();
                             self.buffer.push_str(&format!("  {} = alloca i64, align 8\n", var_ptr));
                             self.buffer.push_str(&format!("  store i64 {}, i64* {}\n", inner, var_ptr));
                             self.variables_locales.insert(var_name.clone(), var_ptr);
                             self.variables_tipos.insert(var_name.clone(), TipoDato::I64);
                         }
                         caso_alguno_cerrado = Self::es_bloque_cerrado(body);
                         for s in body { self.compilar_stmt(s); }
                         caso_alguno_encontrado = true;
                         break;
                     }
                 }
                 if !caso_alguno_encontrado {
                     if let Some((_, ref body)) = default {
                         caso_alguno_cerrado = Self::es_bloque_cerrado(body);
                         for s in body { self.compilar_stmt(s); }
                     }
                 }
                 if !caso_alguno_cerrado { self.buffer.push_str(&format!("  br label %{}\n", lbl_fin)); }
             } else {
                 let lbl_default = if default.is_some() { format!("segun_def_{}", id) } else { lbl_fin.clone() };
                 let mut etiquetas_casos = Vec::new();
                 if casos.is_empty() {
                     self.buffer.push_str(&format!("  br label %{}\n", lbl_default));
                 } else {
                     let primer_check = format!("check_lit_{}_0", id);
                     self.buffer.push_str(&format!("  br label %{}\n", primer_check));
                     for (i, (patron, _)) in casos.iter().enumerate() {
                         let lbl_match = format!("segun_match_{}_{}", id, i);
                         let lbl_next = if i + 1 < casos.len() { format!("check_lit_{}_{}", id, i + 1) } else { lbl_default.clone() };
                         self.buffer.push_str(&format!("check_lit_{}_{}:\n", id, i));
                         let lit_val = self.compilar_expr(patron);
                         let cmp = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = icmp eq i64 {}, {}\n", cmp, val_str, lit_val));
                         self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n", cmp, lbl_match, lbl_next));
                         etiquetas_casos.push(lbl_match);
                     }
                 }
                 self.buffer.push_str(&format!("{}:\n", lbl_default));
                 if let Some((_, ref body)) = default { for s in body { self.compilar_stmt(s); } }
                 self.buffer.push_str(&format!("  br label %{}\n", lbl_fin));
                 for (i, (_, body)) in casos.iter().enumerate() {
                     if let Some(lbl) = etiquetas_casos.get(i) {
                         self.buffer.push_str(&format!("{}:\n", lbl));
                         for s in body { self.compilar_stmt(s); }
                         if !Self::es_bloque_cerrado(body) { self.buffer.push_str(&format!("  br label %{}\n", lbl_fin)); }
                     }
                 }
             }
             self.buffer.push_str(&format!("{}:\n", lbl_fin));
         }
         StmtAST::ParaCada { variable, iterable, cuerpo } => {
             let id = self.contador_temp + 1;
             self.contador_temp += 10;
             let lbl_cond = format!("pc_cond_{}", id);
             let lbl_cuerpo = format!("pc_cuerpo_{}", id);
             let lbl_fin = format!("pc_fin_{}", id);
             let lbl_inc = format!("pc_inc_{}", id);
             let iter_raw = self.compilar_expr(iterable);
             let tipo_iter = self.inferir_tipo_expr(iterable);
             let llvm_iter = Self::tipo_a_llvm_param(&tipo_iter);
             let iter_ptr = self.convertir_valor(&iter_raw, &llvm_iter, "i8*");
             let ptr_var = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = alloca i8*, align 8\n", ptr_var));
             self.buffer.push_str(&format!("  store i8* {}, i8** {}\n", iter_ptr, ptr_var));
             let iter_load = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = load i8*, i8** {}\n", iter_load, ptr_var));
             let len_ptr = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = alloca i64, align 8\n", len_ptr));
             let len_load = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = call i64 @lista_longitud_i64(i8* {})\n", len_load, iter_load));
             self.buffer.push_str(&format!("  store i64 {}, i64* {}\n", len_load, len_ptr));
             let counter_ptr = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = alloca i64, align 8\n", counter_ptr));
             self.buffer.push_str(&format!("  store i64 0, i64* {}\n", counter_ptr));
             let user_ptr = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = alloca i64, align 8\n", user_ptr));
             self.variables_locales.insert(variable.clone(), user_ptr.clone());
             self.variables_tipos.insert(variable.clone(), TipoDato::I64);
             self.buffer.push_str(&format!("  br label %{}\n{}:\n", lbl_cond, lbl_cond));
             let i_val = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = load i64, i64* {}\n", i_val, counter_ptr));
             let len_val = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = load i64, i64* {}\n", len_val, len_ptr));
             let cmp = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = icmp slt i64 {}, {}\n", cmp, i_val, len_val));
             self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n{}:\n", cmp, lbl_cuerpo, lbl_fin, lbl_cuerpo));
             let i_val2 = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = load i64, i64* {}\n", i_val2, counter_ptr));
             let iter_load2 = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = load i8*, i8** {}\n", iter_load2, ptr_var));
             let obtained = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = call i64 @lista_obtener_i64(i8* {}, i64 {})\n", obtained, iter_load2, i_val2));
             self.buffer.push_str(&format!("  store i64 {}, i64* {}\n", obtained, user_ptr));
             self.loop_stack.push((lbl_cond.clone(), lbl_inc.clone(), lbl_fin.clone()));
             for s in cuerpo { self.compilar_stmt(s); }
             self.loop_stack.pop();
             self.buffer.push_str(&format!("  br label %{}\n", lbl_inc));
             self.buffer.push_str(&format!("{}:\n", lbl_inc));
             let i_val3 = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = load i64, i64* {}\n", i_val3, counter_ptr));
             let i_inc = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = add i64 {}, 1\n", i_inc, i_val3));
             self.buffer.push_str(&format!("  store i64 {}, i64* {}\n", i_inc, counter_ptr));
             self.buffer.push_str(&format!("  br label %{}\n{}:\n", lbl_cond, lbl_fin));
         }
         StmtAST::Probar { nombre, cuerpo } => {
             let str_val = self.compilar_expr(&ExprAST::Texto(nombre.clone()));
             self.buffer.push_str(&format!("  call void @__fierro_test_start(i8* {})\n", str_val));
             for s in cuerpo { self.compilar_stmt(s); }
             self.buffer.push_str("  call void @__fierro_test_end()\n");
         }
         StmtAST::Afirmar(cond) => {
             let val = self.compilar_expr(cond);
             self.buffer.push_str(&format!("  call void @__fierro_assert(i64 {})\n", val));
         }
         StmtAST::Mientras { condicion, cuerpo } => {
             let id = self.contador_temp + 1;
             self.contador_temp += 4;
             let (lc, lb, lf) = (format!("b_cond_{}", id), format!("b_cuerpo_{}", id), format!("b_fin_{}", id));
             self.buffer.push_str(&format!("  br label %{}\n{}:\n", lc, lc));
             let cond = self.compilar_expr(condicion);
             let tb = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = icmp ne i64 {}, 0\n  br i1 {}, label %{}, label %{}\n{}:\n", tb, cond, tb, lb, lf, lb));
             self.loop_stack.push((lc.clone(), lc.clone(), lf.clone()));
             for s in cuerpo { self.compilar_stmt(s); }
             self.loop_stack.pop();
             self.buffer.push_str(&format!("  br label %{}\n{}:\n", lc, lf));
         }
         StmtAST::DesdeHasta { variable, inicio, fin, cuerpo } => {
             let ptr = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = alloca i64, align 8\n", ptr));
             self.variables_locales.insert(variable.clone(), ptr.clone());
             self.variables_tipos.insert(variable.clone(), TipoDato::I64);
             let vi = self.compilar_expr(inicio);
             self.buffer.push_str(&format!("  store i64 {}, i64* {}\n", vi, ptr));
             let id = self.contador_temp + 1;
             self.contador_temp += 4;
             let (lc, lb, lf) = (format!("d_cond_{}", id), format!("d_cuerpo_{}", id), format!("d_fin_{}", id));
             let linc = format!("d_inc_{}", id);
             self.buffer.push_str(&format!("  br label %{}\n{}:\n", lc, lc));
             let vl = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = load i64, i64* {}\n", vl, ptr));
             let vf = self.compilar_expr(fin);
             let tb = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = icmp sle i64 {}, {}\n  br i1 {}, label %{}, label %{}\n{}:\n", tb, vl, vf, tb, lb, lf, lb));
             self.loop_stack.push((lc.clone(), linc.clone(), lf.clone()));
             for s in cuerpo { self.compilar_stmt(s); }
             self.loop_stack.pop();
             self.buffer.push_str(&format!("  br label %{}\n", linc));
             self.buffer.push_str(&format!("{}:\n", linc));
             let vl2 = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = load i64, i64* {}\n", vl2, ptr));
             let vi2 = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = add i64 {}, 1\n  store i64 {}, i64* {}\n", vi2, vl2, vi2, ptr));
             self.buffer.push_str(&format!("  br label %{}\n{}:\n", lc, lf));
         }
         StmtAST::Si { condicion, entonces, sino } => {
             let id = self.contador_temp + 1;
             self.contador_temp += 3;
             let (le, ls, lf) = (format!("s_ent_{}", id), format!("s_sino_{}", id), format!("s_fin_{}", id));
             let cond = self.compilar_expr(condicion);
             let tb = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = icmp ne i64 {}, 0\n", tb, cond));
             if sino.is_some() {
                 self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n{}:\n", tb, le, ls, le));
             } else {
                 self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n{}:\n", tb, le, lf, le));
             }
             for s in entonces { self.compilar_stmt(s); }
             let ent_cerrado = Self::es_bloque_cerrado(entonces);
             if !ent_cerrado { self.buffer.push_str(&format!("  br label %{}\n", lf)); }
             if let Some(cs) = sino {
                 self.buffer.push_str(&format!("{}:\n", ls));
                 for s in cs { self.compilar_stmt(s); }
                 let sino_cerrado = Self::es_bloque_cerrado(cs);
                 if !sino_cerrado { self.buffer.push_str(&format!("  br label %{}\n{}:\n", lf, lf)); }
                 else { self.buffer.push_str(&format!("{}:\n", lf)); }
             } else {
                 self.buffer.push_str(&format!("{}:\n", lf));
             }
         }
         _ => {}
     }
 }
 fn compilar_expr(&mut self, expr: &ExprAST) -> String {
     match expr {
         ExprAST::Entero(n) => n.to_string(),
         ExprAST::Flotante(f) => {
             let t = self.nuevo_temp();
             let f_str = if f.fract() == 0.0 && !f.to_string().contains('.') && !f.to_string().contains('e') && !f.to_string().contains('E') {
                 format!("{}.0", *f as i64)
             } else {
                 f.to_string()
             };
             self.buffer.push_str(&format!("  {} = fadd double 0.0, {}\n", t, f_str));
             t
         }
         ExprAST::Booleano(b) => {
             if *b { "1".to_string() } else { "0".to_string() }
         }
         ExprAST::Texto(s) => {
             let vn = format!("@.str.{}", self.contador_str);
             self.contador_str += 1;
             let bytes = s.as_bytes();
             let len = bytes.len() + 1;
             let mut esc = String::new();
             for &b in bytes {
                 if b == b'"' { esc.push_str("\\22"); }
                 else if b == b'\\' { esc.push_str("\\5C"); }
                 else if b >= 32 && b <= 126 { esc.push(b as char); }
                 else { esc.push_str(&format!("\\{:02X}", b)); }
             }
             esc.push_str("\\00");
             self.constantes_globales.push_str(&format!("{} = private unnamed_addr constant [{} x i8] c\"{}\", align 1\n", vn, len, esc));
             format!("getelementptr inbounds ([{} x i8], [{} x i8]* {}, i64 0, i64 0)", len, len, vn)
         }
         ExprAST::Identificador(id) => {
             if let Some(ptr) = self.variables_locales.get(id).cloned() {
                 let t = self.variables_tipos.get(id).cloned().unwrap_or(TipoDato::I64);
                 if matches!(t, TipoDato::Personalizado(_) | TipoDato::ArregloFijo(_, _)) { return ptr; }
                 let tipo_llvm = Self::tipo_a_llvm(&t);
                 let tmp = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = load {}, {}* {}\n", tmp, tipo_llvm, tipo_llvm, ptr));
                 return tmp;
             }
             id.clone()
         }
         ExprAST::AccesoMiembro { objeto, miembro } => {
             if let ExprAST::Identificador(obj_name) = objeto.as_ref() {
                 if let Some(ptr) = self.variables_locales.get(obj_name).cloned() {
                     let tipo_obj = self.variables_tipos.get(obj_name).map_or("i8*".to_string(), |t| Self::tipo_a_llvm(t));
                     let mut encontrado = None;
                     if let Some(tipo_var) = self.variables_tipos.get(obj_name) {
                         if let TipoDato::Personalizado(struct_name) = tipo_var {
                             if let Some(layout) = self.struct_layouts.get(struct_name) {
                                 for (campo, tipo_campo, offset) in layout {
                                     if campo == miembro { encontrado = Some((tipo_campo.clone(), *offset)); break; }
                                 }
                             }
                         }
                     }
                     if let Some((tipo_campo, offset)) = encontrado {
                         let tmp_ptr = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = getelementptr i8, {} {}, i64 {}\n", tmp_ptr, tipo_obj, ptr, offset));
                         let tmp_cast = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = bitcast i8* {} to {}*\n", tmp_cast, tmp_ptr, tipo_campo));
                         let tmp_val = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = load {}, {}* {}\n", tmp_val, tipo_campo, tipo_campo, tmp_cast));
                         return tmp_val;
                     }
                 }
             }
             "0".to_string()
         }
         ExprAST::Binaria { izq, op, der } => {
             let vi = self.compilar_expr(izq);
             let vd = self.compilar_expr(der);
             let t = self.nuevo_temp();
             let tipo_izq = self.inferir_tipo_expr(izq);
             let tipo_der = self.inferir_tipo_expr(der);
             let es_u64 = matches!(tipo_izq, TipoDato::U64);
             let es_float = matches!(tipo_izq, TipoDato::F64 | TipoDato::F32) || matches!(tipo_der, TipoDato::F64 | TipoDato::F32);
             let es_f32 = matches!(tipo_izq, TipoDato::F32) || matches!(tipo_der, TipoDato::F32);
             let float_tipo = if es_f32 && !matches!(tipo_izq, TipoDato::F64) && !matches!(tipo_der, TipoDato::F64) { "float" } else { "double" };
             let es_texto = matches!(tipo_izq, TipoDato::Texto) || matches!(tipo_der, TipoDato::Texto);
             let tipo_cmp = if es_texto { "i8*" } else { "i64" };
             match op.as_str() {
                 "+" => {
                     if es_float { self.buffer.push_str(&format!("  {} = fadd {} {}, {}\n", t, float_tipo, vi, vd)); }
                     else if !es_u64 { self.buffer.push_str(&format!("  {} = call i64 @__fierro_add_i64(i64 {}, i64 {})\n", t, vi, vd)); }
                     else { self.buffer.push_str(&format!("  {} = add i64 {}, {}\n", t, vi, vd)); }
                 }
                 "-" => {
                     if es_float { self.buffer.push_str(&format!("  {} = fsub {} {}, {}\n", t, float_tipo, vi, vd)); }
                     else if !es_u64 { self.buffer.push_str(&format!("  {} = call i64 @__fierro_sub_i64(i64 {}, i64 {})\n", t, vi, vd)); }
                     else { self.buffer.push_str(&format!("  {} = sub i64 {}, {}\n", t, vi, vd)); }
                 }
                 "*" => {
                     if es_float { self.buffer.push_str(&format!("  {} = fmul {} {}, {}\n", t, float_tipo, vi, vd)); }
                     else if !es_u64 { self.buffer.push_str(&format!("  {} = call i64 @__fierro_mul_i64(i64 {}, i64 {})\n", t, vi, vd)); }
                     else { self.buffer.push_str(&format!("  {} = mul i64 {}, {}\n", t, vi, vd)); }
                 }
                 "/" => {
                     if es_float { self.buffer.push_str(&format!("  {} = fdiv {} {}, {}\n", t, float_tipo, vi, vd)); }
                     else if !es_u64 { self.buffer.push_str(&format!("  {} = call i64 @__fierro_div_i64(i64 {}, i64 {})\n", t, vi, vd)); }
                     else { self.buffer.push_str(&format!("  {} = udiv i64 {}, {}\n", t, vi, vd)); }
                 }
                 "%" => {
                     if es_float { self.buffer.push_str(&format!("  {} = frem {} {}, {}\n", t, float_tipo, vi, vd)); }
                     else {
                         let instr = if es_u64 { "urem" } else { "srem" };
                         self.buffer.push_str(&format!("  {} = {} i64 {}, {}\n", t, instr, vi, vd));
                     }
                 }
                 "==" => {
                     let tb = self.nuevo_temp();
                     if es_float { self.buffer.push_str(&format!("  {} = fcmp oeq {} {}, {}\n  {} = zext i1 {} to i64\n", tb, float_tipo, vi, vd, t, tb)); }
                     else { self.buffer.push_str(&format!("  {} = icmp eq {} {}, {}\n  {} = zext i1 {} to i64\n", tb, tipo_cmp, vi, vd, t, tb)); }
                 }
                 "!=" => {
                     let tb = self.nuevo_temp();
                     if es_float { self.buffer.push_str(&format!("  {} = fcmp one {} {}, {}\n  {} = zext i1 {} to i64\n", tb, float_tipo, vi, vd, t, tb)); }
                     else { self.buffer.push_str(&format!("  {} = icmp ne {} {}, {}\n  {} = zext i1 {} to i64\n", tb, tipo_cmp, vi, vd, t, tb)); }
                 }
                 "<" => {
                     let tb = self.nuevo_temp();
                     if es_float { self.buffer.push_str(&format!("  {} = fcmp olt {} {}, {}\n  {} = zext i1 {} to i64\n", tb, float_tipo, vi, vd, t, tb)); }
                     else {
                         let instr = if es_u64 { "ult" } else { "slt" };
                         self.buffer.push_str(&format!("  {} = icmp {} i64 {}, {}\n  {} = zext i1 {} to i64\n", tb, instr, vi, vd, t, tb));
                     }
                 }
                 ">" => {
                     let tb = self.nuevo_temp();
                     if es_float { self.buffer.push_str(&format!("  {} = fcmp ogt {} {}, {}\n  {} = zext i1 {} to i64\n", tb, float_tipo, vi, vd, t, tb)); }
                     else {
                         let instr = if es_u64 { "ugt" } else { "sgt" };
                         self.buffer.push_str(&format!("  {} = icmp {} i64 {}, {}\n  {} = zext i1 {} to i64\n", tb, instr, vi, vd, t, tb));
                     }
                 }
                 "<=" => {
                     let tb = self.nuevo_temp();
                     if es_float { self.buffer.push_str(&format!("  {} = fcmp ole {} {}, {}\n  {} = zext i1 {} to i64\n", tb, float_tipo, vi, vd, t, tb)); }
                     else {
                         let instr = if es_u64 { "ule" } else { "sle" };
                         self.buffer.push_str(&format!("  {} = icmp {} i64 {}, {}\n  {} = zext i1 {} to i64\n", tb, instr, vi, vd, t, tb));
                     }
                 }
                 ">=" => {
                     let tb = self.nuevo_temp();
                     if es_float { self.buffer.push_str(&format!("  {} = fcmp oge {} {}, {}\n  {} = zext i1 {} to i64\n", tb, float_tipo, vi, vd, t, tb)); }
                     else {
                         let instr = if es_u64 { "uge" } else { "sge" };
                         self.buffer.push_str(&format!("  {} = icmp {} i64 {}, {}\n  {} = zext i1 {} to i64\n", tb, instr, vi, vd, t, tb));
                     }
                 }
                 "&" => self.buffer.push_str(&format!("  {} = and i64 {}, {}\n", t, vi, vd)),
                 "|" => self.buffer.push_str(&format!("  {} = or i64 {}, {}\n", t, vi, vd)),
                 "^" => self.buffer.push_str(&format!("  {} = xor i64 {}, {}\n", t, vi, vd)),
                 "<<" => self.buffer.push_str(&format!("  {} = shl i64 {}, {}\n", t, vi, vd)),
                 ">>" => {
                     let instr = if es_u64 { "lshr" } else { "ashr" };
                     self.buffer.push_str(&format!("  {} = {} i64 {}, {}\n", t, instr, vi, vd));
                 }
                 "<<<" => self.buffer.push_str(&format!("  {} = call i64 @llvm.fshl.i64(i64 {}, i64 {}, i64 {})\n", t, vi, vi, vd)),
                 ">>>" => self.buffer.push_str(&format!("  {} = call i64 @llvm.fshr.i64(i64 {}, i64 {}, i64 {})\n", t, vi, vi, vd)),
                 _ => {}
             }
             t
         }
         ExprAST::Negacion(interna) => {
             let v = self.compilar_expr(interna);
             let tipo = self.inferir_tipo_expr(interna);
             let t = self.nuevo_temp();
             if matches!(tipo, TipoDato::F64) { self.buffer.push_str(&format!("  {} = fneg double {}\n", t, v)); }
             else if matches!(tipo, TipoDato::F32) { self.buffer.push_str(&format!("  {} = fneg float {}\n", t, v)); }
             else { self.buffer.push_str(&format!("  {} = sub i64 0, {}\n", t, v)); }
             t
         }
         ExprAST::LlamadaFuncion { nombre, argumentos } => {
             if let Some(tipo_var) = self.variables_tipos.get(nombre).cloned() {
                 if matches!(tipo_var, TipoDato::Vacio) {
                     if let Some(ptr) = self.variables_locales.get(nombre).cloned() {
                         let fn_ptr = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = load i8*, i8** {}\n", fn_ptr, ptr));
                         let mut args_ir = Vec::new();
                         let mut arg_types = Vec::new();
                         for arg in argumentos.iter() {
                             let v = self.compilar_expr(arg);
                             args_ir.push(format!("i64 {}", v));
                             arg_types.push("i64".to_string());
                         }
                         let fn_type_str = format!("i64 ({})", arg_types.join(", "));
                         let casted_fn = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = bitcast i8* {} to {}*\n", casted_fn, fn_ptr, fn_type_str));
                         let res = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = call i64 {}({})\n", res, casted_fn, args_ir.join(", ")));
                         return res;
                     }
                 }
             }
             let mut args_ir = Vec::new();
             let arg_types_esperados = self.extern_parametros.get(nombre).cloned().unwrap_or_default();
             for (i, arg) in argumentos.iter().enumerate() {
                 let v_eval = self.compilar_expr(arg);
                 let tipo_arg = self.inferir_tipo_expr(arg);
                 let llvm_type = Self::tipo_a_llvm_param(&tipo_arg);
                 if matches!(tipo_arg, TipoDato::ArregloFijo(_, _)) {
                     args_ir.push(format!("{} {}", llvm_type, v_eval));
                 } else {
                     let t_esp = arg_types_esperados.get(i).cloned().unwrap_or_else(|| Self::tipo_a_llvm(&tipo_arg));
                     let t_esp_llvm = builtins::tipo_llvm_real(&t_esp);
                     if t_esp_llvm == "i32" && llvm_type == "i64" && v_eval.starts_with('%') {
                         let t = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = trunc i64 {} to i32\n", t, v_eval));
                         args_ir.push(format!("i32 {}", t));
                     } else {
                         let v_final = self.convertir_valor(&v_eval, &llvm_type, &t_esp_llvm);
                         args_ir.push(format!("{} {}", t_esp_llvm, v_final));
                     }
                 }
             }
             let t_ret = self.extern_retornos.get(nombre).cloned().unwrap_or_else(|| "i64".to_string());
             let t_ret_llvm = builtins::tipo_llvm_real(&t_ret);
             if t_ret_llvm == "void" {
                 self.buffer.push_str(&format!("  call void @{}({})\n", nombre, args_ir.join(", ")));
                 return "0".to_string();
             }
             let t = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = call {} @{}({})\n", t, t_ret_llvm, nombre, args_ir.join(", ")));
             if t_ret_llvm == "i32" {
                 let te = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = zext i32 {} to i64\n", te, t));
                 return te;
             }
             if t_ret == "handle" {
                 let te = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = ptrtoint i8* {} to i64\n", te, t));
                 return te;
             }
             t
         }
         ExprAST::Nada => {
             let tmp = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = insertvalue {{ i1, i64 }} zeroinitializer, i1 false, 0\n", tmp));
             let tmp2 = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = insertvalue {{ i1, i64 }} {}, i64 0, 1\n", tmp2, tmp));
             tmp2
         }
         ExprAST::Lista(elementos) => {
             let ptr = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = call i8* @lista_nueva_i64()\n", ptr));
             for elem in elementos {
                 let v = self.compilar_expr(elem);
                 self.buffer.push_str(&format!("  call void @lista_agregar_i64(i8* {}, i64 {})\n", ptr, v));
             }
             ptr
         }
         ExprAST::Indexar { objeto, indice } => {
             if let ExprAST::Identificador(nombre) = objeto.as_ref() {
                 if let Some(tipo_var) = self.variables_tipos.get(nombre).cloned() {
                     if let TipoDato::ArregloFijo(ref tipo_interno, tamano) = tipo_var {
                         if let Some(ptr) = self.variables_locales.get(nombre).cloned() {
                             let idx = self.compilar_expr(indice);
                             let tipo_elem = Self::tipo_a_llvm(tipo_interno);
                             self.generar_bounds_check(&idx, tamano);
                             let elem_ptr = self.nuevo_temp();
                             self.buffer.push_str(&format!("  {} = getelementptr inbounds [{} x {}], [{} x {}]* {}, i64 0, i64 {}\n",
                                 elem_ptr, tamano, Self::tipo_a_llvm(tipo_interno), tamano, Self::tipo_a_llvm(tipo_interno), ptr, idx));
                             let val = self.nuevo_temp();
                             self.buffer.push_str(&format!("  {} = load {}, {}* {}\n", val, tipo_elem, tipo_elem, elem_ptr));
                             return val;
                         }
                     }
                 }
             }
             let obj_raw = self.compilar_expr(objeto);
             let tipo_obj = self.inferir_tipo_expr(objeto);
             let llvm_obj = Self::tipo_a_llvm_param(&tipo_obj);
             let obj_ptr = self.convertir_valor(&obj_raw, &llvm_obj, "i8*");
             let idx = self.compilar_expr(indice);
             let res = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = call i64 @lista_obtener_i64(i8* {}, i64 {})\n", res, obj_ptr, idx));
             res
         }
         ExprAST::LaburoAnonimo { parametros, tipo_retorno, cuerpo } => {
             let nombre_anonimo = format!("anon_{}", self.contador_anonimo);
             self.contador_anonimo += 1;
             let ret = Self::tipo_a_llvm(tipo_retorno);
             let mut args_ir = Vec::new();
             let mut arg_types = Vec::new();
             for (i, (_, param_type)) in parametros.iter().enumerate() {
                 let llvm_type = Self::tipo_a_llvm_param(param_type);
                 args_ir.push(format!("{} %arg{}", llvm_type, i));
                 arg_types.push(llvm_type);
             }
             let buffer_guardado = self.buffer.clone();
             let variables_guardadas = self.variables_locales.clone();
             let tipos_guardados = self.variables_tipos.clone();
             let retorno_guardado = self.tipo_retorno_actual.clone();
             let retorno_ast_guardado = self.tipo_retorno_ast.clone();
             self.buffer.clear();
             self.variables_locales.clear();
             self.variables_tipos.clear();
             self.tipo_retorno_actual = ret.clone();
             self.tipo_retorno_ast = Some(tipo_retorno.clone());
             for (i, (param_name, param_type)) in parametros.iter().enumerate() {
                 let llvm_type = Self::tipo_a_llvm_param(param_type);
                 let arg_name = format!("%arg{}", i);
                 if matches!(param_type, TipoDato::ArregloFijo(_, _) | TipoDato::Personalizado(_)) {
                     self.variables_locales.insert(param_name.clone(), arg_name);
                     self.variables_tipos.insert(param_name.clone(), param_type.clone());
                 } else {
                     let ptr = self.nuevo_temp();
                     self.buffer.push_str(&format!("  {} = alloca {}, align 8\n", ptr, llvm_type));
                     self.buffer.push_str(&format!("  store {} {}, {}* {}\n", llvm_type, arg_name, llvm_type, ptr));
                     self.variables_locales.insert(param_name.clone(), ptr);
                     self.variables_tipos.insert(param_name.clone(), param_type.clone());
                 }
             }
             for stmt in cuerpo { self.compilar_stmt(stmt); }
             let ultima = self.buffer.lines().last().unwrap_or("");
             if !ultima.trim().starts_with("ret ") {
                 if ret == "void" { self.buffer.push_str("  ret void\n"); }
                 else if ret == "i8*" { self.buffer.push_str("  ret i8* null\n"); }
                 else { self.buffer.push_str(&format!("  ret {} 0\n", ret)); }
             }
             self.constantes_globales.push_str(&format!("define {} @{}({}) {{\nentry:\n{}\n}}\n\n", ret, nombre_anonimo, args_ir.join(", "), self.buffer));
             self.buffer = buffer_guardado;
             self.variables_locales = variables_guardadas;
             self.variables_tipos = tipos_guardados;
             self.tipo_retorno_actual = retorno_guardado;
             self.tipo_retorno_ast = retorno_ast_guardado;
             let fn_type_str = format!("{} ({})", ret, arg_types.join(", "));
             let casted_fn = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = bitcast {}* @{} to i8*\n", casted_fn, fn_type_str, nombre_anonimo));
             casted_fn
         }
         ExprAST::NoBitwise(expr_interna) => {
             let v = self.compilar_expr(expr_interna);
             let t = self.nuevo_temp();
             self.buffer.push_str(&format!("  {} = xor i64 {}, -1\n", t, v));
             t
         }
         // 🆕 OPERADOR ? (PROPAGACIÓN AUTOMÁTICA) - FIX FINAL: tipo de error correcto
         ExprAST::Propagar(interna) => {
             let v = self.compilar_expr(interna);
             let tipo_int = self.inferir_tipo_expr(interna);
             if let TipoDato::Opcional(inner) = tipo_int {
                 let inner_type = Self::tipo_a_llvm(&inner);
                 let flag = self.nuevo_temp();
                 let valor = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = extractvalue {{ i1, {} }} {}, 0\n", flag, inner_type, v));
                 self.buffer.push_str(&format!("  {} = extractvalue {{ i1, {} }} {}, 1\n", valor, inner_type, v));
                 
                 let flag_err = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = xor i1 {}, true\n", flag_err, flag));
                 
                 let old_err = self.nuevo_temp();
                 let new_err = self.nuevo_temp();
                 self.buffer.push_str(&format!("  {} = load i1, i1* @__fierro_err\n", old_err));
                 self.buffer.push_str(&format!("  {} = or i1 {}, {}\n", new_err, old_err, flag_err));
                 self.buffer.push_str(&format!("  store i1 {}, i1* @__fierro_err\n", new_err));
                 
                 let lbl_update = format!("prop_update_{}", self.contador_temp);
                 let lbl_continue = format!("prop_cont_{}", self.contador_temp);
                 self.contador_temp += 2;
                 
                 self.buffer.push_str(&format!("  br i1 {}, label %{}, label %{}\n", flag_err, lbl_update, lbl_continue));
                 self.buffer.push_str(&format!("{}:\n", lbl_update));
                 
                 let valor_i64 = match &*inner {
                     TipoDato::Texto => {
                         let t = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = ptrtoint i8* {} to i64\n", t, valor));
                         t
                     }
                     TipoDato::F64 => {
                         let t = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = bitcast double {} to i64\n", t, valor));
                         t
                     }
                     TipoDato::F32 => {
                         let t = self.nuevo_temp();
                         self.buffer.push_str(&format!("  {} = bitcast float {} to i64\n", t, valor));
                         t
                     }
                     _ => valor.clone(),
                 };
                 
                 self.buffer.push_str(&format!("  store i64 {}, i64* @__fierro_err_valor\n", valor_i64));
                 // 🎯 FIX: El tipo de error es vacio (nada), no el tipo interno
                 self.buffer.push_str(&format!("  store i64 {}, i64* @__fierro_err_tipo\n", Self::codigo_tipo_error(&TipoDato::Vacio)));
                 
                 if let Some(lbl) = self.try_stack.last() {
                     self.buffer.push_str(&format!("  br label %{}\n", lbl));
                 } else if self.tipo_retorno_actual == "void" {
                     self.buffer.push_str("  ret void\n");
                 } else if self.tipo_retorno_actual == "i8*" {
                     self.buffer.push_str("  ret i8* null\n");
                 } else {
                     self.buffer.push_str(&format!("  ret {} 0\n", self.tipo_retorno_actual));
                 }
                 
                 self.buffer.push_str(&format!("{}:\n", lbl_continue));
                 return valor;
             }
             v
         }
     }
 }
 pub fn guardar_archivo(&self, ruta: &str, contenido: &str) -> std::io::Result<()> {
     let mut archivo = File::create(ruta)?;
     archivo.write_all(contenido.as_bytes())?;
     Ok(())
 }
}
