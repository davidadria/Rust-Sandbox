pub mod formas {
    pub mod rect {
        #[derive(Clone, Debug)]
        pub struct Rectangulo {
            // b * h
            ancho: f64,
            alto: f64,
        }

        impl Rectangulo {
            pub fn build(ancho: f64, alto: f64) -> Self {
                Self { ancho, alto }
            }
        }

        impl crate::Medible for Rectangulo {
            fn medida(&self) -> f64 {
                self.ancho * self.alto
            }
        }
    }

    pub mod circ {
        #[derive(Clone, Debug)]
        pub struct Circulo {
            // pi * r * r
            radio: f64,
        }

        impl Circulo {
            pub fn build(radio: f64) -> Self {
                Self { radio }
            }
        }

        impl crate::Medible for Circulo {
            fn medida(&self) -> f64 {
                self.radio * self.radio * 3.14
            }
        }
    }

    pub mod text {
        #[derive(Clone, Debug)]
        pub struct Texto {
            // longitud = n_caracteres
            cadena: String,
        }

        impl Texto {
            pub fn build(cadena: &str) -> Self {
                Self {
                    cadena: cadena.to_string(),
                }
            }
        }

        impl crate::Medible for Texto {
            fn medida(&self) -> f64 {
                self.cadena.chars().count() as f64
            }
        }
    }
}
