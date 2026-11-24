// ==========================================
// 🆕 TEXTO TEMPORAL (Ring buffer de 32 slots)
// ==========================================

#define MAX_TEXTOS_TEMPORALES 32
static char textos_temporales[MAX_TEXTOS_TEMPORALES][512];
static int idx_texto_temporal = 0;

const char* texto_temporal(const char* origen) {
    if (!origen) return "";
    char* buf = textos_temporales[idx_texto_temporal];
    idx_texto_temporal = (idx_texto_temporal + 1) & (MAX_TEXTOS_TEMPORALES - 1);
    strncpy(buf, origen, 511);
    buf[511] = '\0';
    return buf;
}
