// ==========================================
// HASHMAP
// ==========================================

typedef struct HashMapNodo {
    char* clave;
    void* valor;
    int tipo_valor;
    struct HashMapNodo* siguiente;
} HashMapNodo;

typedef struct {
    uint64_t centinela;
    HashMapNodo** buckets;
    uint64_t capacidad;
    uint64_t tamano;
} HashMap;

static uint64_t hashmap_hash(const char* clave) {
    uint64_t hash = 14695981039346656037ULL;
    while (*clave) {
        hash ^= (uint64_t)(unsigned char)(*clave);
        hash *= 1099511628211ULL;
        clave++;
    }
    return hash;
}

void* mapa_nuevo() {
    HashMap* m = (HashMap*)malloc(sizeof(HashMap));
    if (!m) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); exit(1); }
    m->centinela = FIERRO_TAG_VIVO;
    m->capacidad = 64;
    m->tamano = 0;
    m->buckets = (HashMapNodo**)calloc(m->capacidad, sizeof(HashMapNodo*));
    if (!m->buckets) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); free(m); exit(1); }
    _count_mapa_vivos++;
    _bytes_mapa_usados += sizeof(HashMap) + m->capacidad * sizeof(HashMapNodo*);
    return (void*)m;
}

void mapa_liberar(void* mapa_ptr) {
    if (!mapa_ptr) return;
    HashMap* m = (HashMap*)mapa_ptr;
    if (m->centinela == FIERRO_TAG_LIBERADO) {
        fprintf(stderr, "❌ PANIC [fierro][HashMap]: Double free\n"); exit(1);
    }
    if (m->centinela != FIERRO_TAG_VIVO) {
        fprintf(stderr, "❌ PANIC [fierro][HashMap]: Handle inválido\n"); exit(1);
    }
    m->centinela = FIERRO_TAG_LIBERADO;
    for (uint64_t i = 0; i < m->capacidad; i++) {
        HashMapNodo* nodo = m->buckets[i];
        while (nodo) {
            HashMapNodo* siguiente = nodo->siguiente;
            free(nodo->clave);
            if (nodo->tipo_valor == 1 && nodo->valor) free(nodo->valor);
            free(nodo);
            nodo = siguiente;
        }
    }
    _bytes_mapa_usados -= sizeof(HashMap) + m->capacidad * sizeof(HashMapNodo*);
    free(m->buckets);
    free(m);
    _count_mapa_vivos--;
}

void mapa_insertar_i64(void* mapa_ptr, const char* clave, long long valor) {
    HashMap* m = (HashMap*)mapa_ptr;
    FIERRO_CHECK(m, "HashMap");
    if (!clave) return;
    uint64_t idx = hashmap_hash(clave) % m->capacidad;
    HashMapNodo* nodo = m->buckets[idx];
    while (nodo) {
        if (strcmp(nodo->clave, clave) == 0) {
            if (nodo->tipo_valor == 1 && nodo->valor) free(nodo->valor);
            nodo->valor = (void*)(intptr_t)valor;
            nodo->tipo_valor = 0;
            return;
        }
        nodo = nodo->siguiente;
    }
    HashMapNodo* nuevo = (HashMapNodo*)malloc(sizeof(HashMapNodo));
    if (!nuevo) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); exit(1); }
    nuevo->clave = strdup(clave);
    nuevo->valor = (void*)(intptr_t)valor;
    nuevo->tipo_valor = 0;
    nuevo->siguiente = m->buckets[idx];
    m->buckets[idx] = nuevo;
    m->tamano++;
}

void mapa_insertar_texto(void* mapa_ptr, const char* clave, const char* valor) {
    HashMap* m = (HashMap*)mapa_ptr;
    FIERRO_CHECK(m, "HashMap");
    if (!clave) return;
    uint64_t idx = hashmap_hash(clave) % m->capacidad;
    HashMapNodo* nodo = m->buckets[idx];
    while (nodo) {
        if (strcmp(nodo->clave, clave) == 0) {
            if (nodo->tipo_valor == 1 && nodo->valor) free(nodo->valor);
            nodo->valor = strdup(valor ? valor : "");
            nodo->tipo_valor = 1;
            return;
        }
        nodo = nodo->siguiente;
    }
    HashMapNodo* nuevo = (HashMapNodo*)malloc(sizeof(HashMapNodo));
    if (!nuevo) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); exit(1); }
    nuevo->clave = strdup(clave);
    nuevo->valor = strdup(valor ? valor : "");
    nuevo->tipo_valor = 1;
    nuevo->siguiente = m->buckets[idx];
    m->buckets[idx] = nuevo;
    m->tamano++;
}

long long mapa_obtener_i64(void* mapa_ptr, const char* clave) {
    HashMap* m = (HashMap*)mapa_ptr;
    FIERRO_CHECK(m, "HashMap");
    if (!clave) return 0;
    uint64_t idx = hashmap_hash(clave) % m->capacidad;
    HashMapNodo* nodo = m->buckets[idx];
    while (nodo) {
        if (strcmp(nodo->clave, clave) == 0) {
            if (nodo->tipo_valor == 0) return (long long)(intptr_t)nodo->valor;
            return 0;
        }
        nodo = nodo->siguiente;
    }
    return 0;
}

// ✅ CORREGIDO: Ahora devuelve el puntero al texto directamente (i8*), sin crear un td nuevo.
// Esto elimina la fuga de memoria y simplifica la API.
const char* mapa_obtener_texto(void* mapa_ptr, const char* clave) {
    HashMap* m = (HashMap*)mapa_ptr;
    FIERRO_CHECK(m, "HashMap");
    if (!clave) return "";
    uint64_t idx = hashmap_hash(clave) % m->capacidad;
    HashMapNodo* nodo = m->buckets[idx];
    while (nodo) {
        if (strcmp(nodo->clave, clave) == 0) {
            if (nodo->tipo_valor == 1 && nodo->valor) {
                return (const char*)nodo->valor;
            }
            return "";
        }
        nodo = nodo->siguiente;
    }
    return "";
}

long long mapa_contiene(void* mapa_ptr, const char* clave) {
    HashMap* m = (HashMap*)mapa_ptr;
    FIERRO_CHECK(m, "HashMap");
    if (!clave) return 0;
    uint64_t idx = hashmap_hash(clave) % m->capacidad;
    HashMapNodo* nodo = m->buckets[idx];
    while (nodo) {
        if (strcmp(nodo->clave, clave) == 0) return 1;
        nodo = nodo->siguiente;
    }
    return 0;
}

void mapa_eliminar(void* mapa_ptr, const char* clave) {
    HashMap* m = (HashMap*)mapa_ptr;
    FIERRO_CHECK(m, "HashMap");
    if (!clave) return;
    uint64_t idx = hashmap_hash(clave) % m->capacidad;
    HashMapNodo* nodo = m->buckets[idx];
    HashMapNodo* anterior = NULL;
    while (nodo) {
        if (strcmp(nodo->clave, clave) == 0) {
            if (anterior) anterior->siguiente = nodo->siguiente;
            else m->buckets[idx] = nodo->siguiente;
            free(nodo->clave);
            if (nodo->tipo_valor == 1 && nodo->valor) free(nodo->valor);
            free(nodo);
            m->tamano--;
            return;
        }
        anterior = nodo;
        nodo = nodo->siguiente;
    }
}

long long mapa_tamano(void* mapa_ptr) {
    HashMap* m = (HashMap*)mapa_ptr;
    FIERRO_CHECK(m, "HashMap");
    return (long long)m->tamano;
}
