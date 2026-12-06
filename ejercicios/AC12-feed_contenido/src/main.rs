// estructura generica que almacenara todo
struct ContentFeed<T> {
    items: Vec<T>,
}

// impl con las funciones genericas
impl<T> ContentFeed<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    fn add(&mut self, item: T) {
        self.items.push(item);
    }
}

// trait personalizado
trait Summary {
    fn summarize(&self) -> String;
}

// metodos cuando T implementa Summary
impl<T> ContentFeed<T>
where
    T: Summary,
{
    fn display_feed(&self) {
        self.items
            .iter()
            .for_each(|i| println!("{}", i.summarize()));
    }
}

// ContentFeed implementando Summary
impl<T> Summary for ContentFeed<T>
where
    T: Summary,
{
    fn summarize(&self) -> String {
        let elementos = self.items.len();
        format!("Feed con {} elementos de tipo Summary", elementos)
    }
}

// structs necesarios para probar
struct SocialPost {
    username: String,
    content: String,
}

// implementar Summary para ese struct y redefiniro para mostrar contenido
impl Summary for SocialPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

fn main() {
    println!("FEED CONTENIDO");

    // feed vacio que implementa Summary
    let mut feed = ContentFeed::new();

    feed.add(SocialPost {
        username: String::from("David"),
        content: String::from("Hola"),
    });
    feed.add(SocialPost {
        username: String::from("Adrian"),
        content: String::from("Caracola"),
    });

    // metodo del feed condicional
    feed.display_feed();

    // feed que implementa Summary
    println!("{}", feed.summarize());
}
