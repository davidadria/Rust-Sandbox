/**
 * Funciona similar a un árbol de directorios
 *
 * se añade una libreria con el mismo nombre del paquete en Cargo.toml
 * esta simulando un restaurante
 * modules pueden tener structs, enums, otros modulos y funciones dentro
 */

mod front_of_house {
    fn funcion_superior() {}

    pub mod hosting {
        // las funciones tambien son privadas por defecto
        pub fn add_to_waitlist() {}
        fn seat_at_table() {
            super::funcion_superior(); // super para el mod padre
        }
    }
    // por defecto un modulo hijo es privado
    mod serving {
        fn take_order() {}
        fn serve_order() {}
        fn take_payment() {}
    }
}

pub fn eat_at_restaurant() {
    // ruta absoluta
    crate::front_of_house::hosting::add_to_waitlist();

    // ruta relativa
    front_of_house::hosting::add_to_waitlist();

    let mut comida = back_of_house::Breakfast::summer("Rye");

    comida.toast = String::from("Queso");

    // no puedes crear un Breakfast directamente porque summer llama atributos privados

    // ejemplo con enums
    let order1 = back_of_house::Appetizer::Sopa;
    let order2 = back_of_house::Appetizer::Ensalada;
}

// por defecto recuerda que todo ( structs y funciones son provados )
mod back_of_house {
    // las opciones de un enum por defecto son publicas
    pub enum Appetizer {
        Sopa,
        Ensalada,
    }

    pub struct Breakfast {
        pub toast: String,
        fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                fruit: String::from("Manzana"),
            }
        }
    }
}
