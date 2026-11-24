// ==========================================
// STRINGS DINÁMICOS
// ==========================================

typedef struct {
    uint64_t centinela;
    char* buffer;
    uint64_t longitud;
    uint64_t capacidad;
} TextoDinamico;

void* td_nuevo() {
    TextoDinamico* td = (TextoDinamico*)malloc(sizeof(TextoDinamico));
    if (!td) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); exit(1); }
    td->centinela = FIERRO_TAG_VIVO;
    td->capacidad = 16;
    td->longitud = 0;
    td->buffer = (char*)malloc(td->capacidad);
    if (!td->buffer) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); free(td); exit(1); }
    td->buffer[0] = '\0';
    _count_td_vivos++;
    _bytes_td_usados += sizeof(TextoDinamico) + td->capacidad;
    return (void*)td;
}

void* td_desde_texto(const char* texto) {
    TextoDinamico* td = (TextoDinamico*)td_nuevo();
    if (!texto) return (void*)td;
    uint64_t len = strlen(texto);
    if (len + 1 > td->capacidad) {
        _bytes_td_usados -= td->capacidad;
        td->capacidad = len + 1;
        td->buffer = (char*)realloc(td->buffer, td->capacidad);
        if (!td->buffer) { fprintf(stderr, "❌ PANIC: realloc falló\n"); exit(1); }
        _bytes_td_usados += td->capacidad;
    }
    memcpy(td->buffer, texto, len + 1);
    td->longitud = len;
    return (void*)td;
}

void td_liberar(void* td_ptr) {
    if (!td_ptr) return;
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    if (td->centinela == FIERRO_TAG_LIBERADO) {
        fprintf(stderr, "❌ PANIC [fierro][TextoDinamico]: Double free\n"); exit(1);
    }
    if (td->centinela != FIERRO_TAG_VIVO) {
        fprintf(stderr, "❌ PANIC [fierro][TextoDinamico]: Handle inválido\n"); exit(1);
    }
    td->centinela = FIERRO_TAG_LIBERADO;
    _bytes_td_usados -= sizeof(TextoDinamico) + td->capacidad;
    _count_td_vivos--;
    free(td->buffer);
    free(td);
}

void td_agregar_char(void* td_ptr, long long c) {
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    FIERRO_CHECK(td, "TextoDinamico");
    if (td->longitud + 1 >= td->capacidad) {
        uint64_t nueva_cap = td->capacidad * 2;
        char* nuevo_buf = (char*)realloc(td->buffer, nueva_cap);
        if (!nuevo_buf) { fprintf(stderr, "❌ PANIC: realloc falló\n"); exit(1); }
        td->buffer = nuevo_buf;
        _bytes_td_usados += nueva_cap - td->capacidad;
        td->capacidad = nueva_cap;
    }
    td->buffer[td->longitud] = (char)c;
    td->longitud++;
    td->buffer[td->longitud] = '\0';
}

void td_agregar(void* td_ptr, const char* texto) {
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    FIERRO_CHECK(td, "TextoDinamico");
    if (!texto) { fprintf(stderr, "❌ PANIC: td_agregar texto nulo\n"); exit(1); }
    uint64_t len = strlen(texto);
    uint64_t nueva_long = td->longitud + len;
    if (nueva_long + 1 > td->capacidad) {
        uint64_t vieja_cap = td->capacidad;
        while (td->capacidad < nueva_long + 1) td->capacidad *= 2;
        char* nuevo_buf = (char*)realloc(td->buffer, td->capacidad);
        if (!nuevo_buf) { fprintf(stderr, "❌ PANIC: realloc falló\n"); exit(1); }
        td->buffer = nuevo_buf;
        _bytes_td_usados += td->capacidad - vieja_cap;
    }
    memcpy(td->buffer + td->longitud, texto, len);
    td->longitud = nueva_long;
    td->buffer[td->longitud] = '\0';
}

long long td_longitud(void* td_ptr) {
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    FIERRO_CHECK(td, "TextoDinamico");
    return (long long)td->longitud;
}

long long td_obtener_char(void* td_ptr, long long indice) {
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    FIERRO_CHECK(td, "TextoDinamico");
    if (indice < 0 || (uint64_t)indice >= td->longitud) {
        fprintf(stderr, "❌ PANIC: Indice %lld fuera de rango\n", indice);
        exit(1);
    }
    return (long long)(unsigned char)td->buffer[indice];
}

const char* td_como_texto(void* td_ptr) {
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    FIERRO_CHECK(td, "TextoDinamico");
    return td->buffer;
}

long long td_buscar(void* td_ptr, const char* subcadena) {
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    FIERRO_CHECK(td, "TextoDinamico");
    if (!subcadena) return -1;
    char* encontrado = strstr(td->buffer, subcadena);
    if (!encontrado) return -1;
    return (long long)(encontrado - td->buffer);
}

long long td_contiene(void* td_ptr, const char* subcadena) {
    return td_buscar(td_ptr, subcadena) >= 0 ? 1 : 0;
}

void td_reemplazar(void* td_ptr, const char* viejo, const char* nuevo) {
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    FIERRO_CHECK(td, "TextoDinamico");
    if (!viejo || !nuevo) return;
    char* encontrado = strstr(td->buffer, viejo);
    if (!encontrado) return;
    uint64_t len_viejo = strlen(viejo);
    uint64_t len_nuevo = strlen(nuevo);
    uint64_t nueva_long = td->longitud - len_viejo + len_nuevo;
    if (nueva_long + 1 > td->capacidad) {
        uint64_t vieja_cap = td->capacidad;
        while (td->capacidad < nueva_long + 1) td->capacidad *= 2;
        char* nuevo_buf = (char*)realloc(td->buffer, td->capacidad);
        if (!nuevo_buf) { fprintf(stderr, "❌ PANIC: realloc falló\n"); exit(1); }
        td->buffer = nuevo_buf;
        _bytes_td_usados += td->capacidad - vieja_cap;
        encontrado = strstr(td->buffer, viejo);
        if (!encontrado) return;
    }
    char* despues = encontrado + len_viejo;
    memmove(encontrado + len_nuevo, despues, strlen(despues) + 1);
    memcpy(encontrado, nuevo, len_nuevo);
    td->longitud = nueva_long;
}

void* td_substring(void* td_ptr, long long inicio, long long fin) {
    TextoDinamico* td = (TextoDinamico*)td_ptr;
    FIERRO_CHECK(td, "TextoDinamico");
    if (inicio < 0) inicio = 0;
    if ((uint64_t)fin > td->longitud) fin = td->longitud;
    if (inicio >= fin) return td_nuevo();
    uint64_t len = fin - inicio;
    char* temp = (char*)malloc(len + 1);
    if (!temp) { fprintf(stderr, "❌ PANIC: malloc falló\n"); exit(1); }
    memcpy(temp, td->buffer + inicio, len);
    temp[len] = '\0';
    void* resultado = td_desde_texto(temp);
    free(temp);
    return resultado;
}
