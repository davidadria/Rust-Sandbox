// importar modulos
mod colecciones;
mod estados;
mod modelos;

// importar librerias
use std::io;

// ruta absoluta
use crate::colecciones::colecciones::Colecciones;
use crate::estados::acciones_usuario::AccionUsuario;

fn main() {
    println!("BIBLIOTECA DIGITAL");

    let mut colecciones = Colecciones::inicializar();
    colecciones.añadir_generos();

    loop {
        print!(concat!(
            "\n1. Añadir Libro",
            "\n2. Añadir Socio",
            "\n3. Prestar Libro",
            "\n4. Devolver Libro",
            "\n5. Reservar Libro",
            "\n6. Buscar Libro",
            "\n7. Mostrar Datos",
            "\n0. Salir",
        ));
        let valor = leer_entrada("\nIntroduce un valor: ");

        match AccionUsuario::from_input(valor.trim()) {
            Some(value) => {
                value.ejecutar(&mut colecciones);
                if value == AccionUsuario::Salir {
                    break;
                }
            }
            None => println!("Valor no valido"),
        }
    }

    println!("Fin del programa");
}

// funciones usadas en varios modulos

// funcion para leer entrada
pub fn leer_entrada(mensaje: &str) -> String {
    println!("{}", mensaje);
    let mut entrada = String::new();
    io::stdin().read_line(&mut entrada).expect("Error del menú");

    entrada.trim().to_string()
}

// lee y parsea la entrada del isbn
pub fn parse_to_u16(mensaje: &str) -> u16 {
    loop {
        let texto = leer_entrada(mensaje);
        match texto.trim().parse::<u16>() {
            Ok(n) => return n,
            Err(_) => println!("Introduce un número entero válido."),
        }
    }
}
