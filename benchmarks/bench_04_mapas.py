import time

inicio = time.time()
m = {}
for i in range(100000):
    m[str(i)] = i * 2
suma = 0
for j in range(100000):
    suma += m[str(j)]
fin = time.time()
print("Mapa suma:", suma)
print("Tiempo (ms):", int((fin - inicio) * 1000))
