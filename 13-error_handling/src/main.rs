use std::{
    fs::File,
    io::{self, ErrorKind},
    panic,
};

/*
 * Se puede hacer que el sistema no limpìe todo el archivo al paniquear desde
 * Cargo.toml
 * [profile.release]
 * panic = 'abort'
 */
fn main() {
    // errores con los que queremos que el programa termine por completo
    // inrrecuperable();

    // errores que no detienen el programa, solo avisan
    recuperable();
}

fn inrrecuperable() {
    // terminar el programa y limpiar la pila de ejecucion
    // panic!("Mensaje de error");
    let v = vec![1, 2, 3];

    // provoca un panic
    v[99];

    // ver pila al ejecutar (backtrace)
    // export RUST_BACKTRACE=1; cargo run
}

fn recuperable() {
    // los errores se capturan normalmente con
    // nota: ya esta definido
    enum _Result<T, E> {
        Ok(T),
        Err(E),
    }

    // ::open() devuelve un Result, ahora mismo falla seguro
    let fichero1 = File::open("hello.txt");
    let fichero2 = File::open("hello.txt");

    let _resultado = match &fichero1 {
        Ok(file) => file,
        Err(error) => panic!("Problema abriendo el fichero: {error:?}"),
    };

    let _resultado_concreto_verboso = match fichero2 {
        Ok(file) => file, // todo bien
        Err(error) => match error.kind() {
            // buscar errores, en este caso fichero no encontrado
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc, // devuelve el contenido del fichero
                Err(e) => panic!("Problema creando el fichero {e:?}"), // error al crear el fichero
            },
            // resto de errores
            _ => {
                panic!("Problema abriendo el fichero {error:?}");
            }
        },
    };

    // lo mismo que arriba pero sin tanto match
    // lo intenta abrir y si falla pasa y gestiona el error
    let _resultado_concreto_simple = File::open("hello.txt").unwrap_or_else(|error| {
        // manejar si no lo encuentra
        if error.kind() == ErrorKind::NotFound {
            // lo intenta crear y gestiona un error ahi
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("Problema creando el fichero {error:?}");
            })
        } else {
            // mas problemas
            panic!("Problema abriendo el fichero {error:?}");
        }
    });

    let fichero_esperado_unwrap = File::open("hola.txt").expect("No se encontroo hola.txt");
    let fichero_esperado_expect = File::open("hola.txt").unwrap();

    // TODO propagacion de errores
}

// propagar error al padre, funcion que ha llamado a esta
// devuelve String si todo va bien o Error si falla algo
// NOTA: '?' funciona tambien con Option<T>
fn propagar_error() -> Result<String, io::Error> {
    // intentar abrir fichero
    File::open("hello.txt")?.read_to_string(&mut username)?; // operador de propagacion '?'
    // string que recibira un valor
    let mut username = String::new();
    // metodo inventado
    Ok(username) // si todo fuera bien lo manda

    // oneliner proporcionado por Rust para leer documentos de texto
    // std::fs::read_to_string("hello.txt")
}
