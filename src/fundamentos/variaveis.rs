pub fn imutaveis() {
    println!("{}", r#"let x = 5;
    //x = 10; ERRO DE COMPILAÇÃO, POIS x é imutável
    println!("x = {}", x);
    Resultado:"#);


    let x = 5;
    // x = 10;

    println!("x = {}", x);
}