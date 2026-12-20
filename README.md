# Rust-Sandbox

Aprendiendo Rust desde 0

## Recursos

Toda la información del lenguaje

[Web-Oficial](https://rust-lang.org/es/)

Guía a Seguir

[Roadmap](https://roadmap.sh/rust)

Libro Oficial

[ES - El Lenguaje de Programación Rust](https://book.rustlang-es.org/)

[EN - The Rust Programming Language](https://doc.rust-lang.org/book/)

Ejemplos Ejecutables

[Rust-By-Example](https://doc.rust-lang.org/rust-by-example/es/index.html)

Proyectos de Internet

[100 Days of Rust](https://github.com/LiveGray/100-Days-Of-Rust)

## Estructura

```bash
Rust-Sandbox/
├── 00-hello_world
├── 01-variables_data_types_constants
├── 02-control_flow_constructs
├── 03-functions_methods
├── 04-structs
├── 05-enums
├── 06-ownership_borrowing_slices
├── 07-impl_blocks
├── 08-common_data_structures
├── 09-rare_data_structures
├── 10-functional_language
├── 11-generics_traits
├── 12-packages_modules_crates
├── 13-error_handling
├── 14-explicit_limetimes
├── 100_days_rust
│   ├── PR001-age_to_days
│   ├── PR002-finding_nemo
│   ├── PR003-barbacue
│   ├── PR004-jonny_progress
│   ├── PR005-pair_socks
│   ├── PR006-next_prime
│   └── PR007-merge_sorted_array
├── ejercicios
│   ├── AC01-calculadora
│   ├── AC02-nave_espacial
│   ├── AC03-funciones_basicas
│   ├── AC04-rpg
│   ├── AC05-reproductor_multimedia
│   ├── AC06-dominios
│   ├── AC07-cuenta_bancaria
│   ├── AC08-gestor_inventario
│   ├── AC09-libreta_profesor
│   ├── AC10-gestor_tareas
│   ├── AC11-pipelines
│   ├── AC12-feed_contenido
│   ├── AC13-biblioteca_digital
│   ├── AC14-contenedores_genericos
│   ├── AC15-parser_configuracion
│   ├── AC16-extractor_logs
│   └── AC17-gestor_compras
├── .gitignore
└── README.md
```

## IA

La IA no ha sido ni será usada para resolver problemas directamente, sólo podrá ser usada para resolución de dudas, explicaciones de temas no entenidos y generación de ejercicios.

## Contenidos

### [00 - Hello World](./00-hello_world)

Lo más básico de todos los lenguajes de programación.

### [01 - Variables, DataTypes and Constants](./01-variables_data_types_constants)

- Declaración De Variables
- Tipos De Dato
- Constantes
- Mutabilidad

### [02 - Control Flow Constructs](./02-control_flow_constructs)

- If / Else
- If / Let
- Match
- For
- While
- Loop
- Break

### [03 - Functions and Method Syntax](./03-functions_methods)

- Declaración
- Parámetros
- Declaracion Vs Expresion
- Return

### [04 - Structs](./04-structs)

- Declaracion
- Instanciar (atajo incluido)
- Obtener Valores
- Traspasar y Cambiar Valores
- Tuple Struct
- Unit Struct

### [05 - Enum](./05-enums)

- Declaración
- Valores
- Option
- Pattern Matching

### [06 - Ownership, Borrowing and Slices](./06-ownership_borrowing_slices)

- Reglas Universales
- Ownership (y a qué se aplica)
- Scope Básico
- Borrowing (mutable e inmutable)
- Errores Comunes
- Slices

### [07 - Impl Blocks](./07-impl_blocks)

- Declaración
- Usos
- Bloques Self
- Instanciar

### [08 - Common Data Structures](./08-common_data_structures)

- Vector
- HashMap
- HashSet

### [09 - Rare Data Structures](./09-rare_data_structures)

- BTreeMap
- BTreeSet
- Stack
- Queue
- BinaryHeap
- LinkedList

### [10 - Functional Language](./10-functional_language)

- Clousures
  - Fn
  - FnMut
  - FnOnce
- Iteradores
  - Iter
  - IterMut
- Operaciones Intermedias
  - Filter
  - Map
  - Filter_Map
  - Skip
  - Take
  - Cloned
  - Enumerate
  - Zip
- Operaciones Terminales
  - Sum
  - Count
  - Find
  - Any
  - All
  - Fold

### [11 - Generics & Traits](./11-generics_traits)

- Generics
  - Funciones
  - Structs
  - Enums
- Traits
  - Definir
  - Implementar
  - Default Value

### [12 - Packages, Modules & Crates](./12-packages_modules_crates)

- Definiciones
  - Paquetes
  - Crates
  - Módulos
- Módulos
- Use
- Rutas

### [13 - Error Handling](./13-error_handling)

- Errores Irrecuperables
  - Panic
- Errores Recueprables
  - Match
  - If

### [14 - Explicit Lifetimes](./14-explicit_lifetimes)

- Reglas
- Lifetimes Simples
- Especificar Lifetimes
- Lifetimes en Structs & Impl

## Ejercicios

### [Calculadora](./ejercicios/AC01-calculadora)

- Pedir datos al usuario (std::io)
- Mostrar Resultados
  - Suma
  - Resta
  - Multiplicar
  - Dividir

### [Consola Nave Espacial](./ejercicios/AC02-nave_espacial)

- Pedir Datos Al Usuario (std::io)
- Condicionales
- Bucles

### [Funciones Básicas](./ejercicios/AC03-funciones_basicas)

- Funciones Que reciben Parametros
- Funciones Que devuelven Valor
- Operaciones Matematicas Simples
- Manejo Simple De Strings

### [RPG](./ejercicios/AC04-rpg)

- Structs
- Funciones
- Operaciones simples

### [Reproductor Multimedia](./ejercicios/AC05-reproductor_multimedia)

- Enums
- Array
- Bucle For
- Funciones
- Match Pattern

### [Dominios](./ejercicios/AC06-dominios)

- Ownership
- Borrowing
- Slices
- Funciones
- Match-Some

### [Cuenta Bancaria](./ejercicios/AC07-cuenta_bancaria)

- Structs
- Impl
- Métodos

### [Gestor Inventario](./ejercicios/AC08-gestor_inventario)

- Hashmap
- Insertar
- Recorrer
- Modificar

### [Libreta Profesor](./ejercicios/AC09-libreta_profesor)

- Struct
- Impl
- Funciones
- Vec
- Ownership & Borrowing
- Control De Errores Simple

### [Gestor de Tareas](./ejercicios/AC10-gestor_tareas)

- Structs
- Vec
- VecDeque
- HashMap
- BTreeMap
- BTreeSet

### [Pipelines](./ejercicios/AC11-pipelines)

- Clousures
- Iteradores
- Operaciones Intermedias
- Operaciones Terminales

### [Feed Contenido](./ejercicios/AC12-feed_contenido)

- Struct
- Impl
- Traits
- Generics

### [Biblioteca Digital](./ejercicios/AC13-biblioteca_digital)

- Módulos
- Use y Mod
- Structs, Impl, Enums
- Traits
- Match-Option
- Ownership & Borrowing Medio

### [Contenedores Genericos](./ejercicios/AC14-contenedores_genericos)

- Módulos
- Clousures
- Definir Traits Personalziados
- Implementar Traits
- Funciones Genéricas

### [Parser Configuracion](./ejercicios/AC15-parser_configuracion)

- Slices
- Enum Error
- Match Result
- Let Ok()

### [Extractor de Logs](./ejercicios/AC16-extractor_logs)

- Slices
- Lifetimes

### [Gestor Comrpas](./ejercicios/AC17-gestor_compras)

- Clousures
- Genericos

## 100 Days of Rust

### [Día 1: Convertir Años a Días](./100_days_rust/PR001-age_to_days)

- Pedir Datos Al Usuario (std::io)
- Parsear String -> Int

### [Día 2: Buscando a Nemo](./100_days_rust/PR002-finding_nemo)

- Manejo de Strings
- Bucle For
- Uso de Flags

### [Día 3: Barbacue](./100_days_rust/PR003-barbacue)

- Manejo de Strings
- Bucle For
- Condicionales
- Array

### [Día 4: Jonny's Progress](./100_days_rust/PR004-jonny_progress)

- Arrays
- Bucle While

### [Día 5: Pair Socks](./100_days_rust/PR005-pair_socks)

- Vec (adelantado)
- Bucle For
- Borrowing
- Programacion Funcional (adelantado)

### [Día 6: Next Prime](./100_days_rust/PR006-next_prime)

- Bucle For
- Bucle While
- Condicionales
- Funciones

### [Día 7: Merge Sorted Array](./100_days_rust/PR007-merge_sorted_array)

- Arrays
- Loop
- Match Some
