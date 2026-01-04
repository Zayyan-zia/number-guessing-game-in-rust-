use std::io;
use rand::Rng;
use std::cmp::Ordering;
fn main(){
    println!("WELCOME TO GUESSING GAME");
    let RandomNumber = rand::rng().random_range(0..=99);
    loop{
    println!("Guess The Number Please");
    let mut number = String::new();
    io::stdin().read_line(&mut number).expect("Sorry,We are unable to process further");
    
        let number:u32 = match number.trim().parse(){
            Ok(num)=>num,
            Err(_)=>{
                println!("Please, enter a valid number");
                continue;
            }
        };
println!("Your guess is {number}");
    let res = number.cmp(&RandomNumber);
    match &res{
    Ordering::Equal=>{
      println!("Congratulation you won!"); 
    break;
    },
    
    
    
    Ordering::Greater=>println!("your number {number} is greater than {RandomNumber}"),
    Ordering::Less=>println!("your number {number} is less than {RandomNumber}"),
    }
}
}