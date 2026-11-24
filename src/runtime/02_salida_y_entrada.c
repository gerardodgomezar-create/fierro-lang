// ==========================================
// SALIDA y ENTRADA
// ==========================================

void imprimir_i64(long long val) { printf("%lld\n", val); }
void imprimir_f64(double val) { printf("%f\n", val); }
void imprimir_texto(const char* val) {
    if (!val) { fprintf(stderr, "❌ PANIC: puntero nulo\n"); exit(1); }
    printf("%s\n", val);
}
void imprimir_sin_salto(const char* val) {
    if (!val) { fprintf(stderr, "❌ PANIC: puntero nulo\n"); exit(1); }
    fputs(val, stdout);
    fflush(stdout);
}
long long leer_i64() { long long val; scanf("%lld", &val); return val; }
double leer_f64() { double val; scanf("%lf", &val); return val; }
