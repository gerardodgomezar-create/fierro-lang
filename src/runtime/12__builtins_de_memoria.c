// ==========================================
// 🛡️ BUILTINS DE MEMORIA
// ==========================================

long long memoria_vivos_textos(void) { return _count_td_vivos; }
long long memoria_vivos_mapas(void) { return _count_mapa_vivos; }
long long memoria_vivos_listas(void) { return _count_lista_vivos; }
long long memoria_vivos_json(void) { return _count_json_vivos; }
long long memoria_bytes_usados(void) {
    return (long long)(_bytes_td_usados + _bytes_mapa_usados + _bytes_lista_usados + _bytes_fs_usados + _bytes_json_usados);
}

void memoria_reporte(void) {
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
