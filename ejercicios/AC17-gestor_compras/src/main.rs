fn main() {
    println!("GESTOR COMPRAS");
    // apartado 1
    // precio base para descuentos
    let precio_base = 100.0;

    let generador_descuentos = |porcentaje: f64| precio_base - (precio_base * porcentaje);

    println!("100 -> {}", generador_descuentos(0.15)); // 85
    println!("100 -> {}", generador_descuentos(0.5)); // 50

    // apartado 2
    // generar descuentos y aumentar contador a la vez
    let mut total_aplicaciones: u32 = 0;

    let mut aplicar_y_contar = |porcentaje: f64| {
        total_aplicaciones += 1;
        println!("{}", total_aplicaciones);
        generador_descuentos(porcentaje)
    };

    println!("Nuevo descuento {:?}", aplicar_y_contar(0.3)); // 70

    // apartado 3
    // filtrar lista mediante clousure externa
    let lista = vec![120.0, 45.0, 250.0, 80.0, 15.0];

    let aplicar_descuento = |precio: f64, descuento: f64| precio - (precio * descuento);

    println!("{}", aplicar_descuento(100.0, 0.15));

    let lista_filtrada: Vec<&f64> = lista
        .iter()
        .filter(|&&x| aplicar_descuento(x, 0.15) >= 70.0) // desestructurar precio para evitar **
        .collect();

    println!("{:?}", lista_filtrada); // 120.0, 250.0

    // apartadao 4
    let cupon = String::from("CUPON01");
    // mover owner 100 a la clousure
    let precio_cupon = consumir_cupon(100.0, move |precio| {
        println!("Cupon -> {}", cupon); // consume el valor de cupon
        aplicar_descuento(precio, 0.15)
    });

    println!("{}", precio_cupon);
}

fn consumir_cupon<F>(precio: f64, cupon: F) -> f64
where
    F: FnOnce(f64) -> f64, // lo que se le pase como F se puede llamar como funcion
{
    cupon(precio) // por eso aqui se puede hacer esto
}
