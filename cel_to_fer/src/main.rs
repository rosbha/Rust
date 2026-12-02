use std::io;
fn main() {
    loop {
        println!("Tempreture convertre!");
        println!("##################");
        println!("1. Enter 1 for  Cel to Fer");
        println!("2. Enter 2 for fer to cel");
        println!("Enter 3 for exit from this");
        let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .expect("Enter the NO correctly");
        let choice: u32 = match choice.trim().parse() {
            Ok(choice) => choice,
            Err(_) => {
                println!("Enrer the no man");
                continue;
            }
        };
        if choice == 3 {
            println!("Ensiting from Calculator");
            break;
        }
        if choice != 1 && choice != 2 {
            println!("Enter the valid no!");
        }
        println!("Enter the Tempreature");
        let mut temp = String::new();
        io::stdin().read_line(&mut temp).expect("Enter the no");
        let temp: f64 = match temp.trim().parse() {
            Ok(temp) => temp,
            Err(_) => {
                println!("Enter valid Tempreture ");
                continue;
            }
        };
        match choice {
            1 => {
                let fahrenheit = temp * 9.0 / 5.0 + 32.0;
                println!("{temp}°C = {fahrenheit}°F");
            }
            2 => {
                let celsius = (temp - 32.0) * 5.0 / 9.0;
                println!("{temp}°F = {celsius}°C");
            }
            _ => unreachable!(),
        };
    }
}
