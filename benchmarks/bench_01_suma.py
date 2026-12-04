import time

inicio = time.time()
suma = 0
i = 1
while i <= 100000000:
    suma += i
    i += 1
fin = time.time()
print("Suma 100M:", suma)
print("Tiempo (ms):", int((fin - inicio) * 1000))
