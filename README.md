# Generador Procedural de Geometría Rust → Blender

## 🎯 Descripción
Generador de geometría 3D procedural en Rust que exporta archivos `.obj` para importar en Blender.

## 🚀 Uso

### Generar todos los ejemplos
```bash
cargo run -- all
```

### Generar objetos individuales

**Cubo:**
```bash
cargo run -- cube --size 3.0 --output output/my_cube.obj
```

**Espiral 3D:**
```bash
cargo run -- spiral --turns 10 --points 100 --radius 3.0 --height 15.0
```

**Terreno procedural:**
```bash
cargo run -- terrain --width 100 --height 100 --scale 0.05 --amplitude 5.0 --seed 123
```

### Ver ayuda
```bash
cargo run -- --help
cargo run -- terrain --help  # Ayuda específica para terreno
```

## 📦 Importar en Blender

### Método 1: Manual
1. En Blender: `File > Import > Wavefront (.obj)`
2. Navega a `output/` y selecciona el archivo

### Método 2: Script automático
1. Abre Blender
2. Ve a `Scripting` workspace
3. Abre `import_blender.py`
4. Presiona `Alt+P` o haz clic en ▶️ Run Script

### Método 3: Línea de comandos
```bash
blender --python import_blender.py
```

## 🎨 Generadores Disponibles

| Generador | Descripción | Parámetros clave |
|-----------|-------------|------------------|
| **Cube** | Cubo simple | `size` |
| **Spiral** | Espiral 3D paramétrica | `turns`, `points`, `radius`, `height` |
| **Terrain** | Terreno con ruido Perlin | `width`, `height`, `scale`, `amplitude`, `seed` |
| **Vase** | Superficie de revolución | (Solo en modo `all`) |

## 📁 Estructura del Proyecto
```
procedural_geometry/
├── src/
│   └── main.rs          # Código principal
├── output/              # Archivos .obj generados
├── import_blender.py    # Script de importación para Blender
└── Cargo.toml
```

## 🔧 Dependencias
- `noise = "0.9"` - Generación de ruido Perlin
- `clap = "4.5"` - Interfaz de línea de comandos

## 💡 Ejemplos de Uso

### Terreno montañoso
```bash
cargo run -- terrain -w 150 -H 150 -s 0.03 -a 8.0 -S 999 -o output/mountains.obj
```

### Espiral densa
```bash
cargo run -- spiral -t 20 -p 200 -r 1.5 -H 25.0 -o output/dense_spiral.obj
```

### Cubo gigante
```bash
cargo run -- cube -s 10.0 -o output/giant_cube.obj
```

## 🎓 Conceptos Aprendidos
- ✅ Estructuras de datos para geometría 3D
- ✅ Exportación a formato `.obj`
- ✅ Generación procedural con funciones paramétricas
- ✅ Ruido Perlin para terrenos
- ✅ CLI con `clap`
- ✅ Integración Rust ↔ Blender
