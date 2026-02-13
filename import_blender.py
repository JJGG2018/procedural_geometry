"""
Script de Python para Blender: Importar geometría procedural
Uso: Ejecuta este script desde Blender (Alt+P en el Text Editor)
     o desde línea de comandos: blender --python import_procedural.py
"""

import bpy
import os
from pathlib import Path

# Configuración
OUTPUT_DIR = "output"  # Directorio donde están los archivos .obj
CLEAR_SCENE = True     # Limpiar la escena antes de importar

def clear_default_scene():
    """Elimina los objetos por defecto de Blender"""
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete(use_global=False)
    
    # Limpiar también las mallas huérfanas
    for mesh in bpy.data.meshes:
        if mesh.users == 0:
            bpy.data.meshes.remove(mesh)

def import_obj_file(filepath, location=(0, 0, 0), scale=1.0):
    """
    Importa un archivo .obj y lo posiciona
    
    Args:
        filepath: Ruta al archivo .obj
        location: Tupla (x, y, z) para la posición
        scale: Factor de escala
    """
    if not os.path.exists(filepath):
        print(f"⚠️ Archivo no encontrado: {filepath}")
        return None
    
    # Importar el archivo OBJ
    bpy.ops.wm.obj_import(filepath=filepath)
    
    # Obtener el objeto recién importado
    obj = bpy.context.selected_objects[0]
    
    # Posicionar y escalar
    obj.location = location
    obj.scale = (scale, scale, scale)
    
    print(f"✅ Importado: {os.path.basename(filepath)}")
    return obj

def add_material(obj, color=(0.8, 0.5, 0.2, 1.0), name="Material"):
    """Añade un material básico al objeto"""
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    
    # Configurar el nodo de color base
    bsdf = mat.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = color
    
    # Asignar material al objeto
    if obj.data.materials:
        obj.data.materials[0] = mat
    else:
        obj.data.materials.append(mat)

def setup_lighting_and_camera():
    """Configura iluminación y cámara para la escena"""
    # Añadir luz
    bpy.ops.object.light_add(type='SUN', location=(5, 5, 10))
    sun = bpy.context.object
    sun.data.energy = 2.0
    
    # Añadir cámara
    bpy.ops.object.camera_add(location=(15, -15, 10))
    camera = bpy.context.object
    camera.rotation_euler = (1.1, 0, 0.785)  # Apuntar hacia el centro
    bpy.context.scene.camera = camera

def main():
    """Función principal"""
    print("🎨 Importando geometría procedural a Blender")
    print("=" * 50)
    
    # Limpiar escena si está configurado
    if CLEAR_SCENE:
        print("🧹 Limpiando escena...")
        clear_default_scene()
    
    # Obtener ruta del script
    script_dir = Path(__file__).parent
    output_path = script_dir / OUTPUT_DIR
    
    # Importar objetos con diferentes posiciones
    objects_to_import = [
        ("cube.obj", (-8, 0, 0), 1.0, (0.2, 0.5, 0.8, 1.0)),
        ("spiral.obj", (0, 0, 0), 0.5, (0.8, 0.2, 0.5, 1.0)),
        ("vase.obj", (8, 0, 0), 1.0, (0.5, 0.8, 0.2, 1.0)),
        ("terrain.obj", (0, -15, 0), 0.2, (0.3, 0.6, 0.3, 1.0)),
    ]
    
    for filename, location, scale, color in objects_to_import:
        filepath = str(output_path / filename)
        obj = import_obj_file(filepath, location, scale)
        if obj:
            add_material(obj, color, f"Mat_{filename[:-4]}")
    
    # Configurar iluminación y cámara
    print("\n💡 Configurando iluminación y cámara...")
    setup_lighting_and_camera()
    
    print("\n✨ ¡Importación completada!")
    print("Tip: Presiona '0' en el numpad para ver desde la cámara")

# Ejecutar si se corre como script
if __name__ == "__main__":
    main()
