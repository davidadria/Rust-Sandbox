use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

fn main() {
    b_tree_map();
    b_tree_set();
    stack();
    queue();
    binary_heap();
    linked_list();
}

// mapa ordenado
fn b_tree_map() {
    println!("BTreeMap");
    // declaracion
    let mut my_b_tree_map: BTreeMap<i32, &str> = BTreeMap::new();

    my_b_tree_map.insert(1, "Cadena1"); // clave nueva -> None
    my_b_tree_map.insert(2, "Cadena1"); // clave nueva -> None
    my_b_tree_map.insert(2, "Cadena2"); // clave repetida -> Some(valor viejo)
    my_b_tree_map.insert(3, "Cadena3"); // clave nueva -> None

    // lectura y busqueda
    if let Some(valor) = my_b_tree_map.get(&1) {
        // devuelve None si no se encuentra
        println!("Encontrado: {}", valor);
    }

    // modificar valores
    if let Some(valor) = my_b_tree_map.get_mut(&1) {
        *valor = "Cadena cambiada";
    }

    // comprobar si existe una clave
    if my_b_tree_map.contains_key(&1) {
        // devuelve true - false
        println!("La clave existe");
    } else {
        println!("La clave no existe");
    }

    // eliminar clave y valor asociado
    let _eliminado = my_b_tree_map.remove(&1); // Some(valor) - None

    // vaciar el mapa
    let mut my_b_tree_map_copy = my_b_tree_map.clone();
    my_b_tree_map_copy.clear();

    // iterar (rangos)
    for (k, v) in my_b_tree_map.range(2..=3) {
        println!("{}: {}", k, v);
    }

    // cantidad de elementos
    let _n_elementos = my_b_tree_map.len();

    // comprobar si el mapa tiene valores
    if my_b_tree_map.is_empty() {
        println!("Mapa vacio");
    }
}

fn b_tree_set() {
    println!("BTreeSet");
    // declarar valores
    let mut my_b_tree_set: BTreeSet<&str> = BTreeSet::new();

    // insertar valores
    my_b_tree_set.insert("Cadena1"); // bool indicando si es nuevo o no
    my_b_tree_set.insert("Cadena2"); // bool indicando si es nuevo o no
    my_b_tree_set.insert("Cadena3"); // bool indicando si es nuevo o no

    // buscar elementos
    my_b_tree_set.contains("Cadena1"); // true - false

    // eliminar elementos
    my_b_tree_set.remove("Cadena2");

    // obtener longitud
    let _longitud = my_b_tree_set.len();

    // comprobar si esta vacio
    let _vacio = my_b_tree_set.is_empty();

    // limpiar la lista
    let mut cloned_set = my_b_tree_set.clone();
    cloned_set.clear();

    // recorrer
    for value in my_b_tree_set {
        println!("{}", value);
    }

    // devolver elementos que estan en ambos sets
    let mut otro_set = BTreeSet::new();
    let mut set = BTreeSet::new();

    otro_set.insert(1);
    otro_set.insert(2);
    otro_set.insert(3);
    set.insert(2);
    set.insert(3);
    set.insert(4);

    // iterar y pillar elementos comunes, inner join
    print!("Elementos en comun: ");
    for x in set.intersection(&otro_set) {
        // devuelve un Iter que se podria convertir con collect()
        print!("{} ", x); // 2 y 3
    }
    println!("");

    // elementos combinados (sin repetidos), full outer join
    let set_comun: BTreeSet<&i32> = set.union(&otro_set).collect();
    println!("{:?}", set_comun);

    // elementos que estan en el primer conjunto pero no el segundo, left join
    let set_distintos_elementos: BTreeSet<&i32> = set.difference(&otro_set).collect();
    println!("{:?}", set_distintos_elementos);

    // elementos que estan en uno u otro pero no ambos sets, full outer join (null)
    let set_distintos_elementos_separados: BTreeSet<&i32> =
        set.symmetric_difference(&otro_set).collect();
    println!("{:?}", set_distintos_elementos_separados);
}

// pila, LIFO
fn stack() {
    println!("Stack");

    // usado esencialmente con vector
    let mut pila = Vec::new();

    // insertar valores
    pila.push(1);
    pila.push(2);
    pila.push(3);

    // eliminar y devolver ultimo elemento -> Option
    let ultimo = pila.pop();
    println!("{:?}", ultimo);

    // ver ultimo elemento
    let cima = pila.last();
    println!("{:?}", cima);

    // comprobar si vacia
    let _vacio = pila.is_empty();
}

// cola, FIFO
fn queue() {
    println!("Queue");

    // declaracion
    let mut cola = std::collections::VecDeque::new();

    // insertar datos
    cola.push_back(1);
    cola.push_back(2);
    cola.push_back(3);

    // ver primero -> Some
    let _primero = cola.front();

    // sacar primero
    let _sacado = cola.pop_front();

    // vaciar cola
    cola.clear();

    // comprobar si esta vacia
    cola.is_empty();
}

// colas de prioridad, por defecto el elemento mas grande tiene mas prioridad
// ergo, sale antes, se ordena solo
fn binary_heap() {
    println!("Binary Heap");

    // declaracion
    let mut heap = BinaryHeap::new();

    // insertar datos
    heap.push(1);
    heap.push(22);
    heap.push(3);
    heap.push(55);
    heap.push(30);

    // comprobar ultimo elemento -> Some
    let ultimo = heap.peek();
    println!("{:?}", ultimo); // 55

    // extraer todos los elementos por orden de prioridad
    while let Some(valor) = heap.pop() {
        println!("{}", valor);
    }

    // comprobar si vacio
    let _vacio = heap.is_empty();

    // vaciar
    heap.clear();
}

// no recomendado usar
fn linked_list() {
    // todos los elementos estan formados por:
    // elemento + puntero al anteriori y siguiente nodo
    println!("Linked List");

    // crear
    let mut lista = std::collections::LinkedList::new();

    // insertar
    lista.push_back(10); // 10
    lista.push_back(20); // 10, 20
    lista.push_front(5); // 5, 10, 20

    // ver primero
    if let Some(primero) = lista.front() {
        println!("El primer elemento es: {}", primero); // 5
    }

    // quitar
    let _elem = lista.pop_front(); // 5
    let _ultimo = lista.pop_back(); // 20
}
