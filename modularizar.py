import os
import re
import unicodedata

INPUT_FILE = "src/fierro_std.c"
OUTPUT_DIR = "src/runtime"

def clean_filename(name):
    # Elimina emojis y caracteres especiales, deja solo letras, números, espacios y guiones
    name = re.sub(r'[^\w\s-]', '', name)
    name = re.sub(r'[-\s]+', '_', name).strip().lower()
    return name

def main():
    if not os.path.exists(INPUT_FILE):
        print(f"❌ Error: No se encontró {INPUT_FILE}")
        return

    with open(INPUT_FILE, 'r', encoding='utf-8') as f:
        content = f.read()

    # Buscar el inicio de la primera sección real (Centinela)
    first_section_match = re.search(r'// ==========================================\s*\n// 🛡️ CENTINELA FIERRO', content)
    if not first_section_match:
        print("❌ Error: No se pudo encontrar el inicio de la primera sección.")
        return

    # El contenido superior son los #include y defines globales
    top_content = content[:first_section_match.start()].strip()
    remaining_content = content[first_section_match.start():]

    # Patrón para dividir por las secciones
    pattern = r'\n// ==========================================\s*\n// (.*?)\s*\n// ==========================================\s*\n'
    sections = re.split(pattern, remaining_content)

    os.makedirs(OUTPUT_DIR, exist_ok=True)
    includes_in_main = []

    print("📂 Dividiendo módulos...")
    for i in range(1, len(sections), 2):
        section_name = sections[i].strip()
        section_content = sections[i+1].strip()
        
        safe_name = clean_filename(section_name)
        file_idx = (i + 1) // 2
        filename = f"{file_idx:02d}_{safe_name}.c"
        filepath = os.path.join(OUTPUT_DIR, filename)
        
        with open(filepath, 'w', encoding='utf-8') as f:
            f.write(f"// ==========================================\n")
            f.write(f"// {section_name}\n")
            f.write(f"// ==========================================\n\n")
            f.write(section_content)
            f.write("\n")
            
        includes_in_main.append(f'#include "{filename}"')
        print(f"  ✅ Creado: {filename}")

    # Reescribir el archivo principal como punto de entrada Unity Build
    with open(INPUT_FILE, 'w', encoding='utf-8') as f:
        f.write("// ==========================================\n")
        f.write("// FIERRO LANG - UNITY BUILD ENTRY POINT\n")
        f.write("// NO EDITAR ESTE ARCHIVO DIRECTAMENTE.\n")
        f.write("// Edita los módulos individuales en src/runtime/\n")
        f.write("// ==========================================\n\n")
        f.write(top_content)
        f.write("\n\n")
        for inc in includes_in_main:
            f.write(f"{inc}\n")
            
    print("\n🎉 ¡Éxito! fierro_std.c ha sido modularizado de forma segura.")
    print("   Puedes compilar con 'cargo build' sin cambiar nada más.")

if __name__ == "__main__":
    main()
