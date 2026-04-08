mod utils;
mod fundamentos;
use utils::terminal::{esperar_enter,limpar_tela, exibir_menu};
use std::process::exit;


fn main() {
   loop {
   
      let itens = ["Fundamentos", "Tipos", 
      "Controle", "Funções", "Ownership"];
     
      
      let selecionado = exibir_menu("Aula inicial", &itens, true);

      limpar_tela();

      match selecionado {
         1 => fundamentos::executar(),
         2 => println!("2"),
         3 => println!("3"),
         4 => println!("4"),
         5 => println!("5"),
         _ => exit(0),
      }
      
      esperar_enter();
   }
   
    
}
