use rand::Rng;
use std::cmp::Ordering;
use std::io;
fn main() {
    println!("##################################");
    println!("Computer generating the No");
    let secret_no = rand::thread_rng().gen_range(1..=100);
    loop {
        println!("Enter the Guessed No!");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("failed to read the number from the terminal");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("Your guessed num is {guess}");
        println!("########");
        match guess.cmp(&secret_no) {
            Ordering::Less => println!("The no is Less!"),
            Ordering::Greater => println!("Ths no is Greater!"),
            Ordering::Equal => {
                println!("Congratualation You Guess it right!");
                break;
            }
        }
    }
}
