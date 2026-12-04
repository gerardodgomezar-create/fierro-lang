import time

inicio = time.time()
resultado = ""
for i in range(10000):
    resultado += "Hola mundo Fierro "
fin = time.time()
print("String length:", len(resultado))
print("Tiempo (ms):", int((fin - inicio) * 1000))
