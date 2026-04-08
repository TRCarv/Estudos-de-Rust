use std::{io::Write, process::Command};
use rpassword::prompt_password;


pub fn limpar_tela() {

   let status =  Command::new("clear")        
   .status()
   .expect("falha ao executar o comando clear");
if !status.success(){
    eprintln!("O comando retornou um erro.")
}

}


pub fn esperar_enter(){
    prompt_password("Pressione ENTER para continuar...").unwrap();
}


pub fn exibir_menu(titulo: &str, itens: &[&str], sair: bool) -> u32 {

    limpar_tela();

    let completo = String::from("Resumão Rust :: ") + titulo;
    println!("{}", completo);
    println!("{}", String::from("=").repeat(completo.len()));
    exibir_itens(itens);

    println!("{}", if sair {"* - Sair"} else {"* - Voltar"});
    print!("\nEscolha uma opção: "); // print vai para o buffer, precisa do flush para mostrar todos
    std::io::stdout().flush().unwrap();

    let mut linha = String::new();
    std::io::stdin()
        .read_line(&mut linha)
        .unwrap();

    let opcao:Result<u32, _> = linha.trim().parse();

    match opcao {
        Ok(opcao) => opcao,
        _ => 0,
    }
    
}

fn exibir_itens(itens: &[&str]) {
    for (i, item) in itens.iter().enumerate() {
        println!("{} - {}", i + 1, item);
    }
}


