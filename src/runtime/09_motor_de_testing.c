// ==========================================
// MOTOR DE TESTING
// ==========================================

int __fierro_current_test_failed = 0;
void __fierro_test_start(const char* nombre) {
    printf("🧪 Probando: %s\n", nombre);
    __fierro_current_test_failed = 0;
}
void __fierro_assert(long long condicion) {
    if (!condicion) {
        printf("  ❌ Afirmación fallida\n");
        __fierro_current_test_failed = 1;
    }
}
void __fierro_test_end() {
    if (__fierro_current_test_failed) printf("  ❌ Test Falló\n");
    else printf("  ✅ Test Pasó\n");
}
