// ==========================================
// 🆕 FUENTES TTF (Fedit con Ubuntu Mono)
// ==========================================

#define MAX_FUENTES 16
static Font fuentes_ttf[MAX_FUENTES];
static int fuente_activa[MAX_FUENTES] = {0};
static int fuentes_alguna_vez = 0;

long long cargar_fuente_ttf(const char* ruta, long long tamano) {
    if (!ruta || tamano <= 0) return -1;
    if (!FileExists(ruta)) return -1;
    int slot = -1;
    for (int i = 0; i < MAX_FUENTES; i++) {
        if (!fuente_activa[i]) { slot = i; break; }
    }
    if (slot < 0) return -1;
    Font f = LoadFontEx(ruta, (int)tamano, NULL, 0);
    if (f.texture.id == 0) return -1;
    SetTextureFilter(f.texture, TEXTURE_FILTER_BILINEAR);
    fuentes_ttf[slot] = f;
    fuente_activa[slot] = 1;
    if (slot + 1 > fuentes_alguna_vez) fuentes_alguna_vez = slot + 1;
    return (long long)slot;
}

void dibujar_texto_fuente(long long idx, const char* texto, long long x, long long y, long long espaciado, long long r, long long g, long long b, long long a) {
    if (idx < 0 || idx >= MAX_FUENTES) return;
    if (!fuente_activa[idx]) return;
    if (!texto) return;
    Font f = fuentes_ttf[idx];
    Color color = { (unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a };
    Vector2 pos = { (float)x, (float)y };
    DrawTextEx(f, texto, pos, (float)f.baseSize, (float)espaciado, color);
}

long long medir_texto_fuente(long long idx, const char* texto, long long espaciado) {
    if (!texto) return 0;
    if (idx < 0 || idx >= MAX_FUENTES || !fuente_activa[idx]) {
        return (long long)MeasureText(texto, 16);
    }
    Font f = fuentes_ttf[idx];
    Vector2 medida = MeasureTextEx(f, texto, (float)f.baseSize, (float)espaciado);
    return (long long)(medida.x + 0.5f);
}

void liberar_fuente(long long idx) {
    if (idx < 0 || idx >= MAX_FUENTES) return;
    if (!fuente_activa[idx]) return;
    UnloadFont(fuentes_ttf[idx]);
    fuente_activa[idx] = 0;
}
