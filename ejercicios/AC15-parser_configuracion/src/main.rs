use ErrorParser::{CantidadInvalida, FaltanCampos, NombreInvalido, PrecioInvalido};

#[derive(Debug)]
enum ErrorParser {
    FaltanCampos,
    NombreInvalido(String),
    PrecioInvalido,
    CantidadInvalida,
}

// devolver cantidad total o error
fn calcular_total(linea: &str) -> Result<u32, ErrorParser> {
    let l: Vec<&str> = linea.split(':').collect();

    // se recibe una cadena con 3 valores
    if l.len() != 3 {
        return Err(FaltanCampos);
    }

    // primer valor vacio
    if l[0].trim().is_empty() {
        return Err(NombreInvalido(linea.to_string()));
    }

    // precio >= 0, u32 son no negativos
    let Ok(precio) = l[1].trim().parse::<u32>() else {
        return Err(PrecioInvalido);
    };

    // cantidad >= 0, u32 son no negativos
    let Ok(cantidad) = l[2].trim().parse::<u32>() else {
        return Err(CantidadInvalida);
    };

    // todo gud, devuelve precio en centimos igualmente
    Ok(cantidad * precio)
}

fn main() {
    println!("PARSER CONFIGURACION");

    // formato a leer
    // titulo:precio_en_centimos_cantdad
    let entradas = ["Cuaderno:250:3", "Bolígrafo:120", ":100:2", "Lápiz:cien:4"];

    for entrada in entradas {
        match calcular_total(entrada) {
            Ok(total) => println!("'{}' -> Total: {}c", entrada, total),
            Err(FaltanCampos) => println!("'{}' -> Error: Deben haber 3 campos", entrada),
            Err(PrecioInvalido) => println!("'{}' -> Error: Precio invalido", entrada),
            Err(CantidadInvalida) => println!("'{}' -> Error: Cantidad invalida", entrada),
            Err(NombreInvalido(mensaje_error)) => {
                println!(
                    "'{}' -> Error: Nombre invalido '{}'",
                    entrada, mensaje_error
                )
            }
        }
    }
}
