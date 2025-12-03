use std::io;

fn main() {
    
    // Variaveis cpf e nome a serem lidas
    let mut cpf = String::new();
    let mut nome = String::new();
  
    

    println!("Validador de cpf simples!");

    println!("Digite seu Nome: ");
    io::stdin()
    .read_line(&mut nome)
    .expect("Erro de leitura do nome");

    
    println!("Digite seu CPF:");
    io::stdin()
    .read_line(&mut cpf)
    .expect("Erro na leitura do cpf");

    //Conversão para numero
    let _cpf: i64 = cpf.trim().parse().expect("Digite um número válido");

    //Validar 11 digitos cpf
    let cpf_: String = _cpf.to_string().chars().filter(|c| c.is_digit(10)).collect();

    if cpf_.len() != 11{
        println!("CPF inválido");
    }
    if cpf_.len() == 11{
    
    //Formatar cpf
    let cpf_formatado = format!(
    "{}.{}.{}-{}",
    &cpf_[0..3],
    &cpf_[3..6],
    &cpf_[6..9],
    &cpf_[9..11]
    );    
    
    println!("Olá {} o seu CPF ({}) parece ser válido", nome, cpf_formatado);
    }

}
