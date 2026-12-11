// ==========================================
// 🌳 AST - ÁRBOL DE SINTAXIS ABSTRACTA
// ==========================================
// Define la estructura interna del lenguaje Fierro.
// Cada nodo representa una construcción del lenguaje:
// tipos de datos, expresiones y sentencias.
// Todo en español latino nativo.
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum TipoDato {
    I32,
    I64,
    U64,
    F32,
    F64,
    Texto,
    Vacio,
    Booleano,
    Personalizado(String),
    Opcional(Box<TipoDato>),
    Lista(Box<TipoDato>),
    ArregloFijo(Box<TipoDato>, usize),
}

// 🆕 Estructura para atrapadores tipados (manejo de errores)
#[derive(Debug, Clone)]
pub struct Atrapador {
    pub variable: String,
    pub tipo: TipoDato,
    pub cuerpo: Vec<StmtAST>,
}

#[derive(Debug, Clone)]
pub enum ExprAST {
    Entero(i64),
    Flotante(f64),
    Texto(String),
    Booleano(bool),
    Identificador(String),
    Binaria {
        izq: Box<ExprAST>,
        op: String,
        der: Box<ExprAST>,
    },
    NoBitwise(Box<ExprAST>),
    Negacion(Box<ExprAST>),
    LlamadaFuncion {
        nombre: String,
        argumentos: Vec<ExprAST>,
    },
    AccesoMiembro {
        objeto: Box<ExprAST>,
        miembro: String,
    },
    Nada,
    Lista(Vec<ExprAST>),
    Indexar {
        objeto: Box<ExprAST>,
        indice: Box<ExprAST>,
    },
    LaburoAnonimo {
        parametros: Vec<(String, TipoDato)>,
        tipo_retorno: TipoDato,
        cuerpo: Vec<StmtAST>,
    },
    // 🆕 Operador de propagación de errores (?)
    Propagar(Box<ExprAST>),
}

#[derive(Debug, Clone)]
pub enum StmtAST {
    Declaracion {
        nombre: String,
        tipo: TipoDato,
        valor: Option<ExprAST>,
    },
    Asignacion {
        nombre: String,
        valor: ExprAST,
    },
    AsignacionIndice {
        nombre: String,
        indice: ExprAST,
        valor: ExprAST,
    },
    AsignacionMiembro {
        objeto: Box<ExprAST>,
        miembro: String,
        valor: ExprAST,
    },
    Expresion(ExprAST),
    Devolver(ExprAST),
    Si {
        condicion: ExprAST,
        entonces: Vec<StmtAST>,
        sino: Option<Vec<StmtAST>>,
    },
    Mientras {
        condicion: ExprAST,
        cuerpo: Vec<StmtAST>,
    },
    DesdeHasta {
        variable: String,
        inicio: ExprAST,
        fin: ExprAST,
        cuerpo: Vec<StmtAST>,
    },
    ParaCada {
        variable: String,
        iterable: ExprAST,
        cuerpo: Vec<StmtAST>,
    },
    Segun {
        valor: ExprAST,
        casos: Vec<(ExprAST, Vec<StmtAST>)>,
        default: Option<(ExprAST, Vec<StmtAST>)>,
    },
    // 🆕 Intentar con múltiples atrapadores tipados
    Intentar {
        cuerpo: Vec<StmtAST>,
        atrapadores: Vec<Atrapador>,
    },
    Lanzar(ExprAST),
    Funcion {
        nombre: String,
        parametros: Vec<(String, TipoDato)>,
        tipo_retorno: TipoDato,
        cuerpo: Vec<StmtAST>,
    },
    FuncionExterna {
        nombre: String,
        parametros: Vec<(String, TipoDato)>,
        tipo_retorno: TipoDato,
    },
    Estructura {
        nombre: String,
        campos: Vec<(String, TipoDato)>,
    },
    Probar {
        nombre: String,
        cuerpo: Vec<StmtAST>,
    },
    Afirmar(ExprAST),
    Romper,
    Continuar,
}

#[derive(Debug, Clone)]
pub struct ProgramaAST {
    pub funciones: Vec<StmtAST>,
}
