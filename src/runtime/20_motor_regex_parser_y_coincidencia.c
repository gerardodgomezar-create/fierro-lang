// ==========================================
// MOTOR REGEX (Parser y Coincidencia)
// ==========================================

#define REGEX_MAX_PATRON 512
#define REGEX_MAX_INSTR 1024

typedef enum {
    REGEX_CHAR, REGEX_PUNTO, REGEX_CLASE, REGEX_DIGITO,
    REGEX_PALABRA, REGEX_ESPACIO, REGEX_ANCLA_INI,
    REGEX_ANCLA_FIN, REGEX_SPLIT, REGEX_MATCH
} TipoInstrRegex;

typedef struct {
    TipoInstrRegex tipo;
    int caracter;
    int clase[256];
    int siguiente;
    int bifurcacion;
} InstrRegex;

typedef struct {
    InstrRegex instrucciones[REGEX_MAX_INSTR];
    int longitud;
    int ancla_inicio;
    int ancla_fin;
} RegexCompilado;

static int regex_coincide_instr(const InstrRegex* inst, char c) {
    switch (inst->tipo) {
        case REGEX_CHAR: return inst->caracter == c;
        case REGEX_PUNTO: return 1;
        case REGEX_DIGITO: return isdigit((unsigned char)c);
        case REGEX_PALABRA: return isalnum((unsigned char)c) || c == '_';
        case REGEX_ESPACIO: return isspace((unsigned char)c);
        case REGEX_CLASE: return inst->clase[(unsigned char)c];
        default: return 0;
    }
}

static int regex_ejecutar(const InstrRegex* insts, int pc, const char* texto, int pos) {
    const InstrRegex* inst = &insts[pc];
    switch (inst->tipo) {
        case REGEX_MATCH: return 1;
        case REGEX_ANCLA_INI:
            if (pos == 0) return regex_ejecutar(insts, inst->siguiente, texto, pos);
            return 0;
        case REGEX_ANCLA_FIN:
            if (texto[pos] == '\0') return regex_ejecutar(insts, inst->siguiente, texto, pos);
            return 0;
        case REGEX_SPLIT:
            if (regex_ejecutar(insts, inst->bifurcacion, texto, pos)) return 1;
            return regex_ejecutar(insts, inst->siguiente, texto, pos);
        default:
            if (texto[pos] == '\0') return 0;
            if (regex_coincide_instr(inst, texto[pos])) {
                return regex_ejecutar(insts, inst->siguiente, texto, pos + 1);
            }
            return 0;
    }
}

static int regex_compilar(const char* patron, RegexCompilado* out) {
    out->longitud = 0; out->ancla_inicio = 0; out->ancla_fin = 0;
    int i = 0;
    int len = (int)strlen(patron);
    if (patron[0] == '^') { out->ancla_inicio = 1; i = 1; }
    if (len > 1 && patron[len - 1] == '$') { out->ancla_fin = 1; len--; }
    while (i < len && out->longitud < REGEX_MAX_INSTR - 4) {
        char c = patron[i];
        InstrRegex inst;
        memset(&inst, 0, sizeof(inst));
        inst.siguiente = out->longitud + 1;
        if (c == '.') { inst.tipo = REGEX_PUNTO; i++; }
        else if (c == '[') {
            inst.tipo = REGEX_CLASE;
            memset(inst.clase, 0, sizeof(inst.clase));
            i++;
            int negado = 0;
            if (i < len && patron[i] == '^') { negado = 1; i++; }
            while (i < len && patron[i] != ']') {
                if (i + 2 < len && patron[i + 1] == '-') {
                    char inicio = patron[i], fin = patron[i + 2];
                    for (int ch = inicio; ch <= fin; ch++) inst.clase[(unsigned char)ch] = 1;
                    i += 3;
                } else { inst.clase[(unsigned char)patron[i]] = 1; i++; }
            }
            if (negado) for (int ch = 0; ch < 256; ch++) inst.clase[ch] = !inst.clase[ch];
            if (i < len && patron[i] == ']') i++;
        } else if (c == '\\') {
            i++;
            if (i >= len) break;
            char esc = patron[i];
            if (esc == 'd') inst.tipo = REGEX_DIGITO;
            else if (esc == 'w') inst.tipo = REGEX_PALABRA;
            else if (esc == 's') inst.tipo = REGEX_ESPACIO;
            else { inst.tipo = REGEX_CHAR; inst.caracter = esc; }
            i++;
        } else { inst.tipo = REGEX_CHAR; inst.caracter = c; i++; }
        char quant = (i < len) ? patron[i] : '\0';
        if (quant == '*') {
            inst.tipo = REGEX_SPLIT;
            inst.bifurcacion = out->longitud + 2;
            inst.siguiente = out->longitud;
            i++;
        } else if (quant == '+') {
            int split_idx = out->longitud;
            inst.siguiente = out->longitud + 1; i++;
            out->instrucciones[out->longitud++] = inst;
            memset(&inst, 0, sizeof(inst));
            inst.tipo = REGEX_SPLIT;
            inst.bifurcacion = split_idx;
            inst.siguiente = out->longitud + 1;
            out->instrucciones[out->longitud++] = inst;
            continue;
        } else if (quant == '?') {
            inst.tipo = REGEX_SPLIT;
            inst.bifurcacion = out->longitud + 2;
            i++;
        }
        out->instrucciones[out->longitud++] = inst;
    }
    InstrRegex match_inst;
    memset(&match_inst, 0, sizeof(match_inst));
    match_inst.tipo = REGEX_MATCH;
    out->instrucciones[out->longitud++] = match_inst;
    return 1;
}

long long regex_coincide(const char* patron, const char* texto) {
    if (!patron || !texto) return 0;
    RegexCompilado regex;
    if (!regex_compilar(patron, &regex)) return 0;
    return regex_ejecutar(regex.instrucciones, 0, texto, 0);
}

long long regex_buscar(const char* patron, const char* texto) {
    if (!patron || !texto) return -1;
    RegexCompilado regex;
    if (!regex_compilar(patron, &regex)) return -1;
    int len = (int)strlen(texto);
    for (int pos = 0; pos <= len; pos++) {
        if (regex_ejecutar(regex.instrucciones, 0, texto, pos)) return pos;
    }
    return -1;
}

long long regex_es_email(const char* texto) {
    if (!texto) return 0;
    const char* arroba = strchr(texto, '@');
    if (!arroba || arroba == texto) return 0;
    const char* punto = strchr(arroba + 1, '.');
    if (!punto || punto == arroba + 1) return 0;
    if (strlen(punto + 1) < 2) return 0;
    return 1;
}

long long regex_es_url(const char* texto) {
    if (!texto) return 0;
    if (strncmp(texto, "http://", 7) == 0) return 1;
    if (strncmp(texto, "https://", 8) == 0) return 1;
    if (strncmp(texto, "www.", 4) == 0) return 1;
    return 0;
}

long long regex_es_telefono(const char* texto) {
    if (!texto) return 0;
    int digitos = 0;
    for (int i = 0; texto[i]; i++) {
        if (isdigit((unsigned char)texto[i])) digitos++;
        else if (texto[i] != '+' && texto[i] != '-' && texto[i] != ' ' && texto[i] != '(' && texto[i] != ')') return 0;
    }
    return (digitos >= 7 && digitos <= 15) ? 1 : 0;
}

long long regex_es_numero(const char* texto) {
    if (!texto || !*texto) return 0;
    const char* p = texto;
    if (*p == '-' || *p == '+') p++;
    if (!*p) return 0;
    while (*p) {
        if (!isdigit((unsigned char)*p)) {
            if (*p == '.' && p[1] && isdigit((unsigned char)p[1])) {
                p++;
                while (*p && isdigit((unsigned char)*p)) p++;
                return *p == '\0' ? 1 : 0;
            }
            return 0;
        }
        p++;
    }
    return 1;
}
