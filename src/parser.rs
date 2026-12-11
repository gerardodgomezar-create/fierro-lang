// ==========================================
// 🌳 PARSER - ANÁLISIS SINTÁCTICO
// ==========================================
use crate::lexer::{Token, TokenConPos};
use crate::ast::*;

pub struct Parser {
    tokens: Vec<TokenConPos>,
    posicion: usize,
    eof_token: Token,
}

impl Parser {
    pub fn nuevo(tokens: Vec<TokenConPos>) -> Self {
        Parser {
            tokens,
            posicion: 0,
            eof_token: Token::Identificador("EOF".to_string()),
        }
    }

    fn token_actual(&self) -> &Token {
        self.tokens.get(self.posicion).map(|t| &t.token).unwrap_or(&self.eof_token)
    }

    fn es_eof(&self) -> bool {
        self.posicion >= self.tokens.len()
    }

    fn avanzar(&mut self) {
        if self.posicion < self.tokens.len() {
            self.posicion += 1;
        }
    }

    fn comer(&mut self, esperado: Token) -> Result<(), String> {
        if std::mem::discriminant(self.token_actual()) == std::mem::discriminant(&esperado) {
            self.avanzar();
            Ok(())
        } else {
            Err(format!("Se esperaba {:?}, se encontró {:?}", esperado, self.token_actual()))
        }
    }

    fn coincide(&mut self, esperado: Token) -> bool {
        if std::mem::discriminant(self.token_actual()) == std::mem::discriminant(&esperado) {
            self.avanzar();
            true
        } else {
            false
        }
    }

    pub fn parsear(&mut self) -> ProgramaAST {
        match self.parsear_interno() {
            Ok(programa) => programa,
            Err(e) => {
                eprintln!("\n❌ ERROR DE SINTAXIS:");
                eprintln!("   {}", e);
                std::process::exit(1);
            }
        }
    }

    fn parsear_interno(&mut self) -> Result<ProgramaAST, String> {
        let mut funciones = Vec::new();
        while !self.es_eof() {
            funciones.push(self.parsear_declaracion()?);
        }
        Ok(ProgramaAST { funciones })
    }

    fn parsear_declaracion(&mut self) -> Result<StmtAST, String> {
        match self.token_actual().clone() {
            Token::Laburo => self.parsear_funcion(),
            Token::Externo => self.parsear_funcion_externa(),
            Token::Estructura => self.parsear_estructura(),
            _ => Err(format!("Declaración inválida: {:?}", self.token_actual())),
        }
    }

    fn parsear_funcion_externa(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Externo)?;
        self.comer(Token::Laburo)?;
        let nombre = match self.token_actual().clone() {
            Token::Identificador(n) => { self.avanzar(); n }
            _ => return Err("Se esperaba nombre de función".to_string()),
        };
        self.comer(Token::ParentesisAbre)?;
        let mut parametros = Vec::new();
        while *self.token_actual() != Token::ParentesisCierra && !self.es_eof() {
            let param_nombre = match self.token_actual().clone() {
                Token::Identificador(n) => { self.avanzar(); n }
                _ => return Err("Se esperaba nombre de parámetro".to_string()),
            };
            self.comer(Token::DosPuntos)?;
            let param_tipo = self.parsear_tipo()?;
            parametros.push((param_nombre, param_tipo));
            if *self.token_actual() == Token::Coma { self.avanzar(); }
        }
        self.comer(Token::ParentesisCierra)?;
        self.comer(Token::DosPuntos)?;
        let tipo_retorno = self.parsear_tipo()?;
        Ok(StmtAST::FuncionExterna { nombre, parametros, tipo_retorno })
    }

    fn parsear_funcion(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Laburo)?;
        let nombre = match self.token_actual().clone() {
            Token::Identificador(n) => { self.avanzar(); n }
            _ => return Err("Se esperaba nombre de función".to_string()),
        };
        self.comer(Token::ParentesisAbre)?;
        let mut parametros = Vec::new();
        while *self.token_actual() != Token::ParentesisCierra && !self.es_eof() {
            let param_nombre = match self.token_actual().clone() {
                Token::Identificador(n) => { self.avanzar(); n }
                _ => return Err("Se esperaba nombre de parámetro".to_string()),
            };
            self.comer(Token::DosPuntos)?;
            let param_tipo = self.parsear_tipo()?;
            parametros.push((param_nombre, param_tipo));
            if *self.token_actual() == Token::Coma { self.avanzar(); }
        }
        self.comer(Token::ParentesisCierra)?;
        self.comer(Token::DosPuntos)?;
        let tipo_retorno = self.parsear_tipo()?;
        self.comer(Token::LlaveAbre)?;
        let cuerpo = self.parsear_bloque()?;
        self.comer(Token::LlaveCierra)?;
        Ok(StmtAST::Funcion { nombre, parametros, tipo_retorno, cuerpo })
    }

    fn parsear_estructura(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Estructura)?;
        let nombre = match self.token_actual().clone() {
            Token::Identificador(n) => { self.avanzar(); n }
            _ => return Err("Se esperaba nombre de estructura".to_string()),
        };
        self.comer(Token::LlaveAbre)?;
        let mut campos = Vec::new();
        while *self.token_actual() != Token::LlaveCierra && !self.es_eof() {
            let campo_nombre = match self.token_actual().clone() {
                Token::Identificador(n) => { self.avanzar(); n }
                _ => return Err("Se esperaba nombre de campo".to_string()),
            };
            self.comer(Token::DosPuntos)?;
            let campo_tipo = self.parsear_tipo()?;
            campos.push((campo_nombre, campo_tipo));
            if *self.token_actual() == Token::Coma { self.avanzar(); }
        }
        self.comer(Token::LlaveCierra)?;
        Ok(StmtAST::Estructura { nombre, campos })
    }

    fn parsear_tipo(&mut self) -> Result<TipoDato, String> {
        match self.token_actual().clone() {
            Token::TipoI32 => { self.avanzar(); Ok(TipoDato::I32) }
            Token::TipoI64 => { self.avanzar(); Ok(TipoDato::I64) }
            Token::TipoU64 => { self.avanzar(); Ok(TipoDato::U64) }
            Token::TipoF32 => { self.avanzar(); Ok(TipoDato::F32) }
            Token::TipoF64 => { self.avanzar(); Ok(TipoDato::F64) }
            Token::TipoTexto => { self.avanzar(); Ok(TipoDato::Texto) }
            Token::TipoVacio => { self.avanzar(); Ok(TipoDato::Vacio) }
            Token::TipoBooleano => { self.avanzar(); Ok(TipoDato::Booleano) }
            Token::Quizas => {
                self.avanzar();
                self.comer(Token::MenorQue)?;
                let inner = self.parsear_tipo()?;
                self.comer(Token::MayorQue)?;
                Ok(TipoDato::Opcional(Box::new(inner)))
            }
            Token::Identificador(nombre) if nombre == "lista" => {
                self.avanzar();
                self.comer(Token::MenorQue)?;
                let inner = self.parsear_tipo()?;
                self.comer(Token::MayorQue)?;
                Ok(TipoDato::Lista(Box::new(inner)))
            }
            Token::Identificador(nombre) => {
                self.avanzar();
                Ok(TipoDato::Personalizado(nombre))
            }
            _ => Err(format!("Tipo inválido: {:?}", self.token_actual())),
        }
    }

    fn parsear_bloque(&mut self) -> Result<Vec<StmtAST>, String> {
        let mut sentencias = Vec::new();
        while *self.token_actual() != Token::LlaveCierra
            && *self.token_actual() != Token::Sino
            && *self.token_actual() != Token::Atrapar
            && *self.token_actual() != Token::Otro
            && !self.es_eof()
        {
            sentencias.push(self.parsear_sentencia()?);
        }
        Ok(sentencias)
    }

    fn parsear_sentencia(&mut self) -> Result<StmtAST, String> {
        match self.token_actual().clone() {
            Token::Crear => self.parsear_declaracion_variable(),
            Token::Devolver => self.parsear_devolver(),
            Token::Si => self.parsear_si(),
            Token::Mientras => self.parsear_mientras(),
            Token::Para => self.parsear_para_cada(),
            Token::Desde => self.parsear_desde_hasta(),
            Token::Segun => self.parsear_segun(),
            Token::Intentar => self.parsear_intentar(),
            Token::Lanzar => self.parsear_lanzar(),
            Token::Probar => self.parsear_probar(),
            Token::Afirmar => self.parsear_afirmar(),
            Token::Romper => { self.avanzar(); Ok(StmtAST::Romper) }
            Token::Continuar => { self.avanzar(); Ok(StmtAST::Continuar) }
            Token::Identificador(_) => {
                let nombre = match self.token_actual().clone() {
                    Token::Identificador(n) => { self.avanzar(); n }
                    _ => unreachable!(),
                };
                match self.token_actual().clone() {
                    Token::Asignar => {
                        self.avanzar();
                        let valor = self.parsear_expresion()?;
                        Ok(StmtAST::Asignacion { nombre, valor })
                    }
                    Token::CorcheteAbre => {
                        self.avanzar();
                        let indice = self.parsear_expresion()?;
                        self.comer(Token::CorcheteCierra)?;
                        self.comer(Token::Asignar)?;
                        let valor = self.parsear_expresion()?;
                        Ok(StmtAST::AsignacionIndice { nombre, indice, valor })
                    }
                    Token::Punto => {
                        self.avanzar();
                        let miembro = match self.token_actual().clone() {
                            Token::Identificador(m) => { self.avanzar(); m }
                            _ => return Err("Se esperaba nombre de miembro".to_string()),
                        };
                        self.comer(Token::Asignar)?;
                        let valor = self.parsear_expresion()?;
                        Ok(StmtAST::AsignacionMiembro {
                            objeto: Box::new(ExprAST::Identificador(nombre)),
                            miembro,
                            valor
                        })
                    }
                    _ => {
                        let mut expr = ExprAST::Identificador(nombre);
                        if *self.token_actual() == Token::ParentesisAbre {
                            self.avanzar();
                            let mut args = Vec::new();
                            while *self.token_actual() != Token::ParentesisCierra && !self.es_eof() {
                                args.push(self.parsear_expresion()?);
                                if *self.token_actual() == Token::Coma { self.avanzar(); }
                            }
                            self.comer(Token::ParentesisCierra)?;
                            expr = ExprAST::LlamadaFuncion {
                                nombre: match expr {
                                    ExprAST::Identificador(n) => n,
                                    _ => unreachable!()
                                },
                                argumentos: args,
                            };
                        }
                        Ok(StmtAST::Expresion(expr))
                    }
                }
            }
            _ => Err(format!("Sentencia inválida: {:?}", self.token_actual())),
        }
    }

    fn parsear_declaracion_variable(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Crear)?;
        let nombre = match self.token_actual().clone() {
            Token::Identificador(n) => { self.avanzar(); n }
            _ => return Err("Se esperaba nombre de variable".to_string()),
        };
        self.comer(Token::DosPuntos)?;
        let tipo = self.parsear_tipo()?;
        let valor = if self.coincide(Token::Asignar) {
            Some(self.parsear_expresion()?)
        } else {
            None
        };
        Ok(StmtAST::Declaracion { nombre, tipo, valor })
    }

    fn parsear_devolver(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Devolver)?;
        if *self.token_actual() == Token::LlaveCierra
            || *self.token_actual() == Token::Sino
            || *self.token_actual() == Token::Otro
            || self.es_eof()
        {
            return Ok(StmtAST::Devolver(ExprAST::Nada));
        }
        let expr = self.parsear_expresion()?;
        Ok(StmtAST::Devolver(expr))
    }

    fn parsear_si(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Si)?;
        let condicion = self.parsear_expresion()?;
        self.comer(Token::LlaveAbre)?;
        let entonces = self.parsear_bloque()?;
        self.comer(Token::LlaveCierra)?;
        let sino = if self.coincide(Token::Sino) {
            self.comer(Token::LlaveAbre)?;
            let cs = self.parsear_bloque()?;
            self.comer(Token::LlaveCierra)?;
            Some(cs)
        } else {
            None
        };
        Ok(StmtAST::Si { condicion, entonces, sino })
    }

    fn parsear_mientras(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Mientras)?;
        let condicion = self.parsear_expresion()?;
        self.comer(Token::LlaveAbre)?;
        let cuerpo = self.parsear_bloque()?;
        self.comer(Token::LlaveCierra)?;
        Ok(StmtAST::Mientras { condicion, cuerpo })
    }

    fn parsear_para_cada(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Para)?;
        self.comer(Token::Cada)?;
        let variable = match self.token_actual().clone() {
            Token::Identificador(n) => { self.avanzar(); n }
            _ => return Err("Se esperaba nombre de variable".to_string()),
        };
        self.comer(Token::En)?;
        let iterable = self.parsear_expresion()?;
        self.comer(Token::LlaveAbre)?;
        let cuerpo = self.parsear_bloque()?;
        self.comer(Token::LlaveCierra)?;
        Ok(StmtAST::ParaCada { variable, iterable, cuerpo })
    }

    fn parsear_desde_hasta(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Desde)?;
        let variable = match self.token_actual().clone() {
            Token::Identificador(n) => { self.avanzar(); n }
            _ => return Err("Se esperaba nombre de variable".to_string()),
        };
        self.comer(Token::Asignar)?;
        let inicio = self.parsear_expresion()?;
        self.comer(Token::Hasta)?;
        let fin = self.parsear_expresion()?;
        self.comer(Token::LlaveAbre)?;
        let cuerpo = self.parsear_bloque()?;
        self.comer(Token::LlaveCierra)?;
        Ok(StmtAST::DesdeHasta { variable, inicio, fin, cuerpo })
    }

    fn parsear_segun(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Segun)?;
        let valor = self.parsear_expresion()?;
        self.comer(Token::LlaveAbre)?;
        let mut casos = Vec::new();
        let mut default = None;
        while *self.token_actual() != Token::LlaveCierra && !self.es_eof() {
            if self.coincide(Token::Otro) {
                self.comer(Token::Flecha)?;
                self.comer(Token::LlaveAbre)?;
                let body = self.parsear_bloque()?;
                self.comer(Token::LlaveCierra)?;
                default = Some((ExprAST::Nada, body));
            } else {
                let patron = self.parsear_expresion()?;
                self.comer(Token::Flecha)?;
                self.comer(Token::LlaveAbre)?;
                let body = self.parsear_bloque()?;
                self.comer(Token::LlaveCierra)?;
                casos.push((patron, body));
            }
        }
        self.comer(Token::LlaveCierra)?;
        Ok(StmtAST::Segun { valor, casos, default })
    }

    // 🆕 REESCRITO: Soporta múltiples atrapadores con variable y tipo
    fn parsear_intentar(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Intentar)?;
        self.comer(Token::LlaveAbre)?;
        let cuerpo = self.parsear_bloque()?;
        self.comer(Token::LlaveCierra)?;

        let mut atrapadores = Vec::new();
        while self.coincide(Token::Atrapar) {
            let variable = match self.token_actual().clone() {
                Token::Identificador(n) => { self.avanzar(); n }
                _ => return Err("Se esperaba nombre de variable en 'atrapar'".to_string()),
            };
            self.comer(Token::DosPuntos)?;
            let tipo = self.parsear_tipo()?;
            self.comer(Token::LlaveAbre)?;
            let cuerpo_atrapador = self.parsear_bloque()?;
            self.comer(Token::LlaveCierra)?;
            atrapadores.push(Atrapador {
                variable,
                tipo,
                cuerpo: cuerpo_atrapador,
            });
        }

        if atrapadores.is_empty() {
            return Err("'intentar' requiere al menos un 'atrapar'".to_string());
        }

        Ok(StmtAST::Intentar { cuerpo, atrapadores })
    }

    fn parsear_lanzar(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Lanzar)?;
        let expr = self.parsear_expresion()?;
        Ok(StmtAST::Lanzar(expr))
    }

    fn parsear_probar(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Probar)?;
        let nombre = match self.token_actual().clone() {
            Token::TextoLiteral(s) => { self.avanzar(); s }
            _ => return Err("Se esperaba nombre de prueba".to_string()),
        };
        self.comer(Token::LlaveAbre)?;
        let cuerpo = self.parsear_bloque()?;
        self.comer(Token::LlaveCierra)?;
        Ok(StmtAST::Probar { nombre, cuerpo })
    }

    fn parsear_afirmar(&mut self) -> Result<StmtAST, String> {
        self.comer(Token::Afirmar)?;
        let cond = self.parsear_expresion()?;
        Ok(StmtAST::Afirmar(cond))
    }

    fn parsear_expresion(&mut self) -> Result<ExprAST, String> {
        self.parsear_or()
    }

    fn parsear_or(&mut self) -> Result<ExprAST, String> {
        let mut izq = self.parsear_and()?;
        while *self.token_actual() == Token::Pipe || *self.token_actual() == Token::O {
            self.avanzar();
            let der = self.parsear_and()?;
            izq = ExprAST::Binaria {
                izq: Box::new(izq),
                op: "|".to_string(),
                der: Box::new(der)
            };
        }
        Ok(izq)
    }

    fn parsear_and(&mut self) -> Result<ExprAST, String> {
        let mut izq = self.parsear_xor()?;
        while *self.token_actual() == Token::Ampersand || *self.token_actual() == Token::Y {
            self.avanzar();
            let der = self.parsear_xor()?;
            izq = ExprAST::Binaria {
                izq: Box::new(izq),
                op: "&".to_string(),
                der: Box::new(der)
            };
        }
        Ok(izq)
    }

    fn parsear_xor(&mut self) -> Result<ExprAST, String> {
        let mut izq = self.parsear_comparacion()?;
        while *self.token_actual() == Token::Caret {
            self.avanzar();
            let der = self.parsear_comparacion()?;
            izq = ExprAST::Binaria {
                izq: Box::new(izq),
                op: "^".to_string(),
                der: Box::new(der)
            };
        }
        Ok(izq)
    }

    fn parsear_comparacion(&mut self) -> Result<ExprAST, String> {
        let mut izq = self.parsear_shift()?;
        loop {
            let op = match self.token_actual() {
                Token::IgualIgual => "==",
                Token::Diferente => "!=",
                Token::MenorQue => "<",
                Token::MayorQue => ">",
                Token::MenorIgualQue => "<=",
                Token::MayorIgualQue => ">=",
                _ => break,
            };
            self.avanzar();
            let der = self.parsear_shift()?;
            izq = ExprAST::Binaria {
                izq: Box::new(izq),
                op: op.to_string(),
                der: Box::new(der)
            };
        }
        Ok(izq)
    }

    fn parsear_shift(&mut self) -> Result<ExprAST, String> {
        let mut izq = self.parsear_termino()?;
        loop {
            let op = match self.token_actual() {
                Token::DobleMenorQue => "<<",
                Token::DobleMayorQue => ">>",
                Token::TripleMenorQue => "<<<",
                Token::TripleMayorQue => ">>>",
                _ => break,
            };
            self.avanzar();
            let der = self.parsear_termino()?;
            izq = ExprAST::Binaria {
                izq: Box::new(izq),
                op: op.to_string(),
                der: Box::new(der)
            };
        }
        Ok(izq)
    }

    fn parsear_termino(&mut self) -> Result<ExprAST, String> {
        let mut izq = self.parsear_factor()?;
        loop {
            let op = match self.token_actual() {
                Token::Suma => "+",
                Token::Resta => "-",
                _ => break,
            };
            self.avanzar();
            let der = self.parsear_factor()?;
            izq = ExprAST::Binaria {
                izq: Box::new(izq),
                op: op.to_string(),
                der: Box::new(der)
            };
        }
        Ok(izq)
    }

    fn parsear_factor(&mut self) -> Result<ExprAST, String> {
        let mut izq = self.parsear_unario()?;
        loop {
            let op = match self.token_actual() {
                Token::Multiplicacion => "*",
                Token::Division => "/",
                Token::Modulo => "%",
                _ => break,
            };
            self.avanzar();
            let der = self.parsear_unario()?;
            izq = ExprAST::Binaria {
                izq: Box::new(izq),
                op: op.to_string(),
                der: Box::new(der)
            };
        }
        Ok(izq)
    }

    fn parsear_unario(&mut self) -> Result<ExprAST, String> {
        match self.token_actual().clone() {
            Token::Tilde | Token::No => {
                self.avanzar();
                let expr = self.parsear_unario()?;
                Ok(ExprAST::NoBitwise(Box::new(expr)))
            }
            Token::Resta => {
                self.avanzar();
                let expr = self.parsear_unario()?;
                Ok(ExprAST::Negacion(Box::new(expr)))
            }
            _ => self.parsear_postfijo(),
        }
    }

    fn parsear_postfijo(&mut self) -> Result<ExprAST, String> {
        let mut expr = self.parsear_primario()?;
        loop {
            match self.token_actual().clone() {
                Token::Punto => {
                    self.avanzar();
                    let miembro = match self.token_actual().clone() {
                        Token::Identificador(m) => { self.avanzar(); m }
                        _ => return Err("Se esperaba nombre de miembro".to_string()),
                    };
                    expr = ExprAST::AccesoMiembro {
                        objeto: Box::new(expr),
                        miembro
                    };
                }
                Token::CorcheteAbre => {
                    self.avanzar();
                    let indice = self.parsear_expresion()?;
                    self.comer(Token::CorcheteCierra)?;
                    expr = ExprAST::Indexar {
                        objeto: Box::new(expr),
                        indice: Box::new(indice)
                    };
                }
                Token::ParentesisAbre => {
                    if let ExprAST::Identificador(nombre) = expr {
                        self.avanzar();
                        let mut args = Vec::new();
                        while *self.token_actual() != Token::ParentesisCierra && !self.es_eof() {
                            args.push(self.parsear_expresion()?);
                            if *self.token_actual() == Token::Coma { self.avanzar(); }
                        }
                        self.comer(Token::ParentesisCierra)?;
                        expr = ExprAST::LlamadaFuncion { nombre, argumentos: args };
                    } else {
                        break;
                    }
                }
                // 🆕 Operador de propagación ?
                Token::Interrogacion => {
                    self.avanzar();
                    expr = ExprAST::Propagar(Box::new(expr));
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parsear_primario(&mut self) -> Result<ExprAST, String> {
        match self.token_actual().clone() {
            Token::NumeroEntero(n) => { self.avanzar(); Ok(ExprAST::Entero(n)) }
            Token::NumeroFlotante(f) => { self.avanzar(); Ok(ExprAST::Flotante(f)) }
            Token::TextoLiteral(s) => { self.avanzar(); Ok(ExprAST::Texto(s)) }
            Token::Nada => { self.avanzar(); Ok(ExprAST::Nada) }
            Token::Verdadero => { self.avanzar(); Ok(ExprAST::Booleano(true)) }
            Token::Falso => { self.avanzar(); Ok(ExprAST::Booleano(false)) }
            Token::CorcheteAbre => {
                self.avanzar();
                let mut elementos = Vec::new();
                while *self.token_actual() != Token::CorcheteCierra && !self.es_eof() {
                    elementos.push(self.parsear_expresion()?);
                    if *self.token_actual() == Token::Coma { self.avanzar(); }
                }
                self.comer(Token::CorcheteCierra)?;
                Ok(ExprAST::Lista(elementos))
            }
            Token::Identificador(nombre) => {
                self.avanzar();
                Ok(ExprAST::Identificador(nombre))
            }
            Token::Laburo => self.parsear_laburo_anonimo(),
            Token::ParentesisAbre => {
                self.avanzar();
                let expr = self.parsear_expresion()?;
                self.comer(Token::ParentesisCierra)?;
                Ok(expr)
            }
            _ => Err(format!("Expresión inválida: {:?}", self.token_actual())),
        }
    }

    fn parsear_laburo_anonimo(&mut self) -> Result<ExprAST, String> {
        self.comer(Token::Laburo)?;
        self.comer(Token::ParentesisAbre)?;
        let mut parametros = Vec::new();
        while *self.token_actual() != Token::ParentesisCierra && !self.es_eof() {
            let param_nombre = match self.token_actual().clone() {
                Token::Identificador(n) => { self.avanzar(); n }
                _ => return Err("Se esperaba nombre de parámetro".to_string()),
            };
            self.comer(Token::DosPuntos)?;
            let param_tipo = self.parsear_tipo()?;
            parametros.push((param_nombre, param_tipo));
            if *self.token_actual() == Token::Coma { self.avanzar(); }
        }
        self.comer(Token::ParentesisCierra)?;
        self.comer(Token::DosPuntos)?;
        let tipo_retorno = self.parsear_tipo()?;
        self.comer(Token::LlaveAbre)?;
        let cuerpo = self.parsear_bloque()?;
        self.comer(Token::LlaveCierra)?;
        Ok(ExprAST::LaburoAnonimo { parametros, tipo_retorno, cuerpo })
    }
}
