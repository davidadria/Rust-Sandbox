/** Reglas Universales
 * 1. Se asigna un parametro de lifetime a cada parametro que sea una referencia
 * 2. Si hay un parametro de input de lifetime, se asigna a todos los parametros de output
 * 3. Si hay multiples parametros de input pero uno es &self o &mut self,
 * se asigna el lifetime de self al resto de parametros de output
 */

// &i32        // referencia
// &'a i32     // referencia con lifetime explicito
// &'a mut i32 // referencia mutable con lifetime explicito

// lifetimes en structs
struct ImportantExcerpt<'a> {
    part: &'a str,
}

// lifetimes en definiciones de metodos
impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
}

// todo junto
use std::fmt::Display;

fn largo_completo<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("Aviso {ann}");
    if x.len() > y.len() { x } else { y }
}

fn main() {
    /* Ejemplo Simple Mal
    let string1 = String::from("abcd");
    let string2 = "xyz";

    let result = longest(string1.as_str(), string2);
    println!("The longest string is {result}");
    */
    let string1 = String::from("long string is long");

    {
        let string2 = String::from("xyz");
        // se le pasan 2 variables con distintos lifetimes, pero devuelve un valor con el mas corto
        let result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is {result}");
    } // string2 vive hasta aqui
    // esto no funcionaria
    // println!("The longest string is {result}");

    // lifetime static, vive durante la ejecucion de todo el programa
    let s: &'static str = "I have a static lifetime.";
} // string1 vive hasta aqui

fn _ejemplo_simple_mal() {
    let r;
    {
        let x = 5;
        r = &x; // error, r vive mas que X
    }
    println!("{}", r); // pero se intenta ver el valor
}

// al no especificar el lifetime, no compila
fn _longest_mal(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}

// esto si compila porque la referencia a ambos parametros es valida
// devuelve el lifetime mas pequeño de los que se le pasan
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
