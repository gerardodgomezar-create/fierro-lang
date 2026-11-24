// ==========================================
// 🌐 NETWORKING (TCP/UDP)
// ==========================================

long long crear_socket_tcp() {
    int sock = socket(AF_INET, SOCK_STREAM, 0);
    return (long long)sock;
}

long long conectar_socket(long long fd, const char* ip, long long puerto) {
    struct sockaddr_in serv_addr;
    memset(&serv_addr, 0, sizeof(serv_addr));
    serv_addr.sin_family = AF_INET;
    serv_addr.sin_port = htons((uint16_t)puerto);
    if (inet_pton(AF_INET, ip, &serv_addr.sin_addr) <= 0) {
        return -1;
    }
    return (long long)connect((int)fd, (struct sockaddr *)&serv_addr, sizeof(serv_addr));
}

long long enviar_datos(long long fd, const char* datos) {
    if (!datos) return -1;
    size_t len = strlen(datos);
    return (long long)send((int)fd, datos, len, 0);
}

long long recibir_datos(long long fd, char* buffer, long long tamano) {
    if (!buffer || tamano <= 0) return -1;
    long long bytes = recv((int)fd, buffer, (size_t)tamano, 0);
    if (bytes > 0) {
        buffer[bytes] = '\0';
    } else if (bytes == 0) {
        buffer[0] = '\0';
    }
    return bytes;
}

void cerrar_socket(long long fd) {
    close((int)fd);
}

// 🆕 --- Servidor P2P (Horizonte 3 Paso 3) ---
long long escuchar_socket(long long puerto) {
    int server_fd = socket(AF_INET, SOCK_STREAM, 0);
    if (server_fd < 0) return -1;
    int opt = 1;
    setsockopt(server_fd, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt));
    struct sockaddr_in address;
    memset(&address, 0, sizeof(address));
    address.sin_family = AF_INET;
    address.sin_addr.s_addr = INADDR_ANY;
    address.sin_port = htons((uint16_t)puerto);
    if (bind(server_fd, (struct sockaddr*)&address, sizeof(address)) < 0) {
        close(server_fd);
        return -1;
    }
    if (listen(server_fd, 5) < 0) {
        close(server_fd);
        return -1;
    }
    return (long long)server_fd;
}

long long aceptar_conexion(long long server_fd) {
    struct sockaddr_in client_addr;
    socklen_t addrlen = sizeof(client_addr);
    int client_fd = accept((int)server_fd, (struct sockaddr*)&client_addr, &addrlen);
    return (long long)client_fd;
}

char* crear_buffer(long long tamano) {
    if (tamano <= 0) return NULL;
    char* buf = (char*)malloc((size_t)tamano + 1);
    if (buf) buf[0] = '\0';
    return buf;
}

void liberar_buffer(char* buf) {
    if (buf) free(buf);
}

const char* obtener_texto_buffer(char* buf) {
    return (const char*)buf;
}
