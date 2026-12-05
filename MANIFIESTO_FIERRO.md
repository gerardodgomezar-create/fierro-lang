Un lenguaje de programación soberano, en español latino, construido desde cero.

Nuestra Filosofía

Fierro nace de una convicción profunda: la tecnología debe ser accesible, comprensible y soberana. En un mundo donde los lenguajes de programación dominan el pensamiento computacional, creemos que el idioma no debe ser una barrera.
Principios Fundamentales
Soberanía Lingüística: Programar en tu idioma nativo no es una limitación, es una fortaleza.
Transparencia Radical: Cada componente del lenguaje es visible, comprensible y modificable.
Rendimiento sin Sacrificios: Compilación a código nativo, sin interpretes lentos.
Gestión de Memoria Predecible: Sin garbage collector, sin fugas, sin sorpresas.
Co-evolución Humano-Máquina: El lenguaje evoluciona con sus usuarios, no contra ellos.

Aquitectura: ¿Por Qué Así?

Compilador en Rust + Runtime en C + Librería en Fierro
Esta decisión no es accidental. Cada capa tiene un propósito:
Rust (Compilador): Seguridad de memoria, rendimiento, herramientas modernas.
C (Runtime): Acceso directo al sistema, compatibilidad, velocidad cruda.
Fierro (Librería Estándar): Dogfooding extremo. Si no podemos escribir nuestra propia librería en Fierro, algo está mal.
LLVM como Backend

No reinventamos la rueda del codegen. LLVM nos da:

Optimizaciones de nivel mundial
Soporte multiplataforma
Generación de código nativo eficiente
Sistema de Scopes en Lugar de Garbage Collector
El GC es mágico pero impredecible. Nuestro sistema de scopes es:
Determinista: Sabés exactamente cuándo se libera la memoria
Explícito: libera(ctx) hace lo que dice
Seguro: El Centinela detecta fugas en tiempo de ejecución

 Motor JSON Nativo: Un Hito Técnico

Construir un parser y serializador JSON 100% en Fierro no fue solo un ejercicio técnico. Fue una prueba de fuego:
¿Puede Fierro manejar estructuras de datos complejas? 
¿Puede Fierro hacer recursión sin fugas? 
¿Puede Fierro integrarse con su propio sistema de memoria? 
Este logro demuestra que Fierro no es un juguete. Es un lenguaje capaz de construir herramientas reales.

Base de Datos Nativa: Persistencia Soberana

No necesitamos SQLite o MongoDB para tener una BD. Con:
JSON nativo (parser + serializador)
HashMaps eficientes (con rehash y tombstones)
Sistema de archivos (lectura/escritura)
Construimos una base de datos completa en Fierro. Esto es soberanía técnica en su máxima expresión.

Criptografía y Seguridad

SHA-256, SHA-512, firmas digitales... No son features de lujo, son necesidades básicas para:
Blockchain y criptomonedas
Verificación de integridad
Autenticación segura
Fierro las tiene desde el día uno, porque la seguridad no es opcional.

Networking: Comunicación Nativa

Sockets TCP, buffers, protocolos personalizados. Fierro puede:
Construir servidores
Implementar clientes
Crear protocolos propios
Sin depender de librerías externas. Sin depender de otros lenguajes.

 Gráficos 2D: Visualización Inmediata

Con la integración de Raylib, Fierro puede:
Crear ventanas
Dibujar formas y texto
Manejar input (teclado, mouse)
Cargar fuentes TTF
Ideal para:
Juegos simples
Visualizaciones de datos
Dashboards interactivos

Herramientas educativas

 Expresiones Regulares: Poder de Texto
Validar emails, URLs, teléfonos. Buscar y reemplazar patrones. Todo nativo, sin librerías externas.

¿Qué Sigue?

Corto Plazo (Hito 4)

Números decimales (f64): Completar el sistema numérico
Sistema de módulos avanzado: importar y exportar con namespaces
Gestor de paquetes: fierro install <paquete>
Concurrencia: Hilos o modelo de actores
Servidor HTTP nativo: Web servers en Fierro puro

Mediano Plazo (Hito 5)

Inferencia de tipos: Menos boilerplate, más productividad
Genéricos: Código reutilizable y seguro
Macros: Metaprogramación poderosa
FFI mejorada: Integración con C/C++ sin fricción
IDE/Editor: Syntax highlighting, autocompletado, debugging
Largo Plazo (Visión 2030)
Compilador en Fierro: Self-hosting completo
Ecosistema maduro: Frameworks web, GUI, ML
Comunidad activa: Contribuciones, paquetes, herramientas
Adopción educativa: Escuelas, universidades, cursos online
Uso en producción: Empresas construyendo software real con Fierro

 Co-evolución: Humanos y Máquinas

Fierro no es solo un lenguaje. Es un experimento social:
¿Qué pasa cuando programamos en nuestro idioma nativo?
¿Qué pasa cuando el lenguaje es transparente y comprensible?
¿Qué pasa cuando la comunidad construye junto, no contra?
Creemos que las respuestas son profundamente positivas. Pero solo el tiempo lo dirá.

 Licencia Dual: MIT OR Apache-2.0

Elegimos licencia dual porque:
MIT: Para máxima adopción y simplicidad
Apache-2.0: Para protección de patentes y uso empresarial
Ambas son permisivas. Ambas respetan tu libertad. Ambas protegen al proyecto.

Agradecimientos

LLVM: Por hacer posible la compilación moderna
Rust: Por ser la base del compilador
C: Por ser el puente al sistema
Raylib: Por hacer los gráficos accesibles
Comunidad open-source: Por inspirar con cada proyecto

 Contacto

GitHub: @gerardodgomezar-create
Email: gerardod.gomez.ar@gmail.com
Fierro: Porque programar debe ser natural, soberano y poderoso.

 Hecho con amor en Latinoamérica


Motor JSON nativo (parser + serializador)
Base de datos nativa con persistencia
Sistema de scopes con Centinela de memoria
HashMaps con rehash y tombstones
Criptografía (SHA-256/512)
Networking (sockets TCP)
Gráficos 2D (Raylib)
Expresiones regulares
Licencia dual MIT OR Apache-2.0
Ejemplos de código actualizados
Hoja de ruta completa

 MANIFIESTO_FIERRO.md ahora refleja:

La filosofía detrás de cada decisión técnica
Los hitos logrados (JSON nativo, BD nativa)
La visión de co-evolución humano-máquina
El roadmap técnico y social
