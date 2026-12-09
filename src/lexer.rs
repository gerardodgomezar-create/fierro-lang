// ==========================================
// 🔤 LEXER - ANALIZADOR LÉXICO
// ==========================================
// Transforma el código fuente en una secuencia de tokens.
// Todo en español latino nativo.
#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Laburo, Externo, Si, Sino, Mientras, Desde, Hasta, Decime, Devolver, Crear, Usar, Estructura,
    Intentar, Atrapar, Lanzar, Quizas, Nada, Segun, Flecha, Otro,
    Para, Cada, En, LaburoAnonimo, Probar, Afirmar,
    // 🆕 Control de flujo de bucles
    Romper, Continuar,
    // Tipos de datos
    TipoI32, TipoI64, TipoU64, TipoF32, TipoF64, TipoTexto, TipoVacio,
    TipoBooleano, // 🆕 Tipo booleano nativo
    // 🆕 Literales y operadores lógicos en español
    Verdadero, Falso,
    Y, O, No,
    // Tokens generales
    Identificador(String), NumeroEntero(i64), NumeroFlotante(f64), TextoLiteral(String),
    Asignar, IgualIgual, Diferente, MayorQue, MenorQue, MayorIgualQue, MenorIgualQue,
    Suma, Resta, Multiplicacion, Division, Modulo,
    ParentesisAbre, ParentesisCierra, LlaveAbre, LlaveCierra, CorcheteAbre, CorcheteCierra,
    Coma, DosPuntos, Punto,
    Ampersand, Pipe, Caret, Tilde,
    DobleMenorQue, DobleMayorQue,
    TripleMenorQue, TripleMayorQue,
}

#[derive(Debug, Clone)]
#[allow(dead_code)] // 🛡️ Silencia la advertencia de campos no leídos (preparado para reportes de error futuros)
pub struct TokenConPos {
    pub token: Token,
    pub linea: usize,
    pub columna: usize
}

pub struct Lexer {
    caracteres: Vec<char>,
    posicion: usize,
    linea: usize,
    columna: usize
}

impl Lexer {
    pub fn nuevo(codigo: &str) -> Self {
        Lexer {
            caracteres: codigo.chars().collect(),
            posicion: 0,
            linea: 1,
            columna: 1
        }
    }

    pub fn tokenizar_todo(&mut self) -> Vec<TokenConPos> {
        let mut tokens = Vec::new();
        while let Some(token) = self.siguiente_token() {
            tokens.push(token);
        }
        tokens
    }

    fn siguiente_token(&mut self) -> Option<TokenConPos> {
        loop {
            self.saltar_espacios();
            if self.posicion >= self.caracteres.len() { 
                return None; 
            }
            if self.caracteres[self.posicion] == '/'
                && self.posicion + 1 < self.caracteres.len()
                && self.caracteres[self.posicion + 1] == '/'
            {
                while self.posicion < self.caracteres.len() && self.caracteres[self.posicion] != '\n' {
                    self.avanzar();
                }
                continue;
            }
            let linea_actual = self.linea;
            let col_actual = self.columna;
            let c = self.caracteres[self.posicion];
            if let Some(token) = self.analizar_token(c) {
                return Some(TokenConPos { token, linea: linea_actual, columna: col_actual });
            }
        }
    }

    fn avanzar(&mut self) {
        if self.posicion < self.caracteres.len() {
            if self.caracteres[self.posicion] == '\n' {
                self.linea += 1;
                self.columna = 1;
            } else {
                self.columna += 1;
            }
            self.posicion += 1;
        }
    }

    fn saltar_espacios(&mut self) {
        while self.posicion < self.caracteres.len() && self.caracteres[self.posicion].is_whitespace() {
            self.avanzar();
        }
    }

    fn analizar_token(&mut self, c: char) -> Option<Token> {
        if c.is_alphabetic() || c == '_' {
            let mut id = String::new();
            while self.posicion < self.caracteres.len()
                && (self.caracteres[self.posicion].is_alphanumeric() || self.caracteres[self.posicion] == '_')
            {
                id.push(self.caracteres[self.posicion]);
                self.avanzar();
            }
            return Some(match id.as_str() {
                "laburo" => Token::Laburo, "externo" => Token::Externo, "si" => Token::Si, "sino" => Token::Sino,
                "mientras" => Token::Mientras, "desde" => Token::Desde, "hasta" => Token::Hasta, "decime" => Token::Decime,
                "devolver" => Token::Devolver, "crear" => Token::Crear, "usar" => Token::Usar, "estructura" => Token::Estructura,
                "intentar" => Token::Intentar, "atrapar" => Token::Atrapar, "lanzar" => Token::Lanzar,
                "quizas" => Token::Quizas, "nada" => Token::Nada, "segun" => Token::Segun, "otro" => Token::Otro,
                "para" => Token::Para, "cada" => Token::Cada, "en" => Token::En, "laburo_anonimo" => Token::LaburoAnonimo,
                "probar" => Token::Probar, "afirmar" => Token::Afirmar,
                // 🆕 Control de flujo de bucles
                "romper" => Token::Romper, "continuar" => Token::Continuar,
                // Tipos de datos
                "i32" => Token::TipoI32, "i64" => Token::TipoI64, "u64" => Token::TipoU64,
                "f32" => Token::TipoF32, "f64" => Token::TipoF64, "texto" => Token::TipoTexto, "vacio" => Token::TipoVacio,
                // 🆕 Tipos y literales booleanos + operadores lógicos en español
                "booleano" => Token::TipoBooleano,
                "verdadero" => Token::Verdadero,
                "falso" => Token::Falso,
                "y" => Token::Y,
                "o" => Token::O,
                "no" => Token::No,
                _ => Token::Identificador(id),
            });
        }
        if c == '0' && self.posicion + 1 < self.caracteres.len() && (self.caracteres[self.posicion + 1] == 'x' || self.caracteres[self.posicion + 1] == 'X') {
            self.avanzar(); self.avanzar();
            let mut hex_str = String::new();
            while self.posicion < self.caracteres.len() && (self.caracteres[self.posicion].is_ascii_hexdigit() || self.caracteres[self.posicion] == '_') {
                if self.caracteres[self.posicion] != '_' { hex_str.push(self.caracteres[self.posicion]); }
                self.avanzar();
            }
            let valor = u64::from_str_radix(&hex_str, 16).unwrap_or(0);
            return Some(Token::NumeroEntero(valor as i64));
        }
        if c.is_ascii_digit() {
            let mut num_str = String::new();
            let mut es_flotante = false;
            while self.posicion < self.caracteres.len() && (self.caracteres[self.posicion].is_ascii_digit() || self.caracteres[self.posicion] == '.') {
                if self.caracteres[self.posicion] == '.' { es_flotante = true; }
                num_str.push(self.caracteres[self.posicion]);
                self.avanzar();
            }
            if es_flotante { return Some(Token::NumeroFlotante(num_str.parse().unwrap_or(0.0))); }
            return Some(Token::NumeroEntero(num_str.parse().unwrap_or(0)));
        }
        // 🛡️ BLINDADO: Soporte completo para secuencias de escape en strings
        if c == '"' {
            self.avanzar();
            let mut texto = String::new();
            while self.posicion < self.caracteres.len() && self.caracteres[self.posicion] != '"' {
                if self.caracteres[self.posicion] == '\\' {
                    self.avanzar();
                    if self.posicion < self.caracteres.len() {
                        match self.caracteres[self.posicion] {
                            'n' => texto.push('\n'),
                            't' => texto.push('\t'),
                            'r' => texto.push('\r'),
                            '\\' => texto.push('\\'),
                            '"' => texto.push('"'),
                            '0' => texto.push('\0'),
                            _ => {
                                texto.push('\\');
                                texto.push(self.caracteres[self.posicion]);
                            }
                        }
                        self.avanzar();
                    }
                } else {
                    texto.push(self.caracteres[self.posicion]);
                    self.avanzar();
                }
            }
            if self.posicion < self.caracteres.len() { self.avanzar(); }
            return Some(Token::TextoLiteral(texto));
        }
        if c == '=' && self.posicion + 1 < self.caracteres.len() && self.caracteres[self.posicion + 1] == '>' {
            self.avanzar(); self.avanzar();
            return Some(Token::Flecha);
        }
        if c == '<' {
            if self.posicion + 2 < self.caracteres.len() && self.caracteres[self.posicion + 1] == '<' && self.caracteres[self.posicion + 2] == '<' {
                self.avanzar(); self.avanzar(); self.avanzar(); return Some(Token::TripleMenorQue);
            }
            if self.posicion + 1 < self.caracteres.len() && self.caracteres[self.posicion + 1] == '<' {
                self.avanzar(); self.avanzar(); return Some(Token::DobleMenorQue);
            }
        }
        if c == '>' {
            if self.posicion + 2 < self.caracteres.len() && self.caracteres[self.posicion + 1] == '>' && self.caracteres[self.posicion + 2] == '>' {
                self.avanzar(); self.avanzar(); self.avanzar(); return Some(Token::TripleMayorQue);
            }
            if self.posicion + 1 < self.caracteres.len() && self.caracteres[self.posicion + 1] == '>' {
                self.avanzar(); self.avanzar(); return Some(Token::DobleMayorQue);
            }
        }
        if c == '!' && self.posicion + 1 < self.caracteres.len() && self.caracteres[self.posicion + 1] == '=' {
            self.avanzar(); self.avanzar();
            return Some(Token::Diferente);
        }
        if !['=', '>', '<', '+', '-', '*', '/', '%', '(', ')', '{', '}', '[', ']', ',', ':', '.', '&', '|', '^', '~', '!'].contains(&c) {
            eprintln!("⚠️ Advertencia: Carácter ignorado '{}' en línea {}, columna {}", c, self.linea, self.columna);
            self.avanzar();
            return None;
        }
        self.avanzar();
        Some(match c {
            '=' => {
                if self.posicion < self.caracteres.len() && self.caracteres[self.posicion] == '=' {
                    self.avanzar(); Token::IgualIgual
                } else { Token::Asignar }
            }
            '>' => {
                if self.posicion < self.caracteres.len() && self.caracteres[self.posicion] == '=' {
                    self.avanzar(); Token::MayorIgualQue
                } else { Token::MayorQue }
            }
            '<' => {
                if self.posicion < self.caracteres.len() && self.caracteres[self.posicion] == '=' {
                    self.avanzar(); Token::MenorIgualQue
                } else { Token::MenorQue }
            }
            '+' => Token::Suma,
            '-' => Token::Resta,
            '*' => Token::Multiplicacion,
            '/' => Token::Division,
            '%' => Token::Modulo,
            '(' => Token::ParentesisAbre,
            ')' => Token::ParentesisCierra,
            '{' => Token::LlaveAbre,
            '}' => Token::LlaveCierra,
            '[' => Token::CorcheteAbre,
            ']' => Token::CorcheteCierra,
            ',' => Token::Coma,
            ':' => Token::DosPuntos,
            '.' => Token::Punto,
            '&' => Token::Ampersand,
            '|' => Token::Pipe,
            '^' => Token::Caret,
            '~' => Token::Tilde,
            _ => unreachable!(),
        })
    }
}
