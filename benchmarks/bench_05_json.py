import time
import json

inicio = time.time()
json_texto = '{"nombre":"Fierro","version":1,"lenguaje":"espanol","numeros":[1,2,3,4,5],"objeto":{"clave":"valor"}}'
suma = 0
for i in range(10000):
    data = json.loads(json_texto)
    suma += data["version"]
fin = time.time()
print("JSON suma:", suma)
print("Tiempo (ms):", int((fin - inicio) * 1000))
