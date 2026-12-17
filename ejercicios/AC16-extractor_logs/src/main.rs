use ErrorHandler::{FechaVacia, LineaVacia, MensajeVacio, PrefijoInvalido, PrefijoVacio};

#[derive(Debug)]
enum ErrorHandler {
    LineaVacia,
    PrefijoVacio,
    FechaVacia,
    MensajeVacio,
    PrefijoInvalido(String),
}

#[derive(Debug)]
struct LogEntry<'a> {
    nivel: &'a str,   // INFO - WARN - ERROR;
    fecha: &'a str,   // 2026-12-17
    mensaje: &'a str, // texto normal
}

fn parsear_log<'a>(linea: &'a str) -> Result<LogEntry<'a>, ErrorHandler> {
    if linea.is_empty() {
        return Err(LineaVacia);
    }

    // [INFO] 2026-12-17: Inicio del sistema
    // quitar [ y separar
    let sin_corchete = linea.strip_prefix('[').ok_or(PrefijoVacio)?;

    // (INFO) + (2026-12-17: Inicio del sistema)
    // quitar "] " y separar
    let (nivel, resto) = sin_corchete.split_once("] ").ok_or(PrefijoVacio)?;

    // (2026-12-17) + (Inicio del sistema)
    let (fecha, mensaje_bruto) = resto.split_once(": ").ok_or(MensajeVacio)?;

    let prefijo = nivel;
    let fecha = fecha.trim();
    let mensaje = mensaje_bruto.trim();

    // comprobar que no estan vacios
    if prefijo.is_empty() {
        return Err(PrefijoVacio);
    }
    if fecha.is_empty() {
        return Err(FechaVacia);
    }
    if mensaje.is_empty() {
        return Err(MensajeVacio);
    }

    // validar prefijo
    // si no coincide con -> error
    if !matches!(prefijo, "INFO" | "WARN" | "ERROR") {
        return Err(PrefijoInvalido(prefijo.to_string()));
    }

    // si todo va bien, crear y devolver
    Ok(LogEntry {
        nivel,
        fecha,
        mensaje,
    })
}

/* todo
 * revisar todas las logentry de entradas
 * quedarse con las que coinciden con nivel_buscado
 * extraer y devolver el mensaje de las entradas en un vector
 */
fn filtrar_por_nivel<'a, 'b>(entradas: &'b [LogEntry<'a>], nivel_buscado: &str) -> Vec<&'a str> {
    entradas
        .iter()
        .filter(|entr| entr.nivel == nivel_buscado)
        .map(|entr| entr.mensaje)
        .collect()
}

fn main() {
    println!("EXTRACTOR DE LOGS");

    // logs pedidos a la IA
    let raw_logs = String::from(
        [
            // Casos válidos (INFO, WARN, ERROR)
            "[INFO] 2026-12-17: Servidor iniciado correctamente",
            "[WARN] 2026-12-17: Latencia alta en la base de datos",
            "[ERROR] 2026-12-17: Fallo al conectar con el servicio",
            "[INFO] 2026-12-17:   Mensaje con espacios extra tras los dos puntos   ",
            // PrefijoVacio: falta '[', falta "] ", o el prefijo está vacío "[]"
            "INFO 2026-12-17: Sin corchete inicial",
            "[INFO 2026-12-17: Sin cierre de corchete",
            "[] 2026-12-17: Prefijo vacio",
            "",
            // PrefijoInvalido: hay prefijo, pero no es INFO, WARN ni ERROR
            "[DEBUG] 2026-12-17: Nivel no soportado",
            "[info] 2026-12-17: Minusculas no coinciden",
            "[FATAL] 2026-12-17: Otro nivel invalido",
            // MensajeVacio: falta ": " o el mensaje queda vacío tras trim()
            "[INFO] 2026-12-17 Sin separador de mensaje",
            "[INFO] 2026-12-17: ",
            "[INFO] 2026-12-17:    ",
            // FechaVacia: hay ": ", pero la fecha está vacía o solo tiene espacios
            "[INFO] : Mensaje sin fecha",
            "[INFO]    : Mensaje con fecha en blanco",
        ]
        .join("\n"),
    );

    println!("\nValidando formato de los logs...");
    let mut entradas = Vec::new();
    for linea in raw_logs.lines() {
        match parsear_log(linea.trim()) {
            Ok(res) => {
                println!("VALIDADO -> {:?}", res);
                entradas.push(res);
            }
            Err(LineaVacia) => println!("No has puesto ningun log"),
            Err(PrefijoVacio) => println!("El prefijo esta vacio"),
            Err(FechaVacia) => println!("La fecha esta vacia"),
            Err(MensajeVacio) => println!("No se encontro mensaje"),
            Err(PrefijoInvalido(prefijo_mal)) => {
                println!("El prefijo {} es invalido", prefijo_mal)
            }
        }
    }

    println!("\nFiltrando logs de error...");
    let errores = filtrar_por_nivel(&entradas, "ERROR");
    println!("{:?}", errores);

    println!("\nFiltrando logs de warning...");
    let warns = filtrar_por_nivel(&entradas, "WARN");
    println!("{:?}", warns);

    println!("\nFiltrando logs de info...");
    let infos = filtrar_por_nivel(&entradas, "INFO");
    println!("{:?}", infos);
}
