mod lexer;

fn main() {
    let lex = lexer::Lexer::new(
        "Algoritmo HolaMundo
            Escribir \"Hola, Mundo!\"
        FinAlgoritmo",
    );

    println!("{:#?}", lex.tokenize().unwrap());
}
