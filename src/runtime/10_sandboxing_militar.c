// ==========================================
// SANDBOXING MILITAR
// ==========================================

void __fierro_panic_bounds(long long indice, long long tamano) {
    fprintf(stderr, "❌ PANIC: Índice %lld fuera de rango [0, %lld)\n", indice, tamano);
    exit(1);
}

static uint64_t __fierro_stack_canary_value = 0;
static int __fierro_canary_initialized = 0;

static void memoria_reporte_atexit(void) {
    if (_reporte_memoria_ejecutado) return;
    _reporte_memoria_ejecutado = 1;
    fprintf(stderr, "\n🛡️ === REPORTE DE MEMORIA FIERRO (Centinela) ===\n");
    fprintf(stderr, "   Textos vivos:   %lld\n", _count_td_vivos);
    fprintf(stderr, "   Mapas vivos:    %lld\n", _count_mapa_vivos);
    fprintf(stderr, "   Listas vivas:   %lld\n", _count_lista_vivos);
    fprintf(stderr, "   FsListas vivas: %lld\n", _count_fs_vivos);
    fprintf(stderr, "   JSON vivos:     %lld\n", _count_json_vivos);
    fprintf(stderr, "   Bytes textos:   %llu\n", (unsigned long long)_bytes_td_usados);
    fprintf(stderr, "   Bytes mapas:    %llu\n", (unsigned long long)_bytes_mapa_usados);
    fprintf(stderr, "   Bytes listas:   %llu\n", (unsigned long long)_bytes_lista_usados);
    fprintf(stderr, "   Bytes fs:       %llu\n", (unsigned long long)_bytes_fs_usados);
    fprintf(stderr, "   Bytes json:     %llu\n", (unsigned long long)_bytes_json_usados);
    long long total = _count_td_vivos + _count_mapa_vivos + _count_lista_vivos + _count_fs_vivos + _count_json_vivos;
    if (total > 0) fprintf(stderr, "   ⚠️  MEMORY LEAK: %lld objetos no liberados\n", total);
    else fprintf(stderr, "   ✅ Sin fugas detectadas.\n");
    fprintf(stderr, "🛡️ ==================================================\n");
    fflush(stderr);
}

void __fierro_canary_init() {
    if (!__fierro_canary_initialized) {
        uint64_t seed = (uint64_t)time(NULL);
        uint64_t stack_addr = (uint64_t)&seed;
        __fierro_stack_canary_value = seed ^ (stack_addr * 0x5DEECE66DULL);
        __fierro_stack_canary_value &= ~(uint64_t)0xFF;
        __fierro_canary_initialized = 1;
        atexit(memoria_reporte_atexit);
    }
}

uint64_t __fierro_canary_get() {
    __fierro_canary_init();
    return __fierro_stack_canary_value;
}

void __fierro_canary_check(uint64_t expected) {
    if (expected != __fierro_stack_canary_value) {
        fprintf(stderr, "❌ PANIC: Stack canary corrompido\n");
        exit(1);
    }
}

long long __fierro_add_i64(long long a, long long b) {
    long long result;
    if (__builtin_add_overflow(a, b, &result)) { fprintf(stderr, "❌ PANIC: Overflow\n"); exit(1); }
    return result;
}

long long __fierro_sub_i64(long long a, long long b) {
    long long result;
    if (__builtin_sub_overflow(a, b, &result)) { fprintf(stderr, "❌ PANIC: Overflow\n"); exit(1); }
    return result;
}

long long __fierro_mul_i64(long long a, long long b) {
    long long result;
    if (__builtin_mul_overflow(a, b, &result)) { fprintf(stderr, "❌ PANIC: Overflow\n"); exit(1); }
    return result;
}

long long __fierro_div_i64(long long a, long long b) {
    if (b == 0) { fprintf(stderr, "❌ PANIC: División por cero\n"); exit(1); }
    if (a == -9223372036854775807LL - 1 && b == -1) { fprintf(stderr, "❌ PANIC: Overflow\n"); exit(1); }
    return a / b;
}

long long __fierro_neg_i64(long long a) {
    long long result;
    if (__builtin_sub_overflow(0LL, a, &result)) { fprintf(stderr, "❌ PANIC: Overflow\n"); exit(1); }
    return result;
}
