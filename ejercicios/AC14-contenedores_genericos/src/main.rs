mod formas;

use crate::formas::formas::{circ::Circulo, rect::Rectangulo, text::Texto};

// trait personalizado
pub trait Medible {
    fn medida(&self) -> f64;
}

#[derive(Clone, Debug)]
enum Elemento {
    Rectangulo(Rectangulo),
    Circulo(Circulo),
    Texto(Texto),
}

impl Medible for Elemento {
    fn medida(&self) -> f64 {
        match self {
            Elemento::Rectangulo(r) => r.medida(),
            Elemento::Circulo(c) => c.medida(),
            Elemento::Texto(t) => t.medida(),
        }
    }
}

// implementar funcion para cuando lo que se le pase
// tenga el trait Medible
// None si el slice esta vacio
fn mayor<T: Medible>(items: &[T]) -> Option<&T> {
    if items.is_empty() {
        return None;
    }

    // trait concreto para comparar
    let mayor = items.iter().max_by(|a, b| {
        let lon_a = a.medida();
        let lon_b = b.medida();
        lon_a.partial_cmp(&lon_b).unwrap()
    });

    // devolver numero mayor entre las areas
    mayor
}

struct Contenedor<T> {
    items: Vec<T>,
}

impl<T: Medible + Clone> Contenedor<T> {
    // crear contenedor
    fn nuevo() -> Self {
        Self { items: Vec::new() }
    }

    // añadir elementos al contenedor y tomar ownership
    // deliberadamente investigar mas adelante como no hacerlo
    fn agregar(&mut self, item: T) {
        self.items.push(item);
    }

    fn total(&self) -> f64 {
        let mut acum = 0.0;

        for v in self.items.iter() {
            acum += v.medida();
        }

        acum
    }

    // filtrar elementos usando clousures
    fn filtrar<F>(&self, pred: F) -> Vec<T>
    where
        F: Fn(&T) -> bool, // indice que F espera un parametro &T y devuelve bool
    {
        self.items
            .iter()
            .filter(|item| pred(item)) // filtrar por valores que se le pasen
            // pred evalua una condicion -> bool por clousure definido
            .cloned()
            .collect()
    }
}

fn main() {
    println!("CONTENEDORES GENERICOS");

    let rectangulo = Rectangulo::build(10.0, 5.0);
    let circulo = Circulo::build(5.5);
    let texto = Texto::build("Hola");

    println!("\nAREAS -> ");
    println!("{}", rectangulo.medida());
    println!("{}", circulo.medida());
    println!("{}", texto.medida());

    let mut contenedor = Contenedor::nuevo();
    contenedor.agregar(Elemento::Rectangulo(rectangulo));
    contenedor.agregar(Elemento::Circulo(circulo));
    contenedor.agregar(Elemento::Texto(texto));

    println!("\nTOTAL -> ");
    println!("{}", contenedor.total());

    // voy a filtrar elementos mayores 45 por ej
    // uso de clousures por practicar
    let mayores = contenedor.filtrar(|item| item.medida() > 45.0);
    println!("\nMAYORES DE 45");
    mayores
        .iter()
        .for_each(|v| println!("{:?}, medida -> {}", v, v.medida()));

    // mostrar mayor
    match mayor(&mayores) {
        Some(max_elem) => println!("\nMAYOR: {:?}, medida -> {}", max_elem, max_elem.medida()),
        None => println!("\nNo hay elementos mayores sorprendentemenete"),
    }
}
