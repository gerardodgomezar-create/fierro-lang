// ==========================================
// 🎨 RAYLIB WRAPPERS (GUI) — Módulo 15
// ==========================================
// Scroll fluido tipo Word/Write, sin delay inicial,
// sin reseteo al cambiar de dirección.
// ==========================================

void ray_init_window(long long ancho, long long alto, const char* titulo) {
    InitWindow((int)ancho, (int)alto, titulo);
}

long long ray_window_should_close() {
    return WindowShouldClose() ? 1 : 0;
}

void ray_begin_drawing() { BeginDrawing(); }
void ray_end_drawing() { EndDrawing(); }

void ray_clear_background(long long r, long long g, long long b, long long a) {
    Color color = { (unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a };
    ClearBackground(color);
}

void ray_draw_text(const char* texto, long long posX, long long posY, long long fontSize,
                   long long r, long long g, long long b, long long a) {
    Color color = { (unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a };
    DrawText(texto, (int)posX, (int)posY, (int)fontSize, color);
}

void ray_close_window() { CloseWindow(); }

void ray_draw_rectangle(long long x, long long y, long long w, long long h,
                        long long r, long long g, long long b, long long a) {
    Color color = { (unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a };
    DrawRectangle((int)x, (int)y, (int)w, (int)h, color);
}

long long ray_get_mouse_x() { return (long long)GetMouseX(); }
long long ray_get_mouse_y() { return (long long)GetMouseY(); }
long long ray_is_mouse_pressed() { return IsMouseButtonPressed(MOUSE_BUTTON_LEFT) ? 1 : 0; }
long long ray_get_key_pressed_raw() { return (long long)GetKeyPressed(); }

long long ray_get_key_pressed() {
    long long k = (long long)GetKeyPressed();
    if (k >= 320 && k <= 329) return k - 272;
    if (k == 330) return 46;
    if (k == 331) return 47;
    if (k == 332) return 42;
    if (k == 333) return 45;
    if (k == 334) return 43;
    if (k == 335) return 257;
    if (k == 336) return 61;
    return k;
}

// ==========================================
// 🆕 SCROLL FLUIDO TIPO WORD/WRITE
// ==========================================
// GetMouseWheelMove() devuelve float (ej: 0.3, -0.5, 2.0)
// Usamos umbral 0.5 para respuesta inmediata
// SIN reseteo al cambiar de dirección (mantenemos el impulso)
// ==========================================
static float wheel_acumulado = 0.0f;

long long ray_get_mouse_wheel() {
    float wheel = GetMouseWheelMove();
    
    // Si no hay movimiento, devolver 0 inmediatamente
    if (wheel == 0.0f) return 0;
    
    // Acumular (sin resetear al cambiar de dirección)
    wheel_acumulado += wheel;
    
    // Umbral bajo (0.5) para respuesta inmediata
    // Esto elimina el "delay inicial" de 2-3 líneas
    if (fabsf(wheel_acumulado) >= 0.5f) {
        long long resultado = (long long)wheel_acumulado;
        wheel_acumulado -= (float)resultado;
        return resultado;
    }
    
    return 0;
}

long long ray_is_key_down(long long tecla) {
    return IsKeyDown((int)tecla) ? 1 : 0;
}

long long ray_is_mouse_button_pressed(long long boton) {
    return IsMouseButtonPressed((int)boton) ? 1 : 0;
}

long long ray_is_mouse_button_down(long long boton) {
    return IsMouseButtonDown((int)boton) ? 1 : 0;
}

// ==========================================
// 🆕 FASE 4: Obtener carácter presionado
// ==========================================
long long ray_get_char_pressed() {
    int c = GetCharPressed();
    return (long long)c;
}
