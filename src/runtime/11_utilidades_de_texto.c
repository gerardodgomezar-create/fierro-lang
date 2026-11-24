// ==========================================
// UTILIDADES DE TEXTO
// ==========================================

uint64_t texto_a_bytes(const char* texto, uint64_t* salida) {
    if (!texto || !salida) { fprintf(stderr, "❌ PANIC: puntero nulo\n"); exit(1); }
    uint64_t len = 0;
    while (texto[len] != '\0' && len < 1000) { salida[len] = (uint64_t)(unsigned char)texto[len]; len++; }
    return len;
}

const char* bytes_a_texto(const uint64_t* bytes, uint64_t longitud, char* salida) {
    if (!bytes || !salida) { fprintf(stderr, "❌ PANIC: puntero nulo\n"); exit(1); }
    for (uint64_t i = 0; i < longitud; i++) salida[i] = (char)(bytes[i] & 0xFF);
    salida[longitud] = '\0';
    return salida;
}

uint64_t longitud_texto(const char* texto) {
    if (!texto) { fprintf(stderr, "❌ PANIC: puntero nulo\n"); exit(1); }
    return (uint64_t)strlen(texto);
}

long long texto_a_i64(const char* texto) { if (!texto) return 0; return strtoll(texto, NULL, 10); }
double texto_a_f64(const char* texto) { if (!texto) return 0.0; return atof(texto); }

const char* f64_a_texto(double val) {
    static char anillo[8][64];
    static int idx = 0;
    char* buf = anillo[idx];
    idx = (idx + 1) & 7;
    if (val == (double)(long long)val && val < 1e15 && val > -1e15) snprintf(buf, 64, "%lld", (long long)val);
    else snprintf(buf, 64, "%.6g", val);
    return buf;
}

const char* i64_a_texto(long long val) {
    static char anillo[8][32];
    static int idx = 0;
    char* buf = anillo[idx];
    idx = (idx + 1) & 7;
    snprintf(buf, 32, "%lld", val);
    return buf;
}

const char* f64_a_texto_prec(double val, long long decimales) {
    static char anillo[8][80];
    static int idx = 0;
    char* buf = anillo[idx];
    idx = (idx + 1) & 7;
    int d = (int)decimales;
    if (d < 0) d = 0;
    if (d > 15) d = 15;
    if (!isfinite(val)) { snprintf(buf, 80, "%s", isnan(val) ? "nan" : (val > 0 ? "inf" : "-inf")); return buf; }
    if (val == (double)(long long)val && val < 1e15 && val > -1e15) snprintf(buf, 80, "%lld", (long long)val);
    else snprintf(buf, 80, "%.*f", d, val);
    return buf;
}
