# 📚 Documentación de Builtins de Fierro

> ⚠️ **Nota:** Este documento se genera automáticamente a partir de `src/builtins.rs`.
> Para mejorar una descripción, agrega comentarios `///` justo encima de la función en `builtins.rs`.

## 📋 Índice de Funciones del Runtime

| Función | Retorno | Parámetros | Descripción |
|---------|---------|------------|-------------|
| `imprimir_i64` | `void` | `"i64"` | Imprime un número entero (i64) en la consola con un salto de línea. |
| `imprimir_texto` | `void` | `"i8*"` | Imprime una cadena de texto en la consola con un salto de línea. |
| `imprimir_f64` | `void` | `"double"` | Imprime un número decimal (double) en la consola con un salto de línea. |
| `imprimir_sin_salto` | `void` | `"i8*"` | Imprime una cadena de texto en la consola sin salto de línea. |
| `leer_i64` | `i64` | *ninguno* | Lee un número entero (i64) desde la entrada estándar. |
| `leer_f64` | `double` | *ninguno* | Lee un número decimal (double) desde la entrada estándar. |
| `leer_archivo` | `i8*` | `"i8*"` | Lee el contenido completo de un archivo y lo devuelve como texto. |
| `escribir_archivo` | `i64` | `"i8*"`, `"i8*"` | Escribe una cadena de texto en un archivo, sobrescribiendo su contenido. |
| `texto_a_i64` | `i64` | `"i8*"` | Convierte una cadena de texto a un número entero (i64). |
| `texto_a_f64` | `double` | `"i8*"` | Convierte una cadena de texto a un número decimal (double). |
| `f64_a_texto` | `i8*` | `"double"` | Convierte un número decimal (double) a su representación en texto. |
| `i64_a_texto` | `i8*` | `"i64"` | Convierte un número entero (i64) a su representación en texto. |
| `f64_a_texto_prec` | `i8*` | `"double"`, `"i64"` | Convierte un número decimal a texto con una precisión específica de decimales. |
| `texto_temporal` | `i8*` | `"i8*"` | Devuelve un puntero a una cadena temporal (útil para retornos rápidos sin asignar memoria). |
| `td_nuevo` | `handle` | *ninguno* | Crea y devuelve un nuevo handle de Texto Dinámico vacío. |
| `td_desde_texto` | `handle` | `"i8*"` | Crea un Texto Dinámico a partir de una cadena de texto existente. |
| `td_liberar` | `void` | `"handle"` | Libera la memoria asociada a un handle de Texto Dinámico. |
| `td_agregar` | `void` | `"handle"`, `"i8*"` | Concatena una cadena de texto al final de un Texto Dinámico. |
| `td_agregar_char` | `void` | `"handle"`, `"i64"` | Agrega un único carácter (código i64) al final de un Texto Dinámico. |
| `td_longitud` | `i64` | `"handle"` | Devuelve la cantidad de caracteres de un Texto Dinámico. |
| `td_obtener_char` | `i64` | `"handle"`, `"i64"` | Obtiene el código ASCII/Unicode del carácter en una posición específica. |
| `td_como_texto` | `i8*` | `"handle"` | Obtiene el puntero a la cadena de texto subyacente de un Texto Dinámico. |
| `td_buscar` | `i64` | `"handle"`, `"i8*"` | Busca la primera aparición de una subcadena y devuelve su índice (o -1 si no existe). |
| `td_contiene` | `i64` | `"handle"`, `"i8*"` | Retorna 1 si el Texto Dinámico contiene la subcadena, 0 en caso contrario. |
| `td_reemplazar` | `void` | `"handle"`, `"i8*"`, `"i8*"` | Reemplaza la primera aparición de una subcadena por otra nueva. |
| `td_substring` | `handle` | `"handle"`, `"i64"`, `"i64"` | Extrae y devuelve un nuevo Texto Dinámico con una porción del original. |
| `longitud_texto` | `i64` | `"i8*"` | Devuelve la longitud de una cadena de texto estática (i8*). |
| `lista_nueva_i64` | `handle` | *ninguno* | Crea y devuelve un nuevo handle de Lista de enteros (i64) vacía. |
| `lista_agregar_i64` | `void` | `"handle"`, `"i64"` | Agrega un número entero (i64) al final de la Lista. |
| `lista_obtener_i64` | `i64` | `"handle"`, `"i64"` | Obtiene el valor entero (i64) almacenado en un índice específico de la Lista. |
| `lista_longitud_i64` | `i64` | `"handle"` | Devuelve la cantidad de elementos almacenados en la Lista. |
| `lista_liberar` | `void` | `"handle"` | Libera la memoria asociada a una Lista y a todos sus elementos. |
| `mapa_nuevo` | `handle` | *ninguno* | Crea y devuelve un nuevo handle de HashMap (diccionario) vacío. |
| `mapa_liberar` | `void` | `"handle"` | Libera la memoria asociada a un HashMap y a todas sus claves/valores. |
| `mapa_insertar_i64` | `void` | `"handle"`, `"i8*"`, `"i64"` | Inserta o actualiza un par clave-valor (valor i64) en el HashMap. |
| `mapa_insertar_texto` | `void` | `"handle"`, `"i8*"`, `"i8*"` | Inserta o actualiza un par clave-valor (valor texto) en el HashMap. |
| `mapa_obtener_i64` | `i64` | `"handle"`, `"i8*"` | Obtiene el valor entero (i64) asociado a una clave en el HashMap. |
| `mapa_obtener_texto` | `handle` | `"handle"`, `"i8*"` | Obtiene el valor de texto asociado a una clave, devolviéndolo como Texto Dinámico. |
| `mapa_contiene` | `i64` | `"handle"`, `"i8*"` | Retorna 1 si la clave existe en el HashMap, 0 en caso contrario. |
| `mapa_eliminar` | `void` | `"handle"`, `"i8*"` | Elimina un par clave-valor del HashMap si la clave existe. |
| `mapa_tamano` | `i64` | `"handle"` | Devuelve la cantidad de pares clave-valor almacenados en el HashMap. |
| `seno` | `double` | `"double"` | Calcula y devuelve el seno de un ángulo en radianes. |
| `coseno` | `double` | `"double"` | Calcula y devuelve el coseno de un ángulo en radianes. |
| `tangente` | `double` | `"double"` | Calcula y devuelve la tangente de un ángulo en radianes. |
| `raiz_cuadrada` | `double` | `"double"` | Calcula y devuelve la raíz cuadrada de un número. |
| `potencia` | `double` | `"double"`, `"double"` | Eleva una base a un exponente y devuelve el resultado. |
| `logaritmo` | `double` | `"double"` | Calcula y devuelve el logaritmo natural de un número. |
| `redondear` | `i64` | `"double"` | Redondea un número decimal al entero más cercano. |
| `valor_absoluto` | `double` | `"double"` | Devuelve el valor absoluto (sin signo) de un número decimal. |
| `tiempo_unix` | `i64` | *ninguno* | Devuelve el tiempo actual en segundos desde la época Unix (1970). |
| `fecha_parte` | `i64` | `"i64"`, `"i64"` | Extrae una parte específica de una marca de tiempo (día, mes, año, hora, etc.). |
| `ray_init_window` | `void` | `"i64"`, `"i64"`, `"i8*"` | Inicializa la ventana gráfica con el ancho, alto y título especificados. |
| `ray_window_should_close` | `i64` | *ninguno* | Retorna 1 si el usuario solicitó cerrar la ventana, 0 en caso contrario. |
| `ray_begin_drawing` | `void` | *ninguno* | Inicia el modo de dibujo para la ventana actual. |
| `ray_end_drawing` | `void` | *ninguno* | Finaliza el modo de dibujo y muestra el frame renderizado en pantalla. |
| `ray_clear_background` | `void` | `"i64"`, `"i64"`, `"i64"`, `"i64"` | Limpia la pantalla con un color sólido especificado (RGBA). |
| `ray_draw_text` | `void` | `"i8*"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"` | Dibuja una cadena de texto en una posición (X, Y) con tamaño y color. |
| `ray_close_window` | `void` | *ninguno* | Cierra la ventana gráfica y libera los recursos de Raylib. |
| `ray_draw_rectangle` | `void` | `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"` | Dibuja un rectángulo sólido en una posición (X, Y) con dimensiones y color. |
| `ray_get_mouse_x` | `i64` | *ninguno* | Devuelve la coordenada X actual del puntero del mouse. |
| `ray_get_mouse_y` | `i64` | *ninguno* | Devuelve la coordenada Y actual del puntero del mouse. |
| `ray_is_mouse_pressed` | `i64` | *ninguno* | Retorna 1 si se presionó el botón izquierdo del mouse en este frame. |
| `ray_get_key_pressed` | `i64` | *ninguno* | Devuelve el código de la última tecla presionada, o 0 si no hubo ninguna. |
| `ray_get_key_pressed_raw` | `i64` | *ninguno* | Devuelve el código crudo de la tecla presionada sin mapeo de caracteres. |
| `ray_get_mouse_wheel` | `i64` | *ninguno* | Devuelve el delta de desplazamiento de la rueda del mouse (con acumulador de precisión). |
| `ray_is_key_down` | `i64` | `"i64"` | Retorna 1 si una tecla específica se mantiene presionada actualmente. |
| `ray_is_mouse_button_pressed` | `i64` | `"i64"` | Retorna 1 si se presionó un botón específico del mouse en este frame. |
| `ray_is_mouse_button_down` | `i64` | `"i64"` | Retorna 1 si un botón específico del mouse se mantiene presionado. |
| `ray_get_char_pressed` | `i64` | *ninguno* | Devuelve el carácter Unicode de la última tecla de texto presionada. |
| `cargar_fuente_ttf` | `i64` | `"i8*"`, `"i64"` | Carga una fuente TrueType desde un archivo y devuelve su índice (handle). |
| `dibujar_texto_fuente` | `void` | `"i64"`, `"i8*"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"`, `"i64"` | Dibuja texto usando una fuente TTF cargada, con tamaño y color. |
| `medir_texto_fuente` | `i64` | `"i64"`, `"i8*"`, `"i64"` | Mide el ancho en píxeles que ocuparía un texto con una fuente TTF. |
| `liberar_fuente` | `void` | `"i64"` | Libera la memoria de una fuente TTF cargada previamente. |
| `crear_socket_tcp` | `i64` | *ninguno* | Crea y devuelve un descriptor de socket para conexiones TCP. |
| `conectar_socket` | `i64` | `"i64"`, `"i8*"`, `"i64"` | Intenta conectar un socket a una dirección IP y puerto específicos. |
| `enviar_datos` | `i64` | `"i64"`, `"i8*"` | Envía una cadena de texto a través de un socket conectado. |
| `recibir_datos` | `i64` | `"i64"`, `"i8*"`, `"i64"` | Recibe datos de un socket y los almacena en un buffer, devolviendo la cantidad leída. |
| `cerrar_socket` | `void` | `"i64"` | Cierra un descriptor de socket y libera sus recursos. |
| `crear_buffer` | `i8*` | `"i64"` | Asigna y devuelve un buffer de texto crudo de un tamaño específico. |
| `liberar_buffer` | `void` | `"i8*"` | Libera la memoria de un buffer de texto crudo. |
| `obtener_texto_buffer` | `i8*` | `"i8*"` | Obtiene el puntero a la cadena de texto subyacente de un buffer. |
| `escuchar_socket` | `i64` | `"i64"` | Inicia un socket en modo escucha (servidor) en un puerto específico. |
| `aceptar_conexion` | `i64` | `"i64"` | Acepta una conexión entrante en un socket de escucha y devuelve el nuevo socket. |
| `json_parse` | `handle` | `"i8*"` | Analiza una cadena de texto JSON y devuelve un handle al árbol de nodos. |
| `json_tipo` | `i64` | `"handle"` | Devuelve el tipo de dato de un nodo JSON (nulo, booleano, número, texto, array, objeto). |
| `json_a_numero` | `double` | `"handle"` | Convierte el valor de un nodo JSON numérico a un tipo double. |
| `json_a_texto` | `i8*` | `"handle"` | Convierte el valor de un nodo JSON de texto a una cadena de texto. |
| `json_obtener` | `handle` | `"handle"`, `"i8*"` | Obtiene un nodo hijo de un objeto JSON usando su clave (nombre). |
| `json_indice` | `handle` | `"handle"`, `"i64"` | Obtiene un nodo hijo de un array JSON usando su índice numérico. |
| `json_longitud` | `i64` | `"handle"` | Devuelve la cantidad de elementos en un array o propiedades en un objeto JSON. |
| `json_liberar` | `void` | `"handle"` | Libera recursivamente la memoria de un árbol de nodos JSON. |
| `regex_coincide` | `i64` | `"i8*"`, `"i8*"` | Retorna 1 si el patrón de expresión regular coincide con todo el texto, 0 en caso contrario. |
| `regex_buscar` | `i64` | `"i8*"`, `"i8*"` | Busca la primera coincidencia del patrón en el texto y devuelve su posición (o -1). |
| `regex_es_email` | `i64` | `"i8*"` | Retorna 1 si el texto tiene un formato válido de correo electrónico, 0 en caso contrario. |
| `regex_es_url` | `i64` | `"i8*"` | Retorna 1 si el texto tiene un formato válido de URL, 0 en caso contrario. |
| `regex_es_telefono` | `i64` | `"i8*"` | Retorna 1 si el texto tiene un formato válido de número de teléfono, 0 en caso contrario. |
| `regex_es_numero` | `i64` | `"i8*"` | Retorna 1 si el texto representa un número válido (entero o decimal), 0 en caso contrario. |
| `expresiones_evaluar` | `double` | `"i8*"` | Evalúa una cadena de texto como una expresión matemática y devuelve el resultado. |
| `expresiones_valida` | `i64` | `"i8*"` | Retorna 1 si la expresión matemática es sintácticamente válida, 0 en caso contrario. |
| `expresiones_error` | `i8*` | *ninguno* | Devuelve el mensaje de error de la última evaluación de expresión fallida. |
| `expresiones_a_texto` | `i8*` | `"i8*"` | Evalúa una expresión y devuelve su resultado formateado como texto. |
| `expresiones_modo_grados` | `void` | `"i64"` | Configura el motor de expresiones para interpretar ángulos en grados (1) o radianes (0). |
| `expresiones_es_grados` | `i64` | *ninguno* | Retorna 1 si el motor de expresiones está configurado en modo grados, 0 si es radianes. |
| `expresiones_cantidad_tokens` | `i64` | `"i8*"` | Devuelve la cantidad de tokens (números, operadores, funciones) en una expresión. |
| `fs_ruta_actual` | `i8*` | *ninguno* | Devuelve la ruta del directorio de trabajo actual del proceso. |
| `fs_existe` | `i64` | `"i8*"` | Retorna 1 si el archivo o carpeta especificado existe en el sistema, 0 en caso contrario. |
| `fs_es_carpeta` | `i64` | `"i8*"` | Retorna 1 si la ruta especificada corresponde a un directorio, 0 en caso contrario. |
| `fs_crear_carpeta` | `i64` | `"i8*"` | Intenta crear un nuevo directorio en la ruta especificada. Retorna 1 si tuvo éxito. |
| `fs_listar_directorio` | `handle` | `"i8*"` | Lee el contenido de un directorio y devuelve un handle a una lista de nombres de archivos. |
| `fs_lista_longitud` | `i64` | `"handle"` | Devuelve la cantidad de elementos en una lista de directorio (FsLista). |
| `fs_lista_nombre` | `i8*` | `"handle"`, `"i64"` | Obtiene el nombre del archivo en un índice específico de una FsLista. |
| `fs_lista_liberar` | `void` | `"handle"` | Libera la memoria asociada a una lista de directorio (FsLista). |
| `procesos_ejecutar` | `i8*` | `"i8*"` | Ejecuta un comando en la shell del sistema y devuelve su salida estándar como texto. |
| `procesos_codigo_salida` | `i64` | `"i8*"` | Ejecuta un comando y devuelve su código de salida (0 para éxito). |
| `memoria_vivos_textos` | `i64` | *ninguno* | Devuelve la cantidad actual de objetos Texto Dinámico asignados en memoria. |
| `memoria_vivos_mapas` | `i64` | *ninguno* | Devuelve la cantidad actual de objetos HashMap asignados en memoria. |
| `memoria_vivos_listas` | `i64` | *ninguno* | Devuelve la cantidad actual de objetos Lista asignados en memoria. |
| `memoria_vivos_json` | `i64` | *ninguno* | Devuelve la cantidad actual de árboles JSON asignados en memoria. |
| `memoria_bytes_usados` | `i64` | *ninguno* | Devuelve el total de bytes asignados dinámicamente por el runtime de Fierro. |
| `memoria_reporte` | `void` | *ninguno* | Imprime en la consola un reporte detallado del estado actual de la memoria (Centinela). |
| `crypto_generar_claves` | `void` | `"i8*"`, `"i8*"` | Genera un par de claves (pública y privada) para criptografía Ed25519. |
| `crypto_firmar` | `void` | `"i8*"`, `"i8*"`, `"i64"`, `"i8*"` | Genera una firma digital para un mensaje usando una clave privada. |
| `crypto_verificar` | `i64` | `"i8*"`, `"i8*"`, `"i64"`, `"i8*"` | Verifica si una firma digital es válida para un mensaje y una clave pública dados. |

---
*Generado automáticamente. Total de funciones documentadas: **123***
