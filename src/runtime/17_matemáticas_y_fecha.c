// ==========================================
// MATEMÁTICAS Y FECHA
// ==========================================

double raiz_cuadrada(double n) { return sqrt(n); }
double seno(double rad) { return sin(rad); }
double coseno(double rad) { return cos(rad); }
double tangente(double rad) { return tan(rad); }
double potencia(double base, double exponente) { return pow(base, exponente); }
double logaritmo(double n) { return log(n); }
long long redondear(double n) { return (long long)round(n); }
double valor_absoluto(double n) { return fabs(n); }
long long tiempo_unix() { return (long long)time(NULL); }

long long fecha_parte(long long timestamp, long long parte) {
    time_t t = (time_t)timestamp;
    struct tm* tm_info = localtime(&t);
    if (!tm_info) return 0;
    switch(parte) {
        case 0: return tm_info->tm_mday;
        case 1: return tm_info->tm_mon + 1;
        case 2: return tm_info->tm_year + 1900;
        case 3: return tm_info->tm_hour;
        case 4: return tm_info->tm_min;
        case 5: return tm_info->tm_sec;
        default: return 0;
    }
}
