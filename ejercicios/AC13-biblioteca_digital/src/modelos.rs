pub mod modelo {
    use crate::estados::datos_libro::{EstadoLibro, GenerosLibro};
    use crate::parse_to_u16;

    #[derive(Debug, PartialEq)]
    pub struct Libro {
        pub isbn: Isbn,
        pub titulo: String,
        autor: String,
        año: u16,
        genero: GenerosLibro,
        pub estado: EstadoLibro,
    }

    impl Libro {
        pub fn build_libro(
            isbn: Isbn,
            titulo: String,
            autor: String,
            año: u16,
            genero: GenerosLibro,
        ) -> Self {
            Self {
                isbn,
                titulo,
                autor,
                año,
                genero,
                estado: EstadoLibro::Disponible, // un libro se crea por defecto disponible
            }
        }

        pub fn mostrar_datos(&self) {
            println!(
                "{:?},
                    \n{} {} -> {}
                    \n {:?}",
                self.isbn, self.titulo, self.autor, self.año, self.genero
            );
        }
    }

    // imprimir la estructura y permitir que sea codigo de un hashmap
    #[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
    pub struct Isbn(u16, u16, u16, u16, u16);

    impl Isbn {
        pub fn build_isbn(
            prefijo: u16,
            grupo: u16,
            id_editor: u16,
            n_publicacion: u16,
            digito_control: u16,
        ) -> Self {
            Self(prefijo, grupo, id_editor, n_publicacion, digito_control)
        }

        pub fn parsear_isbn(input: &str) -> Option<Isbn> {
            // separ el input
            let partes: Vec<&str> = input.trim().split('-').collect();

            // comprobar que se recibieron 5
            if partes.len() != 5 {
                return None;
            }

            // parsear las partes a u16
            let p: Vec<u16> = partes.iter().map(|p| parse_to_u16(p)).collect();

            Some(Isbn::build_isbn(p[0], p[1], p[2], p[3], p[4]))
        }
    }

    #[derive(Debug)]
    pub struct Socio {
        pub id: u16,
        pub nombre: String,
        pub prestamos_activos: u16,
    }

    impl Socio {
        pub fn build_socio(id: u16, nombre: String) -> Self {
            Self {
                id,
                nombre,
                prestamos_activos: 0, // MAX 5, MIN 0
            }
        }

        pub fn mostrar_datos(&self) {
            println!(
                "{}: {}, Préstamos Activos -> {}",
                self.id, self.nombre, self.prestamos_activos
            );
        }

        // menos de 5 prestamos activos
        pub fn puede_pedir_prestamo(&self) -> bool {
            if self.prestamos_activos < 5 {
                true
            } else {
                false
            }
        }
    }
}
