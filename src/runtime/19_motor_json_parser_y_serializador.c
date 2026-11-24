// ==========================================
// MOTOR JSON (Parser y Serializador)
// ==========================================

typedef enum {
    JSON_NULO = 0, JSON_BOOLEANO = 1, JSON_NUMERO = 2,
    JSON_TEXTO = 3, JSON_ARRAY = 4, JSON_OBJETO = 5
} TipoJson;

typedef struct JsonNodo {
    uint64_t centinela;
    TipoJson tipo;
    union {
        int booleano;
        double numero;
        char* texto;
        struct { struct JsonNodo** elementos; int longitud; int capacidad; } lista;
        struct { char** claves; struct JsonNodo** valores; int longitud; int capacidad; } objeto;
    } datos;
} JsonNodo;

static void json_skip_whitespace(const char** p) {
    while (**p && isspace((unsigned char)**p)) (*p)++;
}

static JsonNodo* json_parse_value(const char** p);

static char* json_parse_string_raw(const char** p) {
    if (**p != '"') return NULL;
    (*p)++;
    const char* inicio = *p;
    int len = 0;
    while (**p && **p != '"') {
        if (**p == '\\') (*p)++;
        (*p)++; len++;
    }
    char* str = (char*)malloc(len + 1);
    if (!str) exit(1);
    const char* src = inicio;
    char* dst = str;
    while (src < *p) {
        if (*src == '\\') {
            src++;
            switch (*src) {
                case 'n': *dst++ = '\n'; break;
                case 't': *dst++ = '\t'; break;
                case 'r': *dst++ = '\r'; break;
                case '"': *dst++ = '"'; break;
                case '\\': *dst++ = '\\'; break;
                default: *dst++ = *src; break;
            }
        } else { *dst++ = *src; }
        src++;
    }
    *dst = '\0';
    if (**p == '"') (*p)++;
    return str;
}

static JsonNodo* json_parse_value(const char** p) {
    json_skip_whitespace(p);
    JsonNodo* nodo = (JsonNodo*)calloc(1, sizeof(JsonNodo));
    if (!nodo) exit(1);
    nodo->centinela = FIERRO_TAG_VIVO;
    if (**p == '"') {
        nodo->tipo = JSON_TEXTO;
        nodo->datos.texto = json_parse_string_raw(p);
    } else if (**p == '{') {
        nodo->tipo = JSON_OBJETO; (*p)++;
        nodo->datos.objeto.capacidad = 8;
        nodo->datos.objeto.claves = (char**)malloc(sizeof(char*) * 8);
        nodo->datos.objeto.valores = (JsonNodo**)malloc(sizeof(JsonNodo*) * 8);
        nodo->datos.objeto.longitud = 0;
        json_skip_whitespace(p);
        if (**p == '}') { (*p)++; _count_json_vivos++; _bytes_json_usados += sizeof(JsonNodo); return nodo; }
        while (**p) {
            json_skip_whitespace(p);
            if (**p == '}') { (*p)++; break; }
            char* clave = json_parse_string_raw(p);
            json_skip_whitespace(p);
            if (**p == ':') (*p)++;
            JsonNodo* valor = json_parse_value(p);
            if (nodo->datos.objeto.longitud >= nodo->datos.objeto.capacidad) {
                nodo->datos.objeto.capacidad *= 2;
                nodo->datos.objeto.claves = (char**)realloc(nodo->datos.objeto.claves, sizeof(char*) * nodo->datos.objeto.capacidad);
                nodo->datos.objeto.valores = (JsonNodo**)realloc(nodo->datos.objeto.valores, sizeof(JsonNodo*) * nodo->datos.objeto.capacidad);
            }
            nodo->datos.objeto.claves[nodo->datos.objeto.longitud] = clave;
            nodo->datos.objeto.valores[nodo->datos.objeto.longitud] = valor;
            nodo->datos.objeto.longitud++;
            json_skip_whitespace(p);
            if (**p == ',') { (*p)++; continue; }
            if (**p == '}') { (*p)++; break; }
        }
    } else if (**p == '[') {
        nodo->tipo = JSON_ARRAY; (*p)++;
        nodo->datos.lista.capacidad = 8;
        nodo->datos.lista.elementos = (JsonNodo**)malloc(sizeof(JsonNodo*) * 8);
        nodo->datos.lista.longitud = 0;
        json_skip_whitespace(p);
        if (**p == ']') { (*p)++; _count_json_vivos++; _bytes_json_usados += sizeof(JsonNodo); return nodo; }
        while (**p) {
            JsonNodo* valor = json_parse_value(p);
            if (nodo->datos.lista.longitud >= nodo->datos.lista.capacidad) {
                nodo->datos.lista.capacidad *= 2;
                nodo->datos.lista.elementos = (JsonNodo**)realloc(nodo->datos.lista.elementos, sizeof(JsonNodo*) * nodo->datos.lista.capacidad);
            }
            nodo->datos.lista.elementos[nodo->datos.lista.longitud++] = valor;
            json_skip_whitespace(p);
            if (**p == ',') { (*p)++; continue; }
            if (**p == ']') { (*p)++; break; }
        }
    } else if (**p == 't' || **p == 'f') {
        nodo->tipo = JSON_BOOLEANO;
        if (**p == 't') { nodo->datos.booleano = 1; (*p) += 4; }
        else { nodo->datos.booleano = 0; (*p) += 5; }
    } else if (**p == 'n') {
        nodo->tipo = JSON_NULO; (*p) += 4;
    } else if (**p == '-' || isdigit((unsigned char)**p)) {
        nodo->tipo = JSON_NUMERO;
        char* fin;
        nodo->datos.numero = strtod(*p, &fin);
        *p = fin;
    }
    _count_json_vivos++;
    _bytes_json_usados += sizeof(JsonNodo);
    return nodo;
}

long long json_parse(const char* texto) {
    if (!texto) return 0;
    const char* p = texto;
    JsonNodo* raiz = json_parse_value(&p);
    return (long long)raiz;
}

long long json_tipo(long long handle) {
    JsonNodo* n = (JsonNodo*)handle;
    FIERRO_CHECK(n, "JsonNodo");
    return (long long)n->tipo;
}

double json_a_numero(long long handle) {
    JsonNodo* n = (JsonNodo*)handle;
    FIERRO_CHECK(n, "JsonNodo");
    if (n->tipo == JSON_NUMERO) return n->datos.numero;
    return 0.0;
}

const char* json_a_texto(long long handle) {
    JsonNodo* n = (JsonNodo*)handle;
    FIERRO_CHECK(n, "JsonNodo");
    if (n->tipo == JSON_TEXTO) return n->datos.texto ? n->datos.texto : "";
    return "";
}

long long json_obtener(long long handle, const char* clave) {
    JsonNodo* n = (JsonNodo*)handle;
    FIERRO_CHECK(n, "JsonNodo");
    if (!clave) return 0;
    if (n->tipo != JSON_OBJETO) return 0;
    for (int i = 0; i < n->datos.objeto.longitud; i++) {
        if (strcmp(n->datos.objeto.claves[i], clave) == 0) {
            return (long long)n->datos.objeto.valores[i];
        }
    }
    return 0;
}

long long json_indice(long long handle, long long indice) {
    JsonNodo* n = (JsonNodo*)handle;
    FIERRO_CHECK(n, "JsonNodo");
    if (n->tipo != JSON_ARRAY) return 0;
    if (indice < 0 || indice >= n->datos.lista.longitud) return 0;
    return (long long)n->datos.lista.elementos[indice];
}

long long json_longitud(long long handle) {
    JsonNodo* n = (JsonNodo*)handle;
    FIERRO_CHECK(n, "JsonNodo");
    if (n->tipo == JSON_ARRAY) return n->datos.lista.longitud;
    if (n->tipo == JSON_OBJETO) return n->datos.objeto.longitud;
    return 0;
}

void json_liberar(long long handle) {
    if (!handle) return;
    JsonNodo* n = (JsonNodo*)handle;
    if (n->centinela == FIERRO_TAG_LIBERADO) {
        fprintf(stderr, "❌ PANIC [fierro][JsonNodo]: Double free\n"); exit(1);
    }
    if (n->centinela != FIERRO_TAG_VIVO) {
        fprintf(stderr, "❌ PANIC [fierro][JsonNodo]: Handle inválido\n"); exit(1);
    }
    n->centinela = FIERRO_TAG_LIBERADO;
    if (n->tipo == JSON_TEXTO) { free(n->datos.texto); }
    else if (n->tipo == JSON_ARRAY) {
        for (int i = 0; i < n->datos.lista.longitud; i++) json_liberar((long long)n->datos.lista.elementos[i]);
        free(n->datos.lista.elementos);
    } else if (n->tipo == JSON_OBJETO) {
        for (int i = 0; i < n->datos.objeto.longitud; i++) {
            free(n->datos.objeto.claves[i]);
            json_liberar((long long)n->datos.objeto.valores[i]);
        }
        free(n->datos.objeto.claves);
        free(n->datos.objeto.valores);
    }
    free(n);
    _count_json_vivos--;
    _bytes_json_usados -= sizeof(JsonNodo);
}
