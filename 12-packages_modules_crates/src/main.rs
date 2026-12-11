/**
 * info: Cargo.toml
 * cargo new -> nuevo paquete
 * crate -> código ejecutable (binary) / codigo usado por programas (library)
 * module -> organizar y manejar fragmentos de codigo
 *
 * Normas:
 * Un paquete debe tener 1 modulo
 * Un paquete puede tener 0 o 1 library crate
 * Un paquete puede tener n binary crates
 *
 * Comando crear nuevo paquete con library crate
 * cargo new --lib nombre
 */
mod otros;

fn main() {
    otros::modulo_externo::hello_world();
}
