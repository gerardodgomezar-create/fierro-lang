El primer lenguaje de programación compilado, soberano y 100% en español latino.

 Visión

Fierro es un lenguaje de programación que nace de la convicción de que la tecnología debe ser accesible, soberana y construida con identidad propia. No es un clon de Python o JavaScript traducido al español; es un lenguaje diseñado desde cero con:
Sintaxis en español latino natural (no traducciones forzadas)
Compilación a código nativo vía LLVM (máximo rendimiento)
Gestión de memoria automática con sistema de scopes (sin fugas garantizadas)
Filosofía de co-evolución entre humanos y máquinas

 Características Principales

🏗️Arquitectura del Lenguaje

Compilador completo en Rust: Lexer, Parser, Type Checker, Codegen LLVM
Runtime en C: Funciones de sistema optimizadas (I/O, memoria, redes, criptografía)
Librería estándar en Fierro: Módulos escritos 100% en el propio lenguaje (dogfooding)
Sistema de tipos estático: Verificación en tiempo de compilación

 Gestión de Memoria Automática

Sistema de scopes: Todos los recursos se registran en contextos
Función libera(ctx): Liberación automática de listas, mapas, textos y JSON
Centinela de memoria: Detección de fugas en tiempo de ejecución
Cero garbage collector: Sin pausas ni overhead impredecible

 Estructuras de Datos Nativas

Listas dinámicas: Arrays de enteros con redimensionamiento automático
HashMaps: Tablas hash con rehash automático al 70% de ocupación
Tombstones: Borrado eficiente sin pérdida de slots
Texto dinámico: Strings mutables con manejo de caracteres UTF-8

 Motor JSON 100% Nativo

Parser recursivo: Soporta objetos, arrays, strings, números, booleanos, null
Serializador nativo: Convierte árboles JSON de vuelta a texto válido
Escape de caracteres: Manejo correcto de \", \\, \n, \r, \t
Anidamiento ilimitado: Objetos dentro de objetos, arrays dentro de arrays
Cero dependencia de C: Todo el parsing/serialización escrito en Fierro

🗄️ Base de Datos Nativa

Persistencia en JSON: Guarda y carga datos desde archivos .json
Tablas con índices: Organización por "tablas" con IDs únicos
Operaciones CRUD: Crear, leer, actualizar y eliminar registros
Control de cambios: Flag dirty para optimizar escrituras a disco
Integración con JSON nativo: Usa el parser/serializador de Fierro

 Criptografía y Seguridad

SHA-256 y SHA-512: Hashing criptográfico para blockchain y verificación
Firma digital: Generación y verificación de firmas criptográficas
Generación de claves: Soporte para pares de claves pública/privada

 Networking

Sockets TCP: Cliente y servidor para comunicación en red
Protocolos personalizados: Construye tus propios protocolos sobre TCP
Buffer management: Manejo eficiente de datos entrantes/salientes

 Gráficos 2D (Raylib)

Ventanas y dibujo: Creación de ventanas, rectángulos, texto
Input handling: Teclado, mouse, eventos
Fuentes TTF: Carga y renderizado de fuentes personalizadas

 Expresiones Regulares

Validación: Email, URLs, teléfonos, números
Búsqueda y reemplazo: Manipulación avanzada de texto
Motor nativo: Integrado en el runtime de C

 Instalación

Requisitos
Rust (última versión estable)
LLVM (para optimización)
Clang (para enlazado)
Linux (WSL2 en Windows funciona perfectamente)

Pasos

# Clonar el repositorio
git clone https://github.com/gerardodgomezar-create/fierro-lang.git
cd fierro-lang

# Compilar el compilador
cargo build --release

# Agregar al PATH (opcional)
export PATH="$PWD/target/release:$PATH"

 Primer Programa
Crea un archivo hola.fi:

laburo inicio(): vacio {
    imprimir_texto("¡Hola mundo desde Fierro!")
    imprimir_i64(42)
}


Compila y ejecuta:

cargo run -- run hola.fi
./hola

Ejemplos
Parser JSON Nativo

usar "json"
usar "memoria"

laburo inicio(): vacio {
    crear ctx: i64 = scope_nuevo()
    
    // Parsear JSON
    crear json_txt: texto = "{\"nombre\": \"Gerardo\", \"edad\": 44}"
    crear nodo: i64 = json_parsear(ctx, json_txt)
    
    // Acceder a datos
    crear nombre: texto = json_obtener_texto(nodo, "nombre")
    imprimir_texto(nombre)  // Imprime: Gerardo
    
    // Serializar de vuelta
    crear json_salida: texto = json_serializar(ctx, nodo)
    imprimir_texto(json_salida)
    
    // Liberar todo automáticamente
    libera(ctx)
}


Base de Datos con Persistencia

usar "basedatos"
usar "memoria"

laburo inicio(): vacio {
    crear ctx: i64 = scope_nuevo()
    
    // Abrir/crear base de datos
    crear db: i64 = bd_abrir(ctx, "usuarios.json")
    
    // Crear un registro
    crear reg: i64 = scope_mapa_nuevo(ctx)
    mapa_insertar_texto(reg, "nombre", "Ana")
    mapa_insertar_i64(reg, "edad", 28)
    
    // Insertar en la tabla "usuarios" con ID 1
    bd_insertar(ctx, db, "usuarios", 1, reg)
    
    // Guardar a disco
    bd_guardar(ctx, db)
    
    // Recuperar
    crear usuario: i64 = bd_obtener(db, "usuarios", 1)
    imprimir_texto(mapa_obtener_texto(usuario, "nombre"))  // Imprime: Ana
    
    libera(ctx)
}

Servidor TCP Simple

usar "sockets"

laburo inicio(): vacio {
    crear servidor: i64 = crear_socket_tcp()
    escuchar_socket(servidor, 8080)
    
    imprimir_texto("Servidor escuchando en puerto 8080...")
    
    crear cliente: i64 = aceptar_conexion(servidor)
    crear buffer: i64 = crear_buffer(1024)
    
    recibir_datos(cliente, buffer, 1024)
    crear mensaje: texto = obtener_texto_buffer(buffer)
    
    imprimir_texto("Mensaje recibido:")
    imprimir_texto(mensaje)
    
    cerrar_socket(cliente)
    cerrar_socket(servidor)
}

Documentación

MANIFIESTO_FIERRO.md: Filosofía y principios del lenguaje
README_H2.md: Guía técnica detallada (Hito 2)
ejemplos/: Colección de programas de ejemplo
tests/: Pruebas unitarias y de integración

🗺️ Hoja de Ruta

 Completado (Hito 1-3)

Compilador básico (Lexer, Parser, Codegen)
Sistema de tipos estático
Gestión de memoria con scopes
Librería estándar (texto, listas, mapas)
Motor JSON nativo (parser + serializador)
Base de datos nativa con persistencia
Criptografía (SHA-256, SHA-512, firmas)
Networking (sockets TCP)
Gráficos 2D (integración Raylib)
Expresiones regulares
Licencia dual MIT OR Apache-2.0

 En Progreso (Hito 4)

Soporte para números decimales (f64)
Sistema de módulos avanzado
Gestor de paquetes (fierro install)
Concurrencia (hilos o modelo de actores)
Servidor HTTP nativo

 Futuro (Hito 5+)

Inferencia de tipos
Genéricos
Macros
FFI (Foreign Function Interface) mejorada
IDE/Editor con syntax highlighting
Documentación oficial completa

 Contribuciones

Fierro es un proyecto de código abierto y las contribuciones son bienvenidas. Sin embargo, en esta etapa inicial, el desarrollo está siendo guiado directamente por el creador.
Si quieres seguir el proyecto o reportar problemas, usa los Issues de GitHub.

 Licencia

Fierro se distribuye bajo licencia dual, a elección del usuario:
MIT (LICENSE) - Para máxima simplicidad y adopción
Apache License 2.0 (LICENSE-APACHE) - Para protección de patentes
Copyright (c) 2026 Gerardo D. Gómez
Cualquier contribución enviada al proyecto se considerará bajo los mismos términos de la licencia dual, sin condiciones adicionales.

 Agradecimientos

LLVM: Por proporcionar una infraestructura de compilación robusta
Rust: Por ser el lenguaje base del compilador
Raylib: Por hacer accesible el desarrollo de gráficos 2D
Comunidad open-source: Por inspirar con proyectos como Python, Ruby y Lua

 Contacto

GitHub: @gerardodgomezar-create
Email: gerardod.gomez.ar@gmail.com
Fierro está escrito en Rust. Necesitas tener `rustc`, `cargo`, `llvm` y `clang` instalados en tu sistema.

1. Clona el repositorio:
   ```bash
   git clone https://github.com/tu-usuario/fierro-lang.git
   cd fierro-lang

