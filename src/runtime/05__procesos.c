// ==========================================
// 🆕 PROCESOS
// ==========================================

static char procesos_buffer[16384];

const char* procesos_ejecutar(const char* comando) {
    procesos_buffer[0] = '\0';
    FILE* pipe = popen(comando, "r");
    if (!pipe) {
        snprintf(procesos_buffer, sizeof(procesos_buffer), "❌ Error: no se pudo ejecutar el comando");
        return procesos_buffer;
    }
    int total = 0;
    while (fgets(procesos_buffer + total, sizeof(procesos_buffer) - total, pipe) != NULL) {
        total = strlen(procesos_buffer);
        if (total >= (int)sizeof(procesos_buffer) - 1) break;
    }
    pclose(pipe);
    return procesos_buffer;
}

long long procesos_codigo_salida(const char* comando) {
    return (long long)system(comando);
}
