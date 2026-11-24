FIERRO LANG — HORIZONTE 2: Consolidación y Centinela

"El hierro no se forja en un día. Se forja en cada golpe, con paciencia, hasta que la herramienta responde como una extensión de la mano."
Fierro es un lenguaje de programación en español, compilado a nativo vía LLVM, con runtime en C y una filosofía: poder real sobre hardware real, accesible para todos.

1. Estado del Horizonte 2
Componentes consolidados y verificados:
Motor de expresiones (shunting-yard) en fierro_std.c — Consolidado desde H1
Motor JSON en fierro_std.c — Consolidado desde H1
Motor Regex en fierro_std.c — Consolidado desde H1
Sistema de archivos — lib/sistema_archivos.fi más funciones fs_* en runtime
Procesos — lib/procesos.fi más funciones procesos_* en runtime
Formateo de números y fechas — lib/formato.fi (100% Fierro nativo)
GUI básica — lib/gui_basica.fi sobre Raylib
Demo integrado — 93_demo_integrado.fi verificado en pantalla
Ring buffer anti-aliasing — en i64_a_texto, f64_a_texto, f64_a_texto_prec
fecha_parte() con localtime — sincronizado entre runtime, codegen y type_checker
texto_temporal() con ring de 32 slots — anti-fugas en retornos
Centinela Fierro (tag mágico) — detección de UAF, double free y confusión de tipos
Contadores de memoria — 6 builtins expuestos (memoria_vivos_*, memoria_bytes_usados, memoria_reporte)
Reporte automático al salir — via atexit(memoria_reporte_atexit)
Prueba de fuego confirmada: 93_demo_integrado.fi compiló a nativo con 1589 tokens, 17 funciones y 32987 bytes de LLVM IR. Abrió una ventana Raylib de 900x650, listó el directorio, mostró fecha y hora local correctas, y cerró limpio con reporte de memoria en cero fugas.

2. Arquitectura del Compilador
El pipeline de compilación de Fierro tiene cuatro fases:
Fase 1 (Rust): lexer.rs, parser.rs, type_checker.rs — análisis léxico, sintáctico y semántico.
Fase 2 (Rust): codegen.rs — genera LLVM IR con canary por función.
Fase 3 (toolchain LLVM): llvm-opt -O2, llc, clang — optimización, compilación a objeto y enlace dinámico.
Fase 4 (runtime C): fierro_std.c — expone aproximadamente 130 builtins en C puro.
Toda función Fierro se compila a una función LLVM IR con prologue y epilogue de canary (__fierro_canary_get y __fierro_canary_check). La función "inicio" del usuario se mapea automáticamente a "main" del binario.

3. Librerías del Horizonte 2
3.1 lib/sistema_archivos.fi — Puente al SO (POSIX)
Funciones disponibles:
fs_ruta_actual() retorna texto — equivalente a getcwd()
fs_existe(ruta) retorna i64 — 1 si existe, 0 si no (usa stat)
fs_es_carpeta(ruta) retorna i64 — 1 si es directorio (usa S_ISDIR)
fs_crear_carpeta(ruta) retorna i64 — 1 si se creó (usa mkdir 0755)
fs_listar_directorio(ruta) retorna i64 (handle) — abre directorio y devuelve lista
fs_lista_longitud(handle) retorna i64 — cantidad de entradas
fs_lista_nombre(handle, indice) retorna texto — nombre en ese índice (puntero interno)
fs_lista_liberar(handle) — obligatorio para liberar la lista
Ejemplo de uso:
crear lista: i64 = fs_listar_directorio(".")
crear n: i64 = fs_lista_longitud(lista)
desde i hasta n {
imprimir_texto(fs_lista_nombre(lista, i))
}
fs_lista_liberar(lista)
Regla de oro: todo handle que se abre, se libera.
3.2 lib/procesos.fi — Ejecutar comandos del sistema
Funciones disponibles:
procesos_ejecutar(comando) retorna texto — usa popen() y captura stdout en buffer estático de 16 KB
procesos_codigo_salida(comando) retorna i64 — usa system() y devuelve el código de salida
Ejemplo de uso:
crear version: texto = procesos_ejecutar("rustc --version")
imprimir_texto(version)
Advertencia de seguridad: procesos_ejecutar pasa el string al shell. Nunca pasar datos no validados del usuario. Para un sandbox real, ver Roadmap H3.
3.3 lib/formato.fi — 100% Fierro nativo
Implementado usando únicamente td_*, i64_a_texto y fecha_parte. No requiere C nuevo.
Funciones disponibles:
formato_numero_entero(n) — separador de miles con punto. Ejemplo: 1234567 se convierte en 1.234.567
formato_numero_decimal(n, decimales) — decimal con coma y cantidad configurable de decimales. Ejemplo: 1234.5 con 2 decimales se convierte en 1.234,50
formato_fecha(timestamp) — formato DD/MM/AAAA usando localtime. Respeta la variable de entorno TZ del sistema.
formato_fecha_hora(timestamp) — formato DD/MM/AAAA HH:MM
formato_tamano(bytes) — convierte bytes a B, KB, MB o GB automáticamente. Ejemplo: 1536 se convierte en 1,50 KB
texto_temporal(t) — copia el texto a un ring buffer de 32 slots para evitar fugas al retornar
La función fecha_parte(timestamp, parte) acepta los siguientes valores para "parte": 0 es día, 1 es mes, 2 es año, 3 es hora, 4 es minuto, 5 es segundo.
3.4 lib/gui_basica.fi — Raylib como interfaz gráfica
Wrappers Fierro sobre las funciones ray_* de Raylib 6.5-dev:
gui_iniciar(ancho, alto, titulo) — llama a ray_init_window
gui_debe_cerrar() retorna i64 — llama a ray_window_should_close
gui_empezar_frame() y gui_terminar_frame() — llaman a ray_begin_drawing y ray_end_drawing
gui_limpiar_pantalla() — llama a ray_clear_background con color gris oscuro (30, 30, 30, 255)
gui_escribir(mensaje, x, y, tamano) — llama a ray_draw_text en blanco
gui_escribir_color(mensaje, x, y, tamano, r, g, b) — llama a ray_draw_text con color personalizado
gui_rectangulo(x, y, w, h, r, g, b) — llama a ray_draw_rectangle
gui_mouse_en_area(x, y, w, h) retorna i64 — función compuesta que usa ray_get_mouse_x y ray_get_mouse_y
gui_boton(x, y, w, h, mensaje) retorna i64 — función compuesta que dibuja botón con hover y detecta clic
Ejemplo de uso:
inicio {
gui_iniciar(900, 650, "Mi App Fierro")
mientras gui_debe_cerrar() == 0 {
gui_empezar_frame()
gui_limpiar_pantalla()
si gui_boton(50, 580, 100, 40, "SALIR") == 1 {
gui_cerrar()
}
gui_terminar_frame()
}
gui_cerrar()
}
Nota estética: la fuente por defecto de Raylib tiene 224 glifos y no incluye emojis, por lo que se ven como signos de interrogación. En H3 está previsto usar LoadFont con un archivo TTF propio.

4. Manejo de Memoria — Las 4 Reglas de Oro
Regla 1: Todo handle que se abre, se libera.
Las funciones td_nuevo, td_desde_texto y fs_listar_directorio devuelven handles que deben liberarse con td_liberar o fs_lista_liberar. Olvidar liberar produce una fuga. Liberar dos veces produce un PANIC del Centinela.
Regla 2: td_como_texto() y fs_lista_nombre() devuelven punteros internos.
Estos punteros no se liberan y no se usan después de liberar el handle padre. Si se necesita conservar el texto, copiarlo con td_desde_texto().
Regla 3: i64_a_texto, f64_a_texto y f64_a_texto_prec usan ring buffer de 8 slots.
Se pueden tener hasta 8 resultados vivos simultáneamente. Más de 8 simultáneos produce aliasing porque el slot se recicla.
Regla 4: Toda función Fierro que construye un texto con td_nuevo() y lo retorna, debe copiarlo con texto_temporal() y liberar el handle antes de retornar.
El ring de 32 slots de texto_temporal() garantiza que el texto sobreviva sin dejar fugas. Sin esto, el Centinela detecta la fuga al salir del programa.

5. Seguridad Militar del Runtime
5.1 Stack canary por función
Cada función Fierro se compila con __fierro_canary_get() al entrar y __fierro_canary_check() al salir. Cualquier corrupción del stack (buffer overflow local) se detecta antes del ret.
5.2 Aritmética chequeada
Las funciones __fierro_add_i64, __fierro_sub_i64, __fierro_mul_i64, __fierro_div_i64 y __fierro_neg_i64 producen PANIC ante overflow o división por cero. No hay silencios: el programa falla ruidosamente en el punto exacto.
5.3 Bounds checking
Se usa icmp ult más __fierro_panic_bounds en todo acceso a arreglo fijo. El índice fuera de rango no es undefined behavior: es un PANIC descriptivo.
5.4 Centinela Fierro (tag mágico en cada objeto)
Cada struct del runtime (TextoDinamico, HashMap, Lista_i64, FsLista, JsonNodo) lleva un uint64_t centinela como primer campo:
#define FIERRO_TAG_VIVO 0xF1E77001ULL
#define FIERRO_TAG_LIBERADO 0xDEADBEEFULL
Una sola macro FIERRO_CHECK(ptr, TIPO) al principio de cada función de lectura detecta cuatro clases de bugs de una vez:
Double free: las funciones *_liberar verifican el tag antes de liberar. Si ya es LIBERADO, PANIC.
Use-after-free: FIERRO_CHECK lee el tag. Si es LIBERADO, PANIC con nombre del tipo.
Handle inventado: un entero random como handle hace que el tag no coincida, produciendo PANIC.
Confusión de tipos: pasar un mapa a td_buscar hace que el tag no sea de TEXTO, produciendo PANIC.
Además, cuando free() pisa los primeros 8 bytes del chunk (tcache de glibc), el siguiente acceso al handle viejo lee basura, FIERRO_CHECK falla, y se produce un PANIC limpio. El Centinela es la red de seguridad que el programador no ve hasta que la necesita.
5.5 Reporte automático de memoria
__fierro_canary_init() registra memoria_reporte_atexit() con atexit(). Al salir del programa, el Centinela imprime un reporte con la cantidad de objetos vivos por tipo y los bytes consumidos. Si hay fugas, el número de objetos vivos se muestra con un mensaje de advertencia. Cero cambios en Fierro: cualquier programa con fuga se auto-delata al cerrar.
5.6 Builtins de diagnóstico expuestos a Fierro
memoria_vivos_textos() retorna i64 — cantidad de TextoDinamico vivos
memoria_vivos_mapas() retorna i64 — cantidad de HashMap vivos
memoria_vivos_listas() retorna i64 — cantidad de Lista_i64 vivos
memoria_vivos_json() retorna i64 — cantidad de JsonNodo vivos
memoria_bytes_usados() retorna i64 — bytes totales en uso
memoria_reporte() retorna vacio — imprime el reporte en el momento
Útil para mostrar en vivo en la GUI del demo integrado: si el contador de textos sube con cada REFRESH y nunca baja, hay una fuga visible en pantalla.
5.7 Límites fijos
JSON, regex y expresiones tienen límites fijos: EXP_MAX_TOK es 256, REGEX_MAX_INSTR es 1024. Sin malloc descontrolado. Los motores nativos son deterministas en memoria.

6. Bugs Corregidos Durante el H2
Bug 1: La fecha mostraba 11/11/2026 en vez de 18/11/2026.
Causa raíz: i64_a_texto usaba un único static char buf[32]. Dos llamadas seguidas se pisaban (aliasing).
Fix: Ring buffer de 8 slots en las tres funciones de conversión (i64_a_texto, f64_a_texto, f64_a_texto_prec).
Bug 2: fecha_parte no compilaba.
Causa raíz: Faltaba en los registros de builtins.
Fix: Agregado a codegen.rs (extern_retornos, extern_parametros y declarar_funcion) y a type_checker.rs.
Bug 3: Hora desfasada.
Causa raíz: Se usaba gmtime en vez de zona local.
Fix: localtime() con respeto de la variable de entorno TZ.
Bug 4: declare duplicados en LLVM IR.
Causa raíz: Builtins registrados dos veces.
Fix: HashSet "declaradas" en declarar_funcion().
Bug 5: 20 objetos TextoDinamico fugados al salir de 92_formato.fi.
Causa raíz: Las funciones de formato retornaban td_como_texto() sin liberar el handle.
Fix: texto_temporal() con ring de 32 slots más td_liberar() antes de retornar.
Bug 6: ed25519_sign y ed25519_verify eran stubs.
Causa raíz: Faltaba SHA-512.
Estado: Pendiente en H3 (ver Roadmap).

7. Compilación y Ejecución
Debian, Ubuntu, Linux Mint (también WSL2 en Windows)
Instalar dependencias:
sudo apt update
sudo apt install rustc cargo clang llvm libraylib-dev
Si la distribución no trae Raylib 6.x, compilar desde fuente:
git clone https://github.com/raysan5/raylib
cd raylib/src
make PLATFORM=Desktop
sudo make install
cd ../..
Compilar el lenguaje:
cargo build
Compilar y ejecutar un programa .fi:
cargo run -- run 93_demo_integrado.fi
./93_demo_integrado
Windows
La ruta recomendada es WSL2 con Ubuntu o Mint (probado y funcionando con GLFW-X11 y Mesa/llvmpipe). Soporte nativo MSVC queda en el Roadmap H3.
Verificación de la toolchain
rustc --version
clang --version
llc --version

8. El Demo Integrado (93_demo_integrado.fi)
Archivo autocontenido (sin usar) que demuestra las cuatro librerías juntas:
Título azul más subtítulo gris (gui_basica)
Sección ARCHIVOS: lista los primeros 8 elementos del directorio (sistema_archivos)
Sección FECHA Y HORA: muestra 18/11/2026 y 18/11/2026 19:24 en amarillo (formato)
Sección ESTADÍSTICAS: conteo de archivos .fi y contador de refrescos en vivo
Botones REFRESH (recarga datos) y SALIR (cierre limpio)
Pipeline observado en la ejecución real:
Lexer: 1589 tokens
Parser: 17 funciones
Type Checker: tipos verificados
Codegen: 32987 bytes LLVM IR
Optimización: opt -O2 completada
Compilación: llc completada
Enlace: clang completado
Raylib: 6.5-dev con GLFW-X11, Mesa 26.0.8, llvmpipe (software GL)
Salida: Demo integrado finalizado correctamente.
Reporte de memoria: Textos vivos 0, sin fugas detectadas.

9. Referencia Rápida
Para compilar y correr: cargo run -- run archivo.fi
Para declarar variable: crear x: i64 = 42
Para definir función: laburo nombre(a: i64) : i64 { devolver a * 2 }
Para el punto de entrada: inicio { ... }
Para texto dinámico: td_nuevo() ... td_liberar(h)
Para lista de archivos: fs_listar_directorio(".") ... fs_lista_liberar(h)
Para fecha de hoy: formato_fecha(tiempo_unix())
Para botón GUI: si gui_boton(x, y, w, h, "OK") == 1 { ... }
Para comando del SO: procesos_ejecutar("ls -la")
Para ver fugas en vivo: memoria_vivos_textos() en el loop de la GUI
Para reporte al salir: automático, sin código extra

10. Roadmap — Horizonte 3 (propuesto)
Módulo 1: Criptografía Ed25519 real.
Base existente: ed25519.c con aritmética de curva completa (escalera de Montgomery).
Trabajo pendiente: implementar SHA-512, escalar firma real, agregar tests. Los actuales sign y verify son stubs.
Módulo 2: Structs en std.
Base existente: layouts ya funcionan en codegen.
Trabajo pendiente: serializar a JSON, implementar to_json y from_json.
Módulo 3: Manejo de errores.
Base existente: intentar, atrapador y lanzar ya están en IR.
Trabajo pendiente: quizas<T> end-to-end y operador ?.
Módulo 4: Fuentes TTF.
Base existente: Raylib LoadFont.
Trabajo pendiente: soporte de emojis y tipografía propia "Fierro".
Módulo 5: Red P2P básica.
Base existente: crear_socket_tcp y conectar_socket.
Trabajo pendiente: demo de chat entre dos nodos.
Módulo 6: Windows nativo.
Base existente: WSL2 probado.
Trabajo pendiente: build script CMake y raylib.dll.
Módulo 7: Gestor de paquetes.
Base existente: usar lib/... manual.
Trabajo pendiente: fierro install y repositorio abierto.
Módulo 8: Upgrade del Centinela.
Base existente: tag mágico.
Trabajo pendiente: tabla con contador de generación para protección ABA.

11. Filosofía
Fierro no compite con nadie: es una herramienta de desarrollo.
Un lenguaje en español, compilado a nativo, que corre desde hardware humilde hasta workstations, con seguridad militar y estética cuidada. Porque la funcionalidad sin belleza es un motor sin carrocería, y nadie quiere manejar un motor suelto.

El Centinela Fierro encarna esta filosofía: el programa sabe quién es y dónde está parado. No confía en que el programador no se equivoque; le da la red para que pueda caer sin romperse.
Construido con fierro-lang — hierro que no se oxida.

Gerardo D. Gómez
