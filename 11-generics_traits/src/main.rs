// genericos en structs
struct Point<T, U> {
    x: T,
    y: U,
}

// generics en impl
impl<T, U> Point<T, U> {
    fn x(&self) -> &T {
        &self.x
    }

    fn y(&self) -> &U {
        &self.y
    }
}

// generics en enums
enum _Probando<T, E> {
    Resultado1(T),
    Resultado2(E),
}

// definir trait
// parecido a las interfaces
pub trait Summary {
    fn summarize(&self) -> String;
    fn funcion_por_defecto(&self) -> i32 {
        println!("Devolviendo 10");
        10
    }
}

// estructuras que lo van a probar
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

// implementarlo dando comportamiento
impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
    // este podra devolver 10 por defecto
}

// otro ejemplo
pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

impl Summary for SocialPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
    fn funcion_por_defecto(&self) -> i32 {
        20 // este devolvera 20
    }
}

// trait bound, traits detallados usando genericos
// se pueden acumular usando Summary + Display por ejemplo
pub fn notify<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// usando varios genericos
use std::fmt::{Debug, Display};

fn some_function<T, U>(t: &T, u: &U)
where
    T: Display + Clone,
    U: Clone + Debug,
{
    println!("Valor de T: {}", t);
    println!("Valor de Debug de U: {:?}", u);
}

// devolver tipos que implementan traits
fn returns_summarizable() -> impl Summary {
    SocialPost {
        username: String::from("Adrian"),
        content: String::from("AAAAAAAAAAAAAAAAAAA"),
        reply: false,
        repost: false,
    }
}

fn main() {
    // genericos en funciones
    let number_list = vec![34, 50, 25, 100, 65];

    let result = largest(&number_list);
    println!("El num mas alto es -> {result}");

    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest(&char_list);
    println!("La letra mas grande es  {result}");

    // genericos en structs
    let int = Point { x: 1, y: 4 };
    let float = Point { x: 5.5, y: 10.0 };
    let mezcla = Point { x: 20, y: 2 };

    // uso de traits
    let post = SocialPost {
        username: String::from("David"),
        content: String::from("Lorem ipsum"),
        reply: false,
        repost: false,
    };

    println!("1 new post: {}", post.summarize());

    // pasando trait por parametro
    trait_parametro(&post);

    some_function(&"Hola", &2026);

    let post2 = returns_summarizable();

    println!("{}", post2.summarize());
}

// aplicar genericos a funciones para evitar duplicidad
// mas adelante explicare el trait de aqui
fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn trait_parametro(item: &impl Summary) {
    println!("Novedad: {}", item.summarize());
}
