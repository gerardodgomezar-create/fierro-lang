import time

inicio = time.time()
a, b = 0, 1
for _ in range(50):
    a, b = b, a + b
fin = time.time()
print("Fibonacci(50):", b)
print("Tiempo (ms):", int((fin - inicio) * 1000))
