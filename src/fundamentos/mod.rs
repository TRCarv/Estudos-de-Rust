use crate::utils::terminal::{exibir_menu,limpar_tela,esperar_enter};
mod primeiro;
mod variaveis;

// use std::process::exit;
pub fn executar() {
    loop {
        let itens = [
            "Primeiro exemplo",
            "Variáveis - Imutáveis",
            "Variáveis - Constantes",
            "Variáveis - Shadowing",
            "Operadores - Aritméticos",
            "Operadores - Relacionais",
            "Operadores - Lógicos",
        ];

        let selecionado = exibir_menu("Fundamentos", &itens, false);
        limpar_tela();
        match selecionado {
            1 => primeiro::exemplo(),
            2 => variaveis::imutaveis(),
            3 => println!("Fundamentos - 3"),
            4 => println!("Fundamentos - 4"),
            5 => println!("Fundamentos - 5"),
            6 => println!("Fundamentos - 6"),
            7 => println!("Fundamentos - 7"),
            8 => println!("Fundamentos - 8"),
            _ => break,

        }
        esperar_enter();
    }
}