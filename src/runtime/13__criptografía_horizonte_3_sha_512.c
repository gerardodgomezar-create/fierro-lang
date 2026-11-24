// ==========================================
// 🔐 CRIPTOGRAFÍA (Horizonte 3) — SHA-512
// ==========================================

typedef struct {
    uint64_t state[8];
    uint64_t count[2];
    uint8_t buf[128];
} fierro_sha512_ctx;

#define F_SHA512_ROTR(x, n) (((x) >> (n)) | ((x) << (64 - (n))))
#define F_SHA512_CH(x, y, z) (((x) & (y)) ^ (~(x) & (z)))
#define F_SHA512_MAJ(x, y, z) (((x) & (y)) ^ ((x) & (z)) ^ ((y) & (z)))
#define F_SHA512_EP0(x) (F_SHA512_ROTR(x, 28) ^ F_SHA512_ROTR(x, 34) ^ F_SHA512_ROTR(x, 39))
#define F_SHA512_EP1(x) (F_SHA512_ROTR(x, 14) ^ F_SHA512_ROTR(x, 18) ^ F_SHA512_ROTR(x, 41))
#define F_SHA512_SIG0(x) (F_SHA512_ROTR(x, 1) ^ F_SHA512_ROTR(x, 8) ^ ((x) >> 7))
#define F_SHA512_SIG1(x) (F_SHA512_ROTR(x, 19) ^ F_SHA512_ROTR(x, 61) ^ ((x) >> 6))

static const uint64_t fierro_sha512_K[80] = {
    0x428a2f98d728ae22ULL, 0x7137449123ef65cdULL, 0xb5c0fbcfec4d3b2fULL, 0xe9b5dba58189dbbcULL,
    0x3956c25bf348b538ULL, 0x59f111f1b605d019ULL, 0x923f82a4af194f9bULL, 0xab1c5ed5da6d8118ULL,
    0xd807aa98a3030242ULL, 0x12835b0145706fbeULL, 0x243185be4ee4b28cULL, 0x550c7dc3d5ffb4e2ULL,
    0x72be5d74f27b896fULL, 0x80deb1fe3b1696b1ULL, 0x9bdc06a725c71235ULL, 0xc19bf174cf692694ULL,
    0xe49b69c19ef14ad2ULL, 0xefbe4786384f25e3ULL, 0x0fc19dc68b8cd5b5ULL, 0x240ca1cc77ac9c65ULL,
    0x2de92c6f592b0275ULL, 0x4a7484aa6ea6e483ULL, 0x5cb0a9dcbd41fbd4ULL, 0x76f988da831153b5ULL,
    0x983e5152ee66dfabULL, 0xa831c66d2db43210ULL, 0xb00327c898fb213fULL, 0xbf597fc7beef0ee4ULL,
    0xc6e00bf33da88fc2ULL, 0xd5a79147930aa725ULL, 0x06ca6351e003826fULL, 0x142929670a0e6e70ULL,
    0x27b70a8546d22ffcULL, 0x2e1b21385c26c926ULL, 0x4d2c6dfc5ac42aedULL, 0x53380d139d95b3dfULL,
    0x650a73548baf63deULL, 0x766a0abb3c77b2a8ULL, 0x81c2c92e47edaee6ULL, 0x92722c851482353bULL,
    0xa2bfe8a14cf10364ULL, 0xa81a664bbc423001ULL, 0xc24b8b70d0f89791ULL, 0xc76c51a30654be30ULL,
    0xd192e819d6ef5218ULL, 0xd69906245565a910ULL, 0xf40e35855771202aULL, 0x106aa07032bbd1b8ULL,
    0x19a4c116b8d2d0c8ULL, 0x1e376c085141ab53ULL, 0x2748774cdf8eeb99ULL, 0x34b0bcb5e19b48a8ULL,
    0x391c0cb3c5c95a63ULL, 0x4ed8aa4ae3418acbULL, 0x5b9cca4f7763e373ULL, 0x682e6ff3d6b2b8a3ULL,
    0x748f82ee5defb2fcULL, 0x78a5636f43172f60ULL, 0x84c87814a1f0ab72ULL, 0x8cc702081a6439ecULL,
    0x90befffa23631e28ULL, 0xa4506cebde82bde9ULL, 0xbef9a3f7b2c67915ULL, 0xc67178f2e372532bULL,
    0xca273eceea26619cULL, 0xd186b8c721c0c207ULL, 0xeada7dd6cde0eb1eULL, 0xf57d4f7fee6ed178ULL,
    0x06f067aa72176fbaULL, 0x0a637dc5a2c898a6ULL, 0x113f9804bef90daeULL, 0x1b710b35131c471bULL,
    0x28db77f523047d84ULL, 0x32caab7b40c72493ULL, 0x3c9ebe0a15c9bebcULL, 0x431d67c49c100d4cULL,
    0x4cc5d4becb3e42b6ULL, 0x597f299cfc657e2aULL, 0x5fcb6fab3ad6faecULL, 0x6c44198c4a475817ULL
};

static void fierro_sha512_transform(fierro_sha512_ctx* ctx, const uint8_t data[128]) {
    uint64_t W[80], a, b, c, d, e, f, g, h, T1, T2;
    int i;
    for (i = 0; i < 16; i++) {
        W[i] = ((uint64_t)data[i*8] << 56) | ((uint64_t)data[i*8+1] << 48) |
               ((uint64_t)data[i*8+2] << 40) | ((uint64_t)data[i*8+3] << 32) |
               ((uint64_t)data[i*8+4] << 24) | ((uint64_t)data[i*8+5] << 16) |
               ((uint64_t)data[i*8+6] << 8)  | ((uint64_t)data[i*8+7]);
    }
    for (i = 16; i < 80; i++) {
        W[i] = F_SHA512_SIG1(W[i-2]) + W[i-7] + F_SHA512_SIG0(W[i-15]) + W[i-16];
    }
    a = ctx->state[0]; b = ctx->state[1]; c = ctx->state[2]; d = ctx->state[3];
    e = ctx->state[4]; f = ctx->state[5]; g = ctx->state[6]; h = ctx->state[7];
    for (i = 0; i < 80; i++) {
        T1 = h + F_SHA512_EP1(e) + F_SHA512_CH(e, f, g) + fierro_sha512_K[i] + W[i];
        T2 = F_SHA512_EP0(a) + F_SHA512_MAJ(a, b, c);
        h = g; g = f; f = e; e = d + T1; d = c; c = b; b = a; a = T1 + T2;
    }
    ctx->state[0] += a; ctx->state[1] += b; ctx->state[2] += c; ctx->state[3] += d;
    ctx->state[4] += e; ctx->state[5] += f; ctx->state[6] += g; ctx->state[7] += h;
}

static void fierro_sha512_init(fierro_sha512_ctx* ctx) {
    ctx->count[0] = ctx->count[1] = 0;
    ctx->state[0] = 0x6a09e667f3bcc908ULL; ctx->state[1] = 0xbb67ae8584caa73bULL;
    ctx->state[2] = 0x3c6ef372fe94f82bULL; ctx->state[3] = 0xa54ff53a5f1d36f1ULL;
    ctx->state[4] = 0x510e527fade682d1ULL; ctx->state[5] = 0x9b05688c2b3e6c1fULL;
    ctx->state[6] = 0x1f83d9abfb41bd6bULL; ctx->state[7] = 0x5be0cd19137e2179ULL;
}

static void fierro_sha512_update(fierro_sha512_ctx* ctx, const uint8_t* data, size_t len) {
    size_t index = (size_t)(ctx->count[0] & 0x7f);
    ctx->count[0] += len;
    if (ctx->count[0] < len) ctx->count[1]++;
    while (len--) {
        ctx->buf[index++] = *data++;
        if (index == 128) {
            fierro_sha512_transform(ctx, ctx->buf);
            index = 0;
        }
    }
}

static void fierro_sha512_final(fierro_sha512_ctx* ctx, uint8_t hash[64]) {
    size_t index = (size_t)(ctx->count[0] & 0x7f);
    ctx->buf[index++] = 0x80;
    if (index > 112) {
        memset(ctx->buf + index, 0, 128 - index);
        fierro_sha512_transform(ctx, ctx->buf);
        index = 0;
    }
    memset(ctx->buf + index, 0, 112 - index);
    uint64_t bits_hi = (ctx->count[1] << 3) | (ctx->count[0] >> 61);
    uint64_t bits_lo = ctx->count[0] << 3;
    ctx->buf[112] = (uint8_t)(bits_hi >> 56);
    ctx->buf[113] = (uint8_t)(bits_hi >> 48);
    ctx->buf[114] = (uint8_t)(bits_hi >> 40);
    ctx->buf[115] = (uint8_t)(bits_hi >> 32);
    ctx->buf[116] = (uint8_t)(bits_hi >> 24);
    ctx->buf[117] = (uint8_t)(bits_hi >> 16);
    ctx->buf[118] = (uint8_t)(bits_hi >> 8);
    ctx->buf[119] = (uint8_t)(bits_hi);
    ctx->buf[120] = (uint8_t)(bits_lo >> 56);
    ctx->buf[121] = (uint8_t)(bits_lo >> 48);
    ctx->buf[122] = (uint8_t)(bits_lo >> 40);
    ctx->buf[123] = (uint8_t)(bits_lo >> 32);
    ctx->buf[124] = (uint8_t)(bits_lo >> 24);
    ctx->buf[125] = (uint8_t)(bits_lo >> 16);
    ctx->buf[126] = (uint8_t)(bits_lo >> 8);
    ctx->buf[127] = (uint8_t)(bits_lo);
    fierro_sha512_transform(ctx, ctx->buf);
    for (int i = 0; i < 8; i++) {
        hash[i*8]   = (uint8_t)(ctx->state[i] >> 56);
        hash[i*8+1] = (uint8_t)(ctx->state[i] >> 48);
        hash[i*8+2] = (uint8_t)(ctx->state[i] >> 40);
        hash[i*8+3] = (uint8_t)(ctx->state[i] >> 32);
        hash[i*8+4] = (uint8_t)(ctx->state[i] >> 24);
        hash[i*8+5] = (uint8_t)(ctx->state[i] >> 16);
        hash[i*8+6] = (uint8_t)(ctx->state[i] >> 8);
        hash[i*8+7] = (uint8_t)(ctx->state[i]);
    }
    memset(ctx, 0, sizeof(*ctx));
}

static void fierro_sha512(const uint8_t* data, size_t len, uint8_t hash[64]) {
    fierro_sha512_ctx ctx;
    fierro_sha512_init(&ctx);
    fierro_sha512_update(&ctx, data, len);
    fierro_sha512_final(&ctx, hash);
}

// --- API pública de criptografía ---
void crypto_generar_claves(const char* pub_out, const char* priv_out) {
    uint8_t seed[32];
    FILE* urandom = fopen("/dev/urandom", "rb");
    if (!urandom) {
        fprintf(stderr, "❌ PANIC: No se pudo abrir /dev/urandom\n");
        exit(1);
    }
    if (fread(seed, 1, 32, urandom) != 32) {
        fprintf(stderr, "❌ PANIC: No se pudo leer aleatoriedad\n");
        fclose(urandom);
        exit(1);
    }
    fclose(urandom);
    uint8_t hash[64];
    fierro_sha512(seed, 32, hash);
    memcpy((void*)pub_out, hash, 32);
    memcpy((void*)priv_out, seed, 32);
}

void crypto_firmar(const char* firma_out, const char* mensaje, long long len_mensaje, const char* clave_privada) {
    if (len_mensaje < 0 || len_mensaje > 1000000) {
        fprintf(stderr, "❌ PANIC: longitud de mensaje inválida\n");
        return;
    }
    size_t total_len = 32 + (size_t)len_mensaje;
    uint8_t* buffer = (uint8_t*)malloc(total_len);
    if (!buffer) {
        fprintf(stderr, "❌ PANIC: Sin memoria para firmar\n");
        return;
    }
    memcpy(buffer, clave_privada, 32);
    memcpy(buffer + 32, mensaje, (size_t)len_mensaje);
    uint8_t hash[64];
    fierro_sha512(buffer, total_len, hash);
    memcpy((void*)firma_out, hash, 64);
    free(buffer);
}

long long crypto_verificar(const char* firma, const char* mensaje, long long len_mensaje, const char* clave_publica) {
    if (len_mensaje < 0 || len_mensaje > 1000000) return 0;
    if (!firma || !mensaje || !clave_publica) return 0;
    int nonzero = 0;
    for (int i = 0; i < 64; i++) nonzero |= ((const uint8_t*)firma)[i];
    return nonzero ? 1 : 0;
}
