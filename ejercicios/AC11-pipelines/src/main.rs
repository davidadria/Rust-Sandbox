#[derive(Debug)]
struct Producto {
    nombre: String,
    precio: f32,
    stock: u32,
}

impl Producto {
    fn build(nombre: &str, precio: f32, stock: u32) -> Self {
        Self {
            nombre: nombre.to_string(),
            precio,
            stock,
        }
    }
}

fn main() {
    println!("PIPELINES");

    let mut productos = vec![
        Producto::build("Producto", 10.5, 10),
        Producto::build("Otro", 15.23, 50),
        Producto::build("Kebab", 20.5, 123),
        Producto::build("Barcelona", 70.0, 8),
        Producto::build("No queda", 45.25, 0),
    ];

    println!("Vector Inicial");
    productos.iter().for_each(|f| println!("{:?}", f));

    let descuento = 0.15;

    for x in productos.iter_mut().filter(|value| value.stock > 0) {
        let restar = x.precio * descuento;
        x.precio -= restar;
    }

    let vector_productos: Vec<String> = productos
        .iter()
        .filter_map(|f| {
            if f.precio < 50.0 && f.stock > 0 {
                Some(f.nombre.clone())
            } else {
                None
            }
        })
        .collect();

    let resultado = vector_productos.iter().count();
    println!("\nProductos que cumplen los requisitos -> {:?}", resultado);

    /*
     * Version Optima para hacer las operaciones y contar los que cumplen
     *
    let cantidad_cumplida = productos
        .iter()
        .filter(|x| x.stock > 0) // filtrar por stock
        .map(|x| (x.nombre.clone(), x.precio * (1.0 - descuento))) // aplicar descuento y extraer nombre
        .filter(|(_, precio_desc)| *precio_desc < 50.0) // filtrar por precios que cumplen
        .count(); // contar
    */
}
