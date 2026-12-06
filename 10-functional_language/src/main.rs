fn main() {
    println!("Clousures");
    clousures();

    println!("Iterators");
    iterators();

    println!("Intermiade Operations");
    intermediate_operations();

    println!("Consum Iterators");
    consum_iterators();
}

fn clousures() {
    // funciones anonimas que puedes guardar en una variable
    // o pasar como argumentos a otras funciones

    // sintaxis e interferencia de tipos
    let sumar = |a, b| a + b;
    let result = sumar(2, 4); // 6
    println!("{}", result);

    // referencia inmutable (Fn)
    let num = 10;
    let multiplicar = |x| x * num;
    println!("{}", multiplicar(4)); // 40

    // referencia mutable (FnMut)
    let mut contador = 0;
    let mut incr = || {
        contador += 1;
        println!("{}", contador);
    };
    incr(); // 1
    incr(); // 2

    // valor - propiedad (FnOnce)
    let mensaje = String::from("Hola Mundo");
    let consumir = move || {
        // mover el valor de la cadena aquí
        println!("{}", mensaje);
    }; // deja de existir
    consumir();
}

fn iterators() {
    // variable de prueba
    let mut numeros = vec![1, 2, 3, 4, 5];
    println!("Numero iniciales -> {:?}", numeros);

    // recorrer vector
    for n in numeros.iter() {
        println!("{}", n);
    }

    // referencias mutables al vector
    for n in numeros.iter_mut() {
        *n *= 10; // *n para deferrenciar
    }
    println!("Numero actualizados -> {:?}", numeros);

    // tomar la propiedad y consumir el vector
    let vector_consumido = vec![1, 2, 3];
    let iter = vector_consumido.into_iter();
    // vector_consumido deja de existir
    // pero se puede usar con la variable iter

    for n in iter {
        println!("{}", n);
    }

    // lazy evaluation
    // iterador preparado hasta que se haga algo
    let v = vec![100, 200];
    let mut iterador = v.iter();

    // next() solo extrae el primer elemento
    println!("{:?}", iterador.next()); // some(valor 1)
    println!("{:?}", iterador.next()); // some(valor 2)
    println!("{:?}", iterador.next()); // none
}

fn intermediate_operations() {
    let numeros = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

    // estos dos ejemplos hacen lo mismo
    let ejemplo1: Vec<i32> = numeros
        .iter() // iniciar el iterador, usa referencias &i32
        .filter(|x| *x % 2 == 0) // filtrar pares
        .map(|x| x * 2) // multiplicar por 2
        .collect(); // obtener como vector

    println!("{:?}", ejemplo1);

    // pero este combinado en un filter_map
    let ejemplo2: Vec<i32> = numeros
        .iter()
        .filter_map(|x| if x % 2 == 0 { Some(x * 2) } else { None })
        .collect();

    println!("{:?}", ejemplo2);

    // iterar
    // saltar primeros 2 valores
    // obtener los siguientes 3 valores
    // clonar valores
    // devolverlos
    let ejemplo3: Vec<i32> = numeros.iter().skip(2).take(3).cloned().collect();

    println!("{:?}", ejemplo3);

    let letras = vec!['a', 'b', 'c'];

    // iterar
    // añadir indices a cada valor
    // combinar con otro iterador en forma de tupla
    // devolverlos
    let combinado: Vec<((usize, &char), &i32)> =
        letras.iter().enumerate().zip(numeros.iter()).collect();

    println!("{:?}", combinado);
}

fn consum_iterators() {
    // metodos que devuelven resultados del iter
    let nums = vec![2, 4, 6, 8, 10];
    println!("{:?}", nums);

    let suma: i32 = nums.iter().sum();
    println!("Suma -> {}", suma); // 30

    let total = nums.iter().count();
    println!("Contar Elementos -> {}", total); // 5

    // busca primer elemento
    let encontrado = nums.iter().find(|&&x| x > 5);
    println!("Mayores de 5 -> {:?}", encontrado); // 6

    // condicional
    // alguno no es impar
    // todos son pares
    let impares = nums.iter().any(|x| x % 2 != 0); // false
    let pares = nums.iter().all(|x| x % 2 == 0); // true
    println!("Impares -> {:?}\t Pares -> {:?}", impares, pares);

    // acumulador personalizado, 100 es el numero inicial
    let acum = nums.iter().fold(100, |acum, &x| acum + x); // 130
    println!("{:?}", acum);
}
