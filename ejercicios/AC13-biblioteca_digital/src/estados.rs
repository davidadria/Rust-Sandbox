// posibles generos de libro
pub mod datos_libro {
    use strum::EnumIter;

    // EnumIter es gracias a una dependencia externa
    // strum = { version = "0.26", features = ["derive"] }
    #[derive(Debug, Eq, Hash, PartialEq, EnumIter)]
    pub enum GenerosLibro {
        Accion,
        Romance,
        Aventura,
        Terror,
    }

    // implementar un matcher al enum
    impl GenerosLibro {
        pub fn from_menu_input(input: &str) -> Option<Self> {
            match input.trim() {
                "1" => Some(Self::Accion),
                "2" => Some(Self::Romance),
                "3" => Some(Self::Aventura),
                "4" => Some(Self::Terror),
                _ => None,
            }
        }
    }

    #[derive(Debug, PartialEq)]
    pub enum EstadoLibro {
        Disponible,
        Prestado { socio_id: u16, hasta: u32 }, // fecha limite devolucion, 100 hasta 0 por ejemplo
        Reservado,
    }
}

pub mod acciones_usuario {
    use crate::colecciones::colecciones::Colecciones;
    use crate::estados::datos_libro::GenerosLibro;
    use crate::leer_entrada;
    use crate::modelos::modelo::{Isbn, Libro, Socio};
    use crate::parse_to_u16;

    // hace que se pueda comparar directamente con ==
    #[derive(PartialEq)]
    pub enum AccionUsuario {
        AñadirLibro,
        AñadirSocio,
        Prestar,
        Devolver,
        Reservar,
        Buscar,
        MostrarDatos,
        Salir,
    }

    impl AccionUsuario {
        // convertir input del usuario en option
        pub fn from_input(input: &str) -> Option<Self> {
            match input {
                "0" => Some(Self::Salir),
                "1" => Some(Self::AñadirLibro),
                "2" => Some(Self::AñadirSocio),
                "3" => Some(Self::Prestar),
                "4" => Some(Self::Devolver),
                "5" => Some(Self::Reservar),
                "6" => Some(Self::Buscar),
                "7" => Some(Self::MostrarDatos),
                _ => None, // se controla en main
            }
        }

        // definir comportamiento
        pub fn ejecutar(&self, colecciones: &mut Colecciones) {
            match self {
                Self::Salir => {
                    println!("\nEjecutando salida...");
                }

                Self::AñadirLibro => {
                    println!("\nEjecutando añadir libro...");

                    // crear isbn
                    println!("\n\nISBN");
                    let prefijo = parse_to_u16("Introduce el prefijo del isbn");
                    let grupo = parse_to_u16("Introduce el grupo del isbn");
                    let id_editor = parse_to_u16("Introduce el id_editor del isbn");
                    let n_publicacion = parse_to_u16("Introduce el n_publicacion del isbn");
                    let digito_control = parse_to_u16("Introduce el digito_control del isbn");

                    let isbn =
                        Isbn::build_isbn(prefijo, grupo, id_editor, n_publicacion, digito_control);

                    // crear libro
                    println!("\nLibro...");
                    let titulo = leer_entrada("Introduce el titulo del libro");
                    let autor = leer_entrada("Introduce el autor del libro");
                    let año = parse_to_u16("Introduce el año del libro");

                    print!(concat!(
                        "\n1. Accion",
                        "\n2. Romance",
                        "\n3. Aventura",
                        "\n4. Terror",
                    ));

                    // insertar genero con enum
                    let genero = loop {
                        let entrada = leer_entrada("\nIntroduce un valor: ");
                        match GenerosLibro::from_menu_input(&entrada) {
                            Some(v) => break v,
                            None => println!("Opción no válida (1 - 4)"),
                        }
                    };

                    let libro: Libro = Libro::build_libro(isbn, titulo, autor, año, genero);

                    // añadir libro a la coleccion
                    colecciones.añadir_libro(libro, isbn);
                }

                Self::AñadirSocio => {
                    println!("\nEjecutando añadir socio...");

                    // crear socio
                    println!("\nSocio...");
                    let id = parse_to_u16("Introduce el id del socio");
                    let nombre = leer_entrada("Introduce el nombre del socio");

                    let socio: Socio = Socio::build_socio(id, nombre);

                    // añadir socio
                    colecciones.añadir_socio(socio);
                }

                // crear funciones seleccionar libro y seleccionar socio
                // para no crear mas campos pero no tener que poner muchos datos de nuevo
                Self::Prestar => {
                    println!("\nEjecutando prestar...");

                    // mostrar socios activos
                    colecciones.mostrar_socios();

                    // elegir socio
                    let input = leer_entrada("Inserta tu socio: ");
                    let input_parseado = parse_to_u16(&input);

                    // mostrar isbns
                    colecciones.mostrar_isbn_activos();

                    // elegir isbn
                    let input = leer_entrada("Inserta tu ISBN completo usando el separador '-': ");
                    let isbn = Isbn::parsear_isbn(&input);

                    // la pequeña validacion del socio se hace en la funcion
                    colecciones.prestar(input_parseado, isbn);
                }

                Self::Devolver => {
                    println!("\nEjecutando devolver...");

                    // mostrar socios activos
                    colecciones.mostrar_socios();

                    // elegir socio
                    let input = leer_entrada("Inserta tu socio: ");
                    let input_parseado = parse_to_u16(&input);

                    // mostrar isbns
                    colecciones.mostrar_isbn_activos();

                    // elegir isbn
                    let input = leer_entrada("Inserta tu ISBN completo usando el separador '-': ");
                    let isbn = Isbn::parsear_isbn(&input);

                    colecciones.devolver(input_parseado, isbn);
                }

                Self::Reservar => {
                    println!("\nEjecutando reservar...");

                    // mostrar isbns
                    colecciones.mostrar_isbn_activos();

                    // elegir isbn
                    let input = leer_entrada("Inserta tu ISBN completo usando el separador '-': ");
                    let isbn = Isbn::parsear_isbn(&input);

                    colecciones.reservar(isbn);
                }

                Self::Buscar => {
                    println!("\nEjecutando buscar...");

                    // mostrar isbns
                    colecciones.mostrar_isbn_activos();

                    // elegir isbn
                    let input = leer_entrada("Inserta tu ISBN completo usando el separador '-': ");
                    let isbn = Isbn::parsear_isbn(&input);

                    colecciones.buscar(isbn);
                }

                Self::MostrarDatos => {
                    println!("\nMostrando datos...");
                    colecciones.mostrar_datos();
                }
            }
        }
    }
}
