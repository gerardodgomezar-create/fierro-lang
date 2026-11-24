// ==========================================
// 🔥 FIERRO LANG — RUNTIME ESTÁNDAR C (Unity Build)
// ==========================================
// Este archivo actúa como punto de entrada único.
// Los módulos en src/runtime/ se incluyen aquí en orden.
// ==========================================

#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <time.h>
#include <math.h>
#include <ctype.h>
#include <sys/stat.h>
#include <unistd.h>
#include <dirent.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include "raylib.h"

// ==========================================
// 🛡️ CENTINELA FIERRO — Definiciones globales
// ==========================================
// Estas definiciones deben estar ANTES de incluir los módulos,
// porque todos los módulos las usan.
// ==========================================

#define FIERRO_TAG_VIVO     0xF1E77001ULL
#define FIERRO_TAG_LIBERADO 0xDEADBEEFULL

static long long _count_td_vivos = 0;
static long long _count_mapa_vivos = 0;
static long long _count_lista_vivos = 0;
static long long _count_fs_vivos = 0;
static long long _count_json_vivos = 0;

static uint64_t _bytes_td_usados = 0;
static uint64_t _bytes_mapa_usados = 0;
static uint64_t _bytes_lista_usados = 0;
static uint64_t _bytes_fs_usados = 0;
static uint64_t _bytes_json_usados = 0;

static int _reporte_memoria_ejecutado = 0;

#define FIERRO_CHECK(ptr, TIPO_NOMBRE) do { \
    if (!(ptr)) { \
        fprintf(stderr, "❌ PANIC [fierro][%s]: handle nulo\n", TIPO_NOMBRE); \
        exit(1); \
    } \
    uint64_t _c = *(const uint64_t*)(ptr); \
    if (_c == FIERRO_TAG_LIBERADO) { \
        fprintf(stderr, "❌ PANIC [fierro][%s]: USE-AFTER-FREE detectado.\n", TIPO_NOMBRE); \
        exit(1); \
    } \
    if (_c != FIERRO_TAG_VIVO) { \
        fprintf(stderr, "❌ PANIC [fierro][%s]: Handle inválido (tag=0x%08llX).\n", TIPO_NOMBRE, (unsigned long long)_c); \
        exit(1); \
    } \
} while(0)

// ==========================================
// 📦 INCLUSIÓN DE MÓDULOS
// ==========================================
// El orden importa: los módulos que definen tipos/funciones
// base deben ir primero.
// ==========================================

#include "runtime/01__texto_temporal_ring_buffer_de_32_slots.c"
#include "runtime/02_salida_y_entrada.c"
#include "runtime/03_manejo_de_archivos.c"
#include "runtime/04__sistema_de_archivos_horizonte_2.c"
#include "runtime/05__procesos.c"
#include "runtime/06_strings_dinámicos.c"
#include "runtime/07_hashmap.c"
#include "runtime/08_listas_dinamicas.c"
#include "runtime/09_motor_de_testing.c"
#include "runtime/10_sandboxing_militar.c"
#include "runtime/11_utilidades_de_texto.c"
#include "runtime/12__builtins_de_memoria.c"
#include "runtime/13__criptografía_horizonte_3_sha_512.c"
#include "runtime/14__networking_tcpudp.c"
#include "runtime/15__raylib_wrappers_gui.c"
#include "runtime/16__fuentes_ttf_fedit_con_ubuntu_mono.c"
#include "runtime/17_matemáticas_y_fecha.c"
#include "runtime/18__motor_de_expresiones_horizonte_1.c"
#include "runtime/19_motor_json_parser_y_serializador.c"
#include "runtime/20_motor_regex_parser_y_coincidencia.c"
