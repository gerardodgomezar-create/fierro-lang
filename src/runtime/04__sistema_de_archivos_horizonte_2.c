// ==========================================
// 🆕 SISTEMA DE ARCHIVOS (Horizonte 2)
// ==========================================

typedef struct {
    uint64_t centinela;
    char** nombres;
    long long longitud;
} FsLista;

const char* fs_ruta_actual() {
    static char buf[1024];
    if (getcwd(buf, sizeof(buf)) == NULL) return ".";
    return buf;
}

long long fs_existe(const char* ruta) {
    struct stat st;
    return (stat(ruta, &st) == 0) ? 1 : 0;
}

long long fs_es_carpeta(const char* ruta) {
    struct stat st;
    if (stat(ruta, &st) != 0) return 0;
    return S_ISDIR(st.st_mode) ? 1 : 0;
}

long long fs_crear_carpeta(const char* ruta) {
    return (mkdir(ruta, 0755) == 0) ? 1 : 0;
}

long long fs_listar_directorio(const char* ruta) {
    DIR* dir = opendir(ruta);
    if (!dir) return 0;
    FsLista* lista = (FsLista*)malloc(sizeof(FsLista));
    if (!lista) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); closedir(dir); return 0; }
    lista->centinela = FIERRO_TAG_VIVO;
    lista->nombres = NULL;
    lista->longitud = 0;
    long long capacidad = 16;
    lista->nombres = (char**)malloc(capacidad * sizeof(char*));
    if (!lista->nombres) { fprintf(stderr, "❌ PANIC: Sin memoria\n"); free(lista); closedir(dir); return 0; }
    struct dirent* entrada;
    while ((entrada = readdir(dir)) != NULL) {
        if (strcmp(entrada->d_name, ".") == 0 || strcmp(entrada->d_name, "..") == 0) continue;
        if (lista->longitud >= capacidad) {
            capacidad *= 2;
            lista->nombres = (char**)realloc(lista->nombres, capacidad * sizeof(char*));
            if (!lista->nombres) { fprintf(stderr, "❌ PANIC: realloc falló\n"); closedir(dir); return (long long)lista; }
        }
        lista->nombres[lista->longitud] = strdup(entrada->d_name);
        lista->longitud++;
    }
    closedir(dir);
    _count_fs_vivos++;
    _bytes_fs_usados += sizeof(FsLista) + capacidad * sizeof(char*);
    return (long long)lista;
}

long long fs_lista_longitud(long long handle) {
    FsLista* lista = (FsLista*)handle;
    FIERRO_CHECK(lista, "FsLista");
    return lista->longitud;
}

const char* fs_lista_nombre(long long handle, long long indice) {
    FsLista* lista = (FsLista*)handle;
    FIERRO_CHECK(lista, "FsLista");
    if (indice < 0 || indice >= lista->longitud) return "";
    return lista->nombres[indice];
}

void fs_lista_liberar(long long handle) {
    FsLista* lista = (FsLista*)handle;
    if (!lista) return;
    if (*(uint64_t*)lista == FIERRO_TAG_LIBERADO) {
        fprintf(stderr, "❌ PANIC [fierro][FsLista]: Double free\n"); exit(1);
    }
    if (*(uint64_t*)lista != FIERRO_TAG_VIVO) {
        fprintf(stderr, "❌ PANIC [fierro][FsLista]: Handle inválido\n"); exit(1);
    }
    lista->centinela = FIERRO_TAG_LIBERADO;
    for (long long i = 0; i < lista->longitud; i++) free(lista->nombres[i]);
    free(lista->nombres);
    free(lista);
    _count_fs_vivos--;
}
