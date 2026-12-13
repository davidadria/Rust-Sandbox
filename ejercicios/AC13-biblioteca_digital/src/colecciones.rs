// estructuras de datos
pub mod colecciones {
    use strum::IntoEnumIterator;

    use crate::{
        estados::datos_libro::{
            EstadoLibro::{self, Disponible},
            GenerosLibro,
        },
        modelos::modelo::{Isbn, Libro, Socio},
    };
    use std::collections::{HashMap, HashSet};

    pub struct Colecciones {
        socios: Vec<Socio>,
        libros: HashMap<Isbn, Libro>,
        generos: HashSet<GenerosLibro>,
    }

    impl Colecciones {
        pub fn inicializar() -> Self {
            Self {
                socios: Vec::new(),
                libros: HashMap::new(),
                generos: HashSet::new(),
            }
        }

        pub fn mostrar_datos(&self) {
            self.mostrar_socios();
            self.mostrar_libros();
            self.mostrar_generos();
        }

        pub fn mostrar_socios(&self) {
            println!("\nSOCIOS...");
            for socio in self.socios.iter() {
                socio.mostrar_datos();
            }
        }

        pub fn mostrar_libros(&self) {
            println!("\nLibros...");
            for libro in self.libros.values() {
                libro.mostrar_datos();
            }
        }

        pub fn mostrar_generos(&self) {
            println!("\nGeneros de Libros...");
            self.generos.iter().for_each(|v| println!("{:?}", v));
        }

        pub fn mostrar_isbn_activos(&self) {
            println!("ISBNs activos...");
            self.libros.values().for_each(|v| println!("{:?}", v.isbn));
        }

        // agregar libro al hashmap, tomar ownership deliberadamente
        pub fn añadir_libro(&mut self, libro: Libro, isbn: Isbn) {
            self.libros.insert(isbn, libro);
        }

        // agregar socio al vector, tomar ownership deliberadamente
        pub fn añadir_socio(&mut self, socio: Socio) {
            self.socios.push(socio);
        }

        // agregar generos predefinidos al hashset
        pub fn añadir_generos(&mut self) {
            for genero in GenerosLibro::iter() {
                self.generos.insert(genero);
            }
        }

        pub fn prestar(&mut self, id: u16, isbn: Option<Isbn>) {
            // pequeña correccion de erores si el usuario pone un id no existente
            let Some(socio) = self.socios.iter_mut().find(|f| f.id == id) else {
                println!("Socio con id {} no encontrado", id);
                return;
            };

            // el socio debe poder pedir prestamos
            if !socio.puede_pedir_prestamo() {
                println!("No puedes pedir más libros prestados");
                return;
            }

            let Some(isbn) = isbn else {
                println!("ISBN no valido");
                return;
            };

            // buscar y encontrar libro pedido
            // nota: probar a hacer match enum
            let libro_encontrado;
            match self.libros.get_mut(&isbn) {
                Some(value) => {
                    println!("Libro encontrado");
                    libro_encontrado = value;

                    // el libro debe estar disponible
                    if libro_encontrado.estado != Disponible {
                        println!("Libro no disponible (prestado o reservado)");
                        return;
                    }

                    // cambiar estado del libro
                    libro_encontrado.estado = EstadoLibro::Prestado {
                        socio_id: socio.id,
                        hasta: 100, // 100 dias para devolverlo
                    };

                    // aumentar prestamos del socio
                    socio.prestamos_activos += 1;

                    // mostrar numero de prestamos del socio
                    println!(
                        "Libro prestado, el socio {} tiene {} libros prestados ahora",
                        socio.id, socio.prestamos_activos
                    );
                }
                None => {
                    println!("Libro no encontrado");
                }
            }
        }

        // devolver libro prestado de un socio
        pub fn devolver(&mut self, id: u16, isbn: Option<Isbn>) {
            // comprobar que el socio existe
            let Some(socio) = self.socios.iter_mut().find(|f| f.id == id) else {
                println!("Socio con id {} no encontrado", id);
                return;
            };

            // lo mismo con el isbn
            let Some(isbn) = isbn else {
                println!("ISBN no valido");
                return;
            };

            if socio.prestamos_activos == 0 {
                println!("El libro no se encontró");
                return;
            }

            let libro_encontrado: &mut Libro;
            match self.libros.get_mut(&isbn) {
                Some(value) => {
                    println!("Libro encontrado");
                    libro_encontrado = value;

                    // comprobar que esta prestado y que el libro pertenece al socio
                    match libro_encontrado.estado {
                        EstadoLibro::Prestado { socio_id, .. } => {
                            if socio_id != socio.id {
                                println!("Este libro es de otro socio");
                                return;
                            }
                        }
                        _ => {
                            println!("Libro no prestado");
                            return;
                        }
                    }

                    // cambiar estado
                    libro_encontrado.estado = EstadoLibro::Disponible;

                    // restar prestamos del socio
                    socio.prestamos_activos -= 1;

                    // mostrar numero de prestamos del socio
                    println!(
                        "Libro devuelto, el socio {} tiene {} libros prestados ahora",
                        socio.id, socio.prestamos_activos
                    );
                }
                None => {
                    println!("Libro no encontrado");
                }
            }
        }

        // reservar libro mediante Isbn
        pub fn reservar(&mut self, isbn: Option<Isbn>) {
            let libro_encontrado;

            // comprobar isbn
            let Some(isbn) = isbn else {
                println!("ISBN no valido");
                return;
            };

            // buscar libro y cambiar estado a reservado
            match self.libros.get_mut(&isbn) {
                Some(value) => {
                    println!("Libro encontrado");
                    libro_encontrado = value;

                    if libro_encontrado.estado != EstadoLibro::Disponible {
                        println!("El libro no está disponible");
                        return;
                    }

                    libro_encontrado.estado = EstadoLibro::Reservado;

                    println!("El libro {} ha sido reservado", libro_encontrado.titulo);
                }
                None => {
                    println!("Libro no encontrado");
                }
            }
        }

        // buscar libro, muestra el titulo del libro que encuentre
        pub fn buscar(&self, isbn: Option<Isbn>) {
            // comprobar isbn
            let Some(isbn) = isbn else {
                println!("ISBN no valido");
                return;
            };

            match self.libros.get(&isbn) {
                Some(value) => {
                    println!("Libro encontrado -> {}", value.titulo);
                }
                None => {
                    println!("Libro no encontrado");
                }
            }
        }
    }
}
