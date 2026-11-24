// ==========================================
// MANEJO DE ARCHIVOS
// ==========================================

char* leer_archivo(const char* ruta) {
    FILE* f = fopen(ruta, "rb");
    if (!f) { fprintf(stderr, "❌ PANIC: No se pudo abrir '%s'\n", ruta); exit(1); }
    fseek(f, 0, SEEK_END);
    long longitud = ftell(f);
    fseek(f, 0, SEEK_SET);
    char* buffer = (char*)malloc(longitud + 1);
    if (!buffer) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); fclose(f); exit(1); }
    fread(buffer, 1, longitud, f);
    buffer[longitud] = '\0';
    fclose(f);
    return buffer;
}

long long escribir_archivo(const char* ruta, const char* contenido) {
    FILE* f = fopen(ruta, "w");
    if (!f) { fprintf(stderr, "❌ PANIC: No se pudo abrir '%s'\n", ruta); return 0; }
    fprintf(f, "%s", contenido);
    fclose(f);
    return 1;
}
