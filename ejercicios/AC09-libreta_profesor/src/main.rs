use rand::Rng;
use std::io::{self, Write};

/**
 * Objetivos.
 * Poner notas insertando alumno
 * Sacar nota y pos mas alta
 * Calcular media sin mayor y menor nota
 * Borrar notas pero no posicion
 * Actualizar nota
 * Mostrar Notas
 */

struct Alumno {
    id: u32,
    nombre: String,
    nota: f32,
}

impl Alumno {
    // datos al inciar para hacer pruebas
    fn insertar_alumnos_prueba(id: u32, nombre: &str) -> Self {
        let mut random = rand::thread_rng();

        let nota_larga: f32 = random.gen_range(0.0..=10.0);
        let nota = (nota_larga * 100.0).round() / 100.0; // 0.0 -> 10.0

        Self {
            id,
            nombre: nombre.trim().to_string(),
            nota,
        }
    }

    // mostrar datos del alumno
    fn mostrar_datos(&self) {
        println!("Alumno {}: -> {} - {}", self.id, self.nombre, self.nota);
    }

    // borrar nota es igualar a 0 en este ejercicio
    fn borrar_nota(&mut self) {
        self.nota = 0.0;
        println!("Nota reiniciada");
    }

    fn cambiar_nota(&mut self, nota: f32) {
        self.nota = nota;
        println!("Nota cambiada");
    }
}

struct Libreta {
    alumnos: Vec<Alumno>,
}

impl Libreta {
    // instanciar libreta con datos predefinidos
    fn instanciar_libreta(alumnos: Vec<Alumno>) -> Libreta {
        Libreta { alumnos }
    }

    // añadir un alumno a la libreta
    fn anadir_alumno(&mut self, alumno: Alumno) {
        self.alumnos.push(alumno);
    }

    // mostrar alumnos de la libreta
    fn mostrar_datos(&mut self) {
        for alumno in &self.alumnos {
            alumno.mostrar_datos();
        }
    }

    // obtener mayor nota
    fn obtener_mayor(&self) -> f32 {
        let lista = &self.alumnos;

        let mut max = 0.0;
        for alumno in lista {
            if &alumno.nota > &max {
                max = alumno.nota;
            }
        }

        max
    }

    // obtener menoro nota
    fn obtener_menor(&self) -> f32 {
        let lista = &self.alumnos;

        let mut min = 11.0; // como solo se puede insertar hasta 10, 11 es siempre mayor
        for alumno in lista {
            if &alumno.nota < &min {
                min = alumno.nota;
            }
        }

        min
    }

    // obtener media sin mayor ni menor nota
    fn media(&self) -> f32 {
        let lista = &self.alumnos;

        let mayor = self.obtener_mayor();
        let menor = self.obtener_menor();
        let mut acum = 0.0;

        for alumno in lista {
            if alumno.nota != mayor && alumno.nota != menor {
                acum += alumno.nota;
            }
        }

        let len_list = (lista.len() - 2) as f32; // esto convierte lo devuelto, usize a float

        acum = acum / len_list;

        acum.round()
    }
}

fn main() {
    // crear e instanciar Alumnos de prueba y Lirbeta
    let vector_alumnos = rellenar_alumnos_prueba();
    let mut libreta = Libreta::instanciar_libreta(vector_alumnos);
    // generador de ids para los alumnos
    let mut contador_id = 5;

    loop {
        println!("\nLIBRETA PROFESOR");

        print!(concat!(
            "\n1. Poner nota",
            "\n2. Obtener mayor nota",
            "\n3. Calcular media (sin mayor ni menor nota)",
            "\n4. Borrar nota manteniendo posicion",
            "\n5. Actualizar nota",
            "\n6. Mostrar Libreta",
            "\n0. Salir",
            "\nInserta tu opcion: ",
        ));

        // hacer que cargue el print sin salto de linea
        io::stdout().flush().unwrap();

        // leer entrada
        let mut entrada = String::new();
        io::stdin().read_line(&mut entrada).unwrap();

        // parsear la entrada del usuario y correccion de excepciones
        let input: u32 = match entrada.trim().parse() {
            Ok(value) => value,
            Err(e) => {
                println!("No es un numero, error: {}", e);
                continue;
            }
        };

        match input {
            0 => break,
            1 => poner_nota(&mut contador_id, &mut libreta),
            2 => nota_pos_alta(&libreta),
            3 => media(&libreta),
            4 => borrar_nota(&mut libreta),
            5 => actualizar_nota(&mut libreta),
            6 => mostrar_libreta(&mut libreta),
            _ => {
                println!("Opcion no valida");
            }
        }
    }

    println!("FIN");
}

fn poner_nota(contador_id: &mut u32, libreta: &mut Libreta) {
    println!("PONIENDO NOTA...");
    let my_id = generate_id(contador_id);

    print!("Inserta el nombre del nuevo alumno: ");
    io::stdout().flush().unwrap();

    let mut nombre_nuevo_alumno = String::new();
    io::stdin().read_line(&mut nombre_nuevo_alumno).unwrap();

    if nombre_nuevo_alumno.trim().is_empty() {
        println!("No puedes insertar un nombre vacio");
        return;
    }

    print!("Inserta la nota del nuevo alumno: ");
    io::stdout().flush().unwrap();

    let mut nota_nuevo_alumno = String::new();
    io::stdin().read_line(&mut nota_nuevo_alumno).unwrap();

    let nota_parseada: f32 = match nota_nuevo_alumno.trim().parse() {
        Ok(value) => value,
        Err(_e) => {
            println!("No has insertado una nota valida");
            return;
        }
    };

    if nota_parseada < 0.0 || nota_parseada > 10.0 {
        println!("Debes introducir una nota valida (0.0 a 10.0)");
        return;
    }

    libreta.anadir_alumno(Alumno {
        id: my_id,
        nombre: nombre_nuevo_alumno.trim().to_string(), // trim para que no pille el salto de linea
        nota: nota_parseada,
    });
}

fn nota_pos_alta(libreta: &Libreta) {
    println!("NOTA MAS ALTA...");

    let pos_alta = libreta.obtener_mayor();

    println!("{}", pos_alta);
}

fn media(libreta: &Libreta) {
    println!("MEDIA SIN MAYOR O MENOR NOTA...");

    let media = libreta.media();

    println!("{}", media);
}

// voy a suponer que una nota borrada = 0.0
fn borrar_nota(libreta: &mut Libreta) {
    println!("BORRANDO NOTA...");

    let lista = &mut libreta.alumnos;

    print!("Inserta el nombre del alumno que le vas a quitar la nota: ");
    io::stdout().flush().unwrap();

    let mut nombre_alumno = String::new();
    io::stdin().read_line(&mut nombre_alumno).unwrap();

    // limpiar el \n para que no pete
    let nombre = nombre_alumno.trim();

    if nombre.is_empty() {
        println!("Debes introducir un nombre");
        return;
    }

    let mut flag = false;
    for alumno in lista {
        if alumno.nombre == nombre {
            flag = true;
            alumno.borrar_nota();
        }
    }

    if flag {
        println!("Alumno encontrado");
    } else {
        println!("Alumno no encontrado");
    }
}

fn actualizar_nota(libreta: &mut Libreta) {
    println!("ACTUALIZANDO NOTA...");

    let lista = &mut libreta.alumnos;

    print!("Inserta el nombre del alumno que le vas a cambiar la nota: ");
    io::stdout().flush().unwrap();

    let mut nombre_alumno = String::new();
    io::stdin().read_line(&mut nombre_alumno).unwrap();

    // limpiar el \n para que no pete
    let nombre = nombre_alumno.trim();

    if nombre.is_empty() {
        println!("Debes introducir un nombre");
        return;
    }

    print!("Inserta la nota del nuevo alumno: ");
    io::stdout().flush().unwrap();

    let mut nota_alumno = String::new();
    io::stdin().read_line(&mut nota_alumno).unwrap();

    let nota_parseada: f32 = match nota_alumno.trim().parse() {
        Ok(value) => value,
        Err(_e) => {
            println!("No has insertado una nota valida");
            return;
        }
    };

    if nota_parseada < 0.0 || nota_parseada > 10.0 {
        println!("Debes introducir una nota valida (0.0 a 10.0)");
        return;
    }

    let mut flag = false;
    for alumno in lista {
        if alumno.nombre == nombre {
            flag = true;
            alumno.cambiar_nota(nota_parseada);
        }
    }

    if flag {
        println!("Alumno encontrado");
    } else {
        println!("Alumno no encontrado");
    }
}

fn mostrar_libreta(libreta: &mut Libreta) {
    println!("MOSTRANDO LIBRETA...");

    Libreta::mostrar_datos(libreta);
}

fn rellenar_alumnos_prueba() -> Vec<Alumno> {
    let alumno1 = Alumno::insertar_alumnos_prueba(1, "David");
    let alumno2 = Alumno::insertar_alumnos_prueba(2, "Adrian");
    let alumno3 = Alumno::insertar_alumnos_prueba(3, "Carlos");
    let alumno4 = Alumno::insertar_alumnos_prueba(4, "Felipe");

    let vec = vec![alumno1, alumno2, alumno3, alumno4];

    vec
}

// generar un id autoincrementado
fn generate_id(contador: &mut u32) -> u32 {
    let actual = *contador;
    *contador += 1; // * para hacer referencia a la memoria, si no no deja hacer +1
    actual
}
