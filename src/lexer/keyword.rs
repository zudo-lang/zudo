#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Keyword {
    // funcs
    Algoritmo,
    FinAlgoritmo,
    Proceso,
    FinProceso,
    // i/o
    Escribir,
    Imprimir,
    Leer,
    // conditionals
    Si,
    Entonces,
    SiNo,
    FinSi,
    Y,
    O,
    No,
    // types
    Definir,
    Como,
    Entero,
    Cadena,
    Texto,
    Caracter,
    Logico,
    Real,
    Numero,
    Numerico,
}

impl Keyword {
    const MAP: &[(&str, Self)] = &[
        // funcs
        ("algoritmo", Self::Algoritmo),
        ("finalgoritmo", Self::FinAlgoritmo),
        ("proceso", Self::Proceso),
        ("finproceso", Self::FinProceso),
        // i/o
        ("escribir", Self::Escribir),
        ("imprimir", Self::Imprimir),
        ("leer", Self::Leer),
        // conditionals
        ("si", Self::Si),
        ("entonces", Self::Entonces),
        ("sino", Self::SiNo),
        ("finsi", Self::FinSi),
        ("y", Self::Y),
        ("o", Self::O),
        ("no", Self::No),
        // types
        ("definir", Self::Definir),
        ("como", Self::Como),
        ("entero", Self::Entero),
        ("cadena", Self::Cadena),
        ("texto", Self::Texto),
        ("caracter", Self::Caracter),
        ("logico", Self::Logico),
        ("real", Self::Real),
        ("numero", Self::Numero),
        ("numerico", Self::Numerico),
    ];

    pub fn new(value: &str) -> Option<Self> {
        Self::MAP
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(value))
            .map(|&(_, key)| key)
    }
}
