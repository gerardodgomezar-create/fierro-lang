// ==========================================
// 🆕 MOTOR DE EXPRESIONES (Horizonte 1)
// ==========================================

#define EXP_MAX_TOK   256
#define EXP_MAX_PILA  128
#define EXP_MAX_NOM   32

typedef enum {
    EXP_NUM, EXP_OPER, EXP_ABRE, EXP_CIERRA, EXP_COMA, EXP_FUNC, EXP_FIN
} ExpTipoTok;

typedef struct {
    ExpTipoTok tipo;
    double num;
    char op;
    char nombre[EXP_MAX_NOM];
} ExpTok;

static char exp_error_buf[180] = "";
static int exp_grados = 0;

static void exp_error(const char* msg) {
    snprintf(exp_error_buf, sizeof(exp_error_buf), "%s", msg);
}

const char* expresiones_error(void) { return exp_error_buf; }
void expresiones_modo_grados(long long activo) { exp_grados = activo ? 1 : 0; }
long long expresiones_es_grados(void) { return (long long)exp_grados; }

static double exp_a_radianes(double v) {
    return exp_grados ? (v * 3.14159265358979323846 / 180.0) : v;
}

static int exp_precedencia(char op) {
    if (op == 'n' || op == 'p') return 5;
    if (op == '^') return 4;
    if (op == '*' || op == '/' || op == '%') return 3;
    if (op == '+' || op == '-') return 2;
    return 0;
}

static int exp_asoc_derecha(char op) {
    return (op == '^' || op == 'n' || op == 'p') ? 1 : 0;
}

static int exp_aridad(const char* n) {
    if (strcmp(n, "potencia") == 0) return 2;
    if (strcmp(n, "seno") == 0 || strcmp(n, "sin") == 0) return 1;
    if (strcmp(n, "coseno") == 0 || strcmp(n, "cos") == 0) return 1;
    if (strcmp(n, "tangente") == 0 || strcmp(n, "tan") == 0) return 1;
    if (strcmp(n, "raiz") == 0 || strcmp(n, "sqrt") == 0) return 1;
    if (strcmp(n, "log") == 0 || strcmp(n, "ln") == 0) return 1;
    if (strcmp(n, "log10") == 0) return 1;
    if (strcmp(n, "abs") == 0) return 1;
    if (strcmp(n, "exp") == 0) return 1;
    if (strcmp(n, "redondear") == 0) return 1;
    return -1;
}

static int exp_tokenizar(const char* s, ExpTok* out, int max) {
    int i = 0, n = 0;
    if (!s) { exp_error("Expresión nula"); return -1; }
    while (s[i]) {
        unsigned char c = (unsigned char)s[i];
        if (isspace(c)) { i++; continue; }
        if (n >= max - 1) { exp_error("Expresión demasiado larga"); return -1; }
        if (isdigit(c) || (c == '.' && isdigit((unsigned char)s[i+1]))) {
            char* fin = NULL;
            double v = strtod(&s[i], &fin);
            if (!fin || fin == &s[i]) { exp_error("Número mal formado"); return -1; }
            out[n].tipo = EXP_NUM; out[n].num = v; out[n].op = 0; out[n].nombre[0] = '\0';
            n++; i = (int)(fin - s); continue;
        }
        if (isalpha(c) || c == '_') {
            int j = 0;
            while ((isalnum((unsigned char)s[i]) || s[i] == '_') && j < EXP_MAX_NOM - 1) {
                out[n].nombre[j++] = (char)tolower((unsigned char)s[i]); i++;
            }
            out[n].nombre[j] = '\0';
            while (isalnum((unsigned char)s[i]) || s[i] == '_') i++;
            if (strcmp(out[n].nombre, "pi") == 0) {
                out[n].tipo = EXP_NUM; out[n].num = 3.14159265358979323846;
            } else if (strcmp(out[n].nombre, "e") == 0) {
                out[n].tipo = EXP_NUM; out[n].num = 2.71828182845904523536;
            } else if (exp_aridad(out[n].nombre) > 0) {
                out[n].tipo = EXP_FUNC;
            } else {
                char msg[180];
                snprintf(msg, sizeof(msg), "Función desconocida: '%s'", out[n].nombre);
                exp_error(msg); return -1;
            }
            out[n].op = 0; n++; continue;
        }
        if (c == '+' || c == '-' || c == '*' || c == '/' || c == '^' || c == '%') {
            out[n].tipo = EXP_OPER; out[n].op = (char)c; out[n].num = 0; out[n].nombre[0] = '\0';
            n++; i++; continue;
        }
        if (c == '(') { out[n].tipo = EXP_ABRE; out[n].op = '('; out[n].num = 0; out[n].nombre[0] = '\0'; n++; i++; continue; }
        if (c == ')') { out[n].tipo = EXP_CIERRA; out[n].op = ')'; out[n].num = 0; out[n].nombre[0] = '\0'; n++; i++; continue; }
        if (c == ',') { out[n].tipo = EXP_COMA; out[n].op = ','; out[n].num = 0; out[n].nombre[0] = '\0'; n++; i++; continue; }
        char msg[180];
        snprintf(msg, sizeof(msg), "Carácter inválido: '%c'", (char)c);
        exp_error(msg); return -1;
    }
    out[n].tipo = EXP_FIN; out[n].op = 0; out[n].num = 0; out[n].nombre[0] = '\0';
    return n;
}

static int exp_a_rpn(ExpTok* tok, int n, ExpTok* sal, int max) {
    ExpTok pila[EXP_MAX_PILA];
    int tope = 0, ns = 0, i;
    int prev_valor = 0;
    for (i = 0; i < n; i++) {
        ExpTok t = tok[i];
        if (ns >= max - 1) { exp_error("Expresión demasiado compleja"); return -1; }
        switch (t.tipo) {
            case EXP_NUM: sal[ns++] = t; prev_valor = 1; break;
            case EXP_FUNC:
                if (tope >= EXP_MAX_PILA - 1) { exp_error("Pila de operadores llena"); return -1; }
                pila[tope++] = t; prev_valor = 0; break;
            case EXP_COMA:
                while (tope > 0 && pila[tope-1].tipo != EXP_ABRE) {
                    if (ns >= max - 1) { exp_error("Expresión demasiado compleja"); return -1; }
                    sal[ns++] = pila[--tope];
                }
                if (tope == 0) { exp_error("Coma fuera de paréntesis"); return -1; }
                prev_valor = 0; break;
            case EXP_ABRE:
                if (tope >= EXP_MAX_PILA - 1) { exp_error("Pila de operadores llena"); return -1; }
                pila[tope++] = t; prev_valor = 0; break;
            case EXP_CIERRA:
                while (tope > 0 && pila[tope-1].tipo != EXP_ABRE) {
                    if (ns >= max - 1) { exp_error("Expresión demasiado compleja"); return -1; }
                    sal[ns++] = pila[--tope];
                }
                if (tope == 0) { exp_error("Paréntesis ')' sin abrir"); return -1; }
                tope--;
                if (tope > 0 && pila[tope-1].tipo == EXP_FUNC) {
                    if (ns >= max - 1) { exp_error("Expresión demasiado compleja"); return -1; }
                    sal[ns++] = pila[--tope];
                }
                prev_valor = 1; break;
            case EXP_OPER: {
                char op = t.op;
                if ((op == '-' || op == '+') && !prev_valor) op = (op == '-') ? 'n' : 'p';
                while (tope > 0) {
                    ExpTok top = pila[tope-1];
                    if (top.tipo == EXP_ABRE) break;
                    if (top.tipo == EXP_FUNC) { sal[ns++] = pila[--tope]; continue; }
                    int pt = exp_precedencia(top.op);
                    int pc = exp_precedencia(op);
                    if (pt > pc || (pt == pc && !exp_asoc_derecha(op))) {
                        if (ns >= max - 1) { exp_error("Expresión demasiado compleja"); return -1; }
                        sal[ns++] = pila[--tope];
                    } else break;
                }
                if (tope >= EXP_MAX_PILA - 1) { exp_error("Pila de operadores llena"); return -1; }
                t.op = op; pila[tope++] = t; prev_valor = 0; break;
            }
            default: break;
        }
    }
    while (tope > 0) {
        ExpTok top = pila[--tope];
        if (top.tipo == EXP_ABRE) { exp_error("Paréntesis '(' sin cerrar"); return -1; }
        if (ns >= max - 1) { exp_error("Expresión demasiado compleja"); return -1; }
        sal[ns++] = top;
    }
    sal[ns].tipo = EXP_FIN;
    return ns;
}

static int exp_evaluar_rpn(ExpTok* rpn, int n, double* resultado) {
    double pila[EXP_MAX_PILA];
    int tope = 0, i;
    for (i = 0; i < n; i++) {
        ExpTok t = rpn[i];
        if (t.tipo == EXP_NUM) {
            if (tope >= EXP_MAX_PILA - 1) { exp_error("Pila de valores llena"); return 0; }
            pila[tope++] = t.num; continue;
        }
        if (t.tipo == EXP_FUNC) {
            int ar = exp_aridad(t.nombre);
            double a, b, r;
            if (ar < 0) { exp_error("Función desconocida en evaluación"); return 0; }
            if (tope < ar) {
                char msg[180];
                snprintf(msg, sizeof(msg), "'%s' espera %d argumento(s)", t.nombre, ar);
                exp_error(msg); return 0;
            }
            if (ar == 2) {
                b = pila[--tope]; a = pila[--tope]; r = pow(a, b);
            } else {
                a = pila[--tope];
                if (strcmp(t.nombre, "seno") == 0 || strcmp(t.nombre, "sin") == 0) r = sin(exp_a_radianes(a));
                else if (strcmp(t.nombre, "coseno") == 0 || strcmp(t.nombre, "cos") == 0) r = cos(exp_a_radianes(a));
                else if (strcmp(t.nombre, "tangente") == 0 || strcmp(t.nombre, "tan") == 0) r = tan(exp_a_radianes(a));
                else if (strcmp(t.nombre, "raiz") == 0 || strcmp(t.nombre, "sqrt") == 0) {
                    if (a < 0) { exp_error("raiz() de un negativo no es real"); return 0; }
                    r = sqrt(a);
                }
                else if (strcmp(t.nombre, "log") == 0 || strcmp(t.nombre, "ln") == 0) {
                    if (a <= 0) { exp_error("logaritmo() requiere valor mayor que 0"); return 0; }
                    r = log(a);
                }
                else if (strcmp(t.nombre, "log10") == 0) {
                    if (a <= 0) { exp_error("log10() requiere valor mayor que 0"); return 0; }
                    r = log10(a);
                }
                else if (strcmp(t.nombre, "abs") == 0) r = fabs(a);
                else if (strcmp(t.nombre, "exp") == 0) r = exp(a);
                else if (strcmp(t.nombre, "redondear") == 0) r = round(a);
                else { exp_error("Función no implementada"); return 0; }
            }
            if (!isfinite(r)) { exp_error("Resultado no finito (overflow o dominio)"); return 0; }
            if (tope >= EXP_MAX_PILA - 1) { exp_error("Pila de valores llena"); return 0; }
            pila[tope++] = r; continue;
        }
        if (t.tipo == EXP_OPER) {
            double a, b, r;
            if (t.op == 'n' || t.op == 'p') {
                if (tope < 1) { exp_error("Falta operando para el signo"); return 0; }
                a = pila[--tope]; r = (t.op == 'n') ? -a : a;
            } else {
                if (tope < 2) {
                    char msg[180];
                    snprintf(msg, sizeof(msg), "Falta un operando para '%c'", t.op);
                    exp_error(msg); return 0;
                }
                b = pila[--tope]; a = pila[--tope];
                switch (t.op) {
                    case '+': r = a + b; break;
                    case '-': r = a - b; break;
                    case '*': r = a * b; break;
                    case '/':
                        if (b == 0.0) { exp_error("División por cero"); return 0; }
                        r = a / b; break;
                    case '%':
                        if (b == 0.0) { exp_error("Módulo por cero"); return 0; }
                        r = fmod(a, b); break;
                    case '^': r = pow(a, b); break;
                    default: exp_error("Operador desconocido"); return 0;
                }
            }
            if (!isfinite(r)) { exp_error("Resultado no finito (overflow o dominio)"); return 0; }
            if (tope >= EXP_MAX_PILA - 1) { exp_error("Pila de valores llena"); return 0; }
            pila[tope++] = r; continue;
        }
    }
    if (tope != 1) { exp_error("Expresión incompleta"); return 0; }
    *resultado = pila[0];
    return 1;
}

double expresiones_evaluar(const char* expr) {
    ExpTok tok[EXP_MAX_TOK], rpn[EXP_MAX_TOK];
    int n, nr;
    double valor = 0.0;
    exp_error_buf[0] = '\0';
    if (!expr || !expr[0]) { exp_error("Expresión vacía"); return 0.0; }
    n = exp_tokenizar(expr, tok, EXP_MAX_TOK);
    if (n < 0) return 0.0;
    if (n == 0) { exp_error("Expresión vacía"); return 0.0; }
    nr = exp_a_rpn(tok, n, rpn, EXP_MAX_TOK);
    if (nr < 0) return 0.0;
    if (!exp_evaluar_rpn(rpn, nr, &valor)) return 0.0;
    return valor;
}

long long expresiones_valida(const char* expr) {
    expresiones_evaluar(expr);
    return exp_error_buf[0] == '\0' ? 1 : 0;
}

const char* expresiones_a_texto(const char* expr) {
    double v = expresiones_evaluar(expr);
    if (exp_error_buf[0] != '\0') return exp_error_buf;
    return f64_a_texto(v);
}

long long expresiones_cantidad_tokens(const char* expr) {
    ExpTok tok[EXP_MAX_TOK];
    int n;
    exp_error_buf[0] = '\0';
    if (!expr) return 0;
    n = exp_tokenizar(expr, tok, EXP_MAX_TOK);
    return n < 0 ? 0 : (long long)n;
}
