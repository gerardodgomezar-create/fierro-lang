// ==========================================
// LISTAS DINAMICAS
// ==========================================
typedef struct {
    uint64_t centinela;
    long long* datos;
    long long longitud;
    long long capacidad;
} Lista_i64;

Lista_i64* lista_nueva_i64() {
    Lista_i64* l = (Lista_i64*)malloc(sizeof(Lista_i64));
    if (!l) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); exit(1); }
    l->centinela = FIERRO_TAG_VIVO;
    l->capacidad = 4;
    l->longitud = 0;
    l->datos = (long long*)malloc(sizeof(long long) * l->capacidad);
    if (!l->datos) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); free(l); exit(1); }
    _count_lista_vivos++;
    _bytes_lista_usados += sizeof(Lista_i64) + l->capacidad * sizeof(long long);
    return l;
}

void lista_agregar_i64(Lista_i64* l, long long val) {
    FIERRO_CHECK(l, "Lista_i64");
    if (l->longitud >= l->capacidad) {
        long long vieja_cap = l->capacidad;
        l->capacidad *= 2;  // ✅ CORREGIDO: multiplicar por 2
        long long* nuevos = (long long*)realloc(l->datos, sizeof(long long) * l->capacidad);
        if (!nuevos) { fprintf(stderr, "❌ PANIC: realloc falló\n"); exit(1); }
        l->datos = nuevos;
        _bytes_lista_usados += (l->capacidad - vieja_cap) * sizeof(long long);
    }
    l->datos[l->longitud++] = val;
}

long long lista_obtener_i64(Lista_i64* l, long long idx) {
    FIERRO_CHECK(l, "Lista_i64");
    if (idx < 0 || idx >= l->longitud) {
        fprintf(stderr, "❌ PANIC: Índice %lld fuera de rango\n", idx);
        exit(1);
    }
    return l->datos[idx];
}

// 🆕 Asignar valor a un índice específico
void lista_asignar_i64(Lista_i64* l, long long idx, long long val) {
    FIERRO_CHECK(l, "Lista_i64");
    if (idx < 0 || idx >= l->longitud) {
        fprintf(stderr, "❌ PANIC: Índice %lld fuera de rango\n", idx);
        exit(1);
    }
    l->datos[idx] = val;
}

// 🆕 Quitar el último elemento de la lista (esencial para Pila/Stack)
void lista_quitar_ultimo(Lista_i64* l) {
    FIERRO_CHECK(l, "Lista_i64");
    if (l->longitud > 0) {
        l->longitud--;
    }
}

long long lista_longitud_i64(Lista_i64* l) {
    FIERRO_CHECK(l, "Lista_i64");
    return l->longitud;
}

void lista_liberar(Lista_i64* l) {
    if (!l) return;
    if (l->centinela == FIERRO_TAG_LIBERADO) {
        fprintf(stderr, "❌ PANIC [fierro][Lista_i64]: Double free\n"); exit(1);
    }
    if (l->centinela != FIERRO_TAG_VIVO) {
        fprintf(stderr, "❌ PANIC [fierro][Lista_i64]: Handle inválido\n"); exit(1);
    }
    l->centinela = FIERRO_TAG_LIBERADO;
    _bytes_lista_usados -= sizeof(Lista_i64) + l->capacidad * sizeof(long long);
    _count_lista_vivos--;
    free(l->datos);
    free(l);
}

// ==========================================
// 🎲 GENERADOR DE NÚMEROS ALEATORIOS
// ==========================================
#include <stdlib.h>
#include <time.h>

static int aleatoria_inicializada = 0;

// 🆕 Inicializar el generador con una semilla
void aleatoria_semilla(long long semilla) {
    srand((unsigned int)semilla);
    aleatoria_inicializada = 1;
}

// 🆕 Número entero entre min y max (inclusive)
long long aleatoria_entre(long long min, long long max) {
    if (!aleatoria_inicializada) {
        srand((unsigned int)time(NULL));
        aleatoria_inicializada = 1;
    }
    if (min > max) {
        long long temp = min;
        min = max;
        max = temp;
    }
    return min + (rand() % (max - min + 1));
}

// 🆕 Número decimal entre 0.0 y 1.0
double aleatoria_decimal() {
    if (!aleatoria_inicializada) {
        srand((unsigned int)time(NULL));
        aleatoria_inicializada = 1;
    }
    return (double)rand() / (double)RAND_MAX;
}
