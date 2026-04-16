// rand is an external crate, and rustc alone:
// does NOT download dependencies
// does NOT link crates automatically
// works only with cargo

use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("Guess, the number!");
    let secret_num = rand::thread_rng().gen_range(1..=100);
    println!("Secret number is {secret_num}");
    loop{
        println!("Input, the number");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read");

        let guess :u32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => continue,
        };
        println!("You Guessed: {guess}");
        match guess.cmp(&secret_num){
            Ordering::Equal => {
                println!("You won!");
                break;
            },
            Ordering::Less => println!("Secret number is bigger!"),
            Ordering::Greater => println!("Secret number is smaller!")
        }
    }
}
