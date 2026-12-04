import socket
import time

inicio = time.time()
cliente = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
cliente.connect(('127.0.0.1', 8888))

for i in range(10000):
    cliente.sendall(str(i).encode())
    data = cliente.recv(1024)

fin = time.time()
cliente.close()
print("TCP mensajes: 10000")
print("Tiempo (ms):", int((fin - inicio) * 1000))
