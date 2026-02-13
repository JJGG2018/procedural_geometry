use clap::{Parser, Subcommand};
use std::fs::File;
use std::io::Write;

#[derive(Parser)]
#[command(name = "Generador Procedural")]
#[command(about = "Genera geometría 3D procedural y exporta a .obj para Blender", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Genera un cubo simple
    Cube {
        /// Tamaño del cubo
        #[arg(short, long, default_value_t = 2.0)]
        size: f32,

        /// Archivo de salida
        #[arg(short, long, default_value = "output/cube.obj")]
        output: String,
    },

    /// Genera una espiral 3D
    Spiral {
        /// Número de vueltas
        #[arg(short, long, default_value_t = 5)]
        turns: u32,

        /// Puntos por vuelta
        #[arg(short, long, default_value_t = 50)]
        points: u32,

        /// Radio de la espiral
        #[arg(short, long, default_value_t = 2.0)]
        radius: f32,

        /// Altura total
        #[arg(short = 'H', long, default_value_t = 10.0)]
        height: f32,

        /// Archivo de salida
        #[arg(short, long, default_value = "output/spiral.obj")]
        output: String,
    },

    /// Genera un terreno procedural
    Terrain {
        /// Ancho del terreno
        #[arg(short, long, default_value_t = 50)]
        width: u32,

        /// Profundidad del terreno
        #[arg(short = 'H', long, default_value_t = 50)]
        height: u32,

        /// Escala del ruido (menor = más suave)
        #[arg(short, long, default_value_t = 0.1)]
        scale: f64,

        /// Amplitud (altura máxima)
        #[arg(short, long, default_value_t = 3.0)]
        amplitude: f32,

        /// Semilla para generación aleatoria
        #[arg(short = 'S', long, default_value_t = 42)]
        seed: u32,

        /// Archivo de salida
        #[arg(short, long, default_value = "output/terrain.obj")]
        output: String,
    },

    /// Genera todos los ejemplos
    All,
}

/// Representa un vértice en el espacio 3D
#[derive(Debug, Clone, Copy)]
struct Vertex {
    x: f32,
    y: f32,
    z: f32,
}

impl Vertex {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// Representa una cara (triángulo o polígono)
/// Los índices apuntan a vértices en el vector de la malla
#[derive(Debug, Clone)]
struct Face {
    vertices: Vec<usize>, // Índices de vértices (empiezan en 0 en Rust, en 1 en .obj)
}

impl Face {
    fn new(vertices: Vec<usize>) -> Self {
        Self { vertices }
    }
}

/// Representa una malla 3D completa
#[derive(Debug)]
struct Mesh {
    vertices: Vec<Vertex>,
    faces: Vec<Face>,
}

impl Mesh {
    fn new() -> Self {
        Self {
            vertices: Vec::new(),
            faces: Vec::new(),
        }
    }

    /// Añade un vértice y devuelve su índice
    fn add_vertex(&mut self, vertex: Vertex) -> usize {
        self.vertices.push(vertex);
        self.vertices.len() - 1
    }

    /// Añade una cara
    fn add_face(&mut self, face: Face) {
        self.faces.push(face);
    }

    /// Exporta la malla a formato .obj
    fn export_to_obj(&self, filename: &str) -> std::io::Result<()> {
        let mut file = File::create(filename)?;

        // Escribir encabezado
        writeln!(file, "# Generado por Procedural Geometry Generator")?;
        writeln!(file, "# Vertices: {}", self.vertices.len())?;
        writeln!(file, "# Faces: {}", self.faces.len())?;
        writeln!(file)?;

        // Escribir vértices
        for vertex in &self.vertices {
            writeln!(file, "v {} {} {}", vertex.x, vertex.y, vertex.z)?;
        }

        writeln!(file)?;

        // Escribir caras (OBJ usa índices empezando en 1)
        for face in &self.faces {
            write!(file, "f")?;
            for &vertex_idx in &face.vertices {
                write!(file, " {}", vertex_idx + 1)?; // +1 porque OBJ empieza en 1
            }
            writeln!(file)?;
        }

        println!("✅ Archivo exportado: {}", filename);
        println!(
            "   📊 {} vértices, {} caras",
            self.vertices.len(),
            self.faces.len()
        );

        Ok(())
    }
}

/// Genera un cubo simple para probar
fn generate_cube(size: f32) -> Mesh {
    let mut mesh = Mesh::new();
    let s = size / 2.0;

    // 8 vértices del cubo
    let v0 = mesh.add_vertex(Vertex::new(-s, -s, -s));
    let v1 = mesh.add_vertex(Vertex::new(s, -s, -s));
    let v2 = mesh.add_vertex(Vertex::new(s, s, -s));
    let v3 = mesh.add_vertex(Vertex::new(-s, s, -s));
    let v4 = mesh.add_vertex(Vertex::new(-s, -s, s));
    let v5 = mesh.add_vertex(Vertex::new(s, -s, s));
    let v6 = mesh.add_vertex(Vertex::new(s, s, s));
    let v7 = mesh.add_vertex(Vertex::new(-s, s, s));

    // 12 triángulos (2 por cada cara del cubo)
    // Cara frontal
    mesh.add_face(Face::new(vec![v0, v1, v2]));
    mesh.add_face(Face::new(vec![v0, v2, v3]));
    // Cara trasera
    mesh.add_face(Face::new(vec![v5, v4, v7]));
    mesh.add_face(Face::new(vec![v5, v7, v6]));
    // Cara izquierda
    mesh.add_face(Face::new(vec![v4, v0, v3]));
    mesh.add_face(Face::new(vec![v4, v3, v7]));
    // Cara derecha
    mesh.add_face(Face::new(vec![v1, v5, v6]));
    mesh.add_face(Face::new(vec![v1, v6, v2]));
    // Cara superior
    mesh.add_face(Face::new(vec![v3, v2, v6]));
    mesh.add_face(Face::new(vec![v3, v6, v7]));
    // Cara inferior
    mesh.add_face(Face::new(vec![v4, v5, v1]));
    mesh.add_face(Face::new(vec![v4, v1, v0]));

    mesh
}

/// Genera una espiral 3D paramétrica
///
/// # Parámetros
/// - `turns`: Número de vueltas completas de la espiral
/// - `points_per_turn`: Puntos por cada vuelta (mayor = más suave)
/// - `radius`: Radio de la espiral
/// - `height`: Altura total de la espiral
fn generate_spiral(turns: u32, points_per_turn: u32, radius: f32, height: f32) -> Mesh {
    let mut mesh = Mesh::new();
    let total_points = turns * points_per_turn;

    println!(
        "   🌀 Parámetros: {} vueltas, {} puntos/vuelta",
        turns, points_per_turn
    );

    // Generar puntos de la espiral usando ecuaciones paramétricas
    let mut indices = Vec::new();
    for i in 0..total_points {
        let t = i as f32 / points_per_turn as f32; // Parámetro de 0 a turns
        let angle = t * 2.0 * std::f32::consts::PI; // Ángulo en radianes

        let x = radius * angle.cos();
        let z = radius * angle.sin();
        let y = (t / turns as f32) * height; // Altura proporcional

        let idx = mesh.add_vertex(Vertex::new(x, y, z));
        indices.push(idx);
    }

    // Conectar los puntos con líneas (caras de 2 vértices)
    // En Blender se verán como edges
    for i in 0..indices.len() - 1 {
        mesh.add_face(Face::new(vec![indices[i], indices[i + 1]]));
    }

    mesh
}

/// Genera una superficie de revolución a partir de una curva 2D
///
/// # Parámetros
/// - `profile_points`: Puntos que definen el perfil (curva 2D en el plano YZ)
/// - `segments`: Número de segmentos alrededor del eje Y
fn generate_surface_of_revolution(profile_points: &[(f32, f32)], segments: u32) -> Mesh {
    let mut mesh = Mesh::new();
    let mut vertex_grid = Vec::new();

    println!("   🔄 Generando superficie con {} segmentos", segments);

    // Para cada punto del perfil
    for &(r, y) in profile_points {
        let mut ring = Vec::new();

        // Rotar alrededor del eje Y
        for i in 0..=segments {
            let angle = (i as f32 / segments as f32) * 2.0 * std::f32::consts::PI;
            let x = r * angle.cos();
            let z = r * angle.sin();

            let idx = mesh.add_vertex(Vertex::new(x, y, z));
            ring.push(idx);
        }

        vertex_grid.push(ring);
    }

    // Crear caras conectando los anillos
    for i in 0..vertex_grid.len() - 1 {
        for j in 0..segments as usize {
            let v0 = vertex_grid[i][j];
            let v1 = vertex_grid[i][j + 1];
            let v2 = vertex_grid[i + 1][j + 1];
            let v3 = vertex_grid[i + 1][j];

            // Dos triángulos por quad
            mesh.add_face(Face::new(vec![v0, v1, v2]));
            mesh.add_face(Face::new(vec![v0, v2, v3]));
        }
    }

    mesh
}

/// Genera un terreno procedural usando ruido Perlin
///
/// # Parámetros
/// - `width`: Ancho del terreno (número de vértices en X)
/// - `height`: Profundidad del terreno (número de vértices en Z)
/// - `scale`: Escala del ruido (valores más pequeños = terreno más suave)
/// - `amplitude`: Altura máxima del terreno
/// - `seed`: Semilla para generar diferentes terrenos
fn generate_terrain(width: u32, height: u32, scale: f64, amplitude: f32, seed: u32) -> Mesh {
    use noise::{NoiseFn, Perlin};

    let mut mesh = Mesh::new();
    let perlin = Perlin::new(seed);

    println!(
        "   🏔️ Dimensiones: {}x{}, escala: {:.2}, amplitud: {:.1}",
        width, height, scale, amplitude
    );

    // Crear grid de vértices
    let mut vertex_grid = Vec::new();
    for z in 0..height {
        let mut row = Vec::new();
        for x in 0..width {
            // Normalizar coordenadas para el ruido Perlin
            let nx = (x as f64) * scale;
            let nz = (z as f64) * scale;

            // Obtener valor de ruido Perlin (rango -1 a 1)
            let noise_value = perlin.get([nx, nz]);

            // Convertir a altura del terreno
            let y = (noise_value as f32) * amplitude;

            let idx = mesh.add_vertex(Vertex::new(x as f32, y, z as f32));
            row.push(idx);
        }
        vertex_grid.push(row);
    }

    // Crear caras conectando los vértices
    for z in 0..height - 1 {
        for x in 0..width - 1 {
            let v0 = vertex_grid[z as usize][x as usize];
            let v1 = vertex_grid[z as usize][(x + 1) as usize];
            let v2 = vertex_grid[(z + 1) as usize][(x + 1) as usize];
            let v3 = vertex_grid[(z + 1) as usize][x as usize];

            // Dos triángulos por quad
            mesh.add_face(Face::new(vec![v0, v1, v2]));
            mesh.add_face(Face::new(vec![v0, v2, v3]));
        }
    }

    mesh
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Cube { size, output } => {
            println!("📦 Generando cubo (tamaño: {})...", size);
            let cube = generate_cube(size);
            match cube.export_to_obj(&output) {
                Ok(_) => println!("✨ ¡Listo! Importa '{}' en Blender", output),
                Err(e) => eprintln!("❌ Error: {}", e),
            }
        }

        Commands::Spiral {
            turns,
            points,
            radius,
            height,
            output,
        } => {
            println!("🌀 Generando espiral 3D...");
            let spiral = generate_spiral(turns, points, radius, height);
            match spiral.export_to_obj(&output) {
                Ok(_) => println!("✨ ¡Listo! Importa '{}' en Blender", output),
                Err(e) => eprintln!("❌ Error: {}", e),
            }
        }

        Commands::Terrain {
            width,
            height,
            scale,
            amplitude,
            seed,
            output,
        } => {
            println!("🏔️ Generando terreno procedural...");
            let terrain = generate_terrain(width, height, scale, amplitude, seed);
            match terrain.export_to_obj(&output) {
                Ok(_) => println!("✨ ¡Listo! Importa '{}' en Blender", output),
                Err(e) => eprintln!("❌ Error: {}", e),
            }
        }

        Commands::All => {
            println!("🎨 Generador Procedural de Geometría");
            println!("=====================================\n");

            println!("📦 Generando cubo...");
            let cube = generate_cube(2.0);
            match cube.export_to_obj("output/cube.obj") {
                Ok(_) => {}
                Err(e) => eprintln!("❌ Error: {}", e),
            }

            println!("\n🌀 Generando espiral 3D...");
            let spiral = generate_spiral(5, 50, 2.0, 10.0);
            match spiral.export_to_obj("output/spiral.obj") {
                Ok(_) => {}
                Err(e) => eprintln!("❌ Error: {}", e),
            }

            println!("\n🏺 Generando jarrón...");
            let vase_profile = vec![(0.5, 0.0), (1.0, 1.0), (0.8, 2.0), (1.2, 3.0), (1.0, 3.5)];
            let vase = generate_surface_of_revolution(&vase_profile, 32);
            match vase.export_to_obj("output/vase.obj") {
                Ok(_) => {}
                Err(e) => eprintln!("❌ Error: {}", e),
            }

            println!("\n🏔️ Generando terreno procedural...");
            let terrain = generate_terrain(50, 50, 0.1, 3.0, 42);
            match terrain.export_to_obj("output/terrain.obj") {
                Ok(_) => {}
                Err(e) => eprintln!("❌ Error: {}", e),
            }

            println!("\n✨ ¡Todo listo! Importa los archivos .obj en Blender:");
            println!("   📁 output/cube.obj");
            println!("   📁 output/spiral.obj");
            println!("   📁 output/vase.obj");
            println!("   📁 output/terrain.obj");
        }
    }
}
