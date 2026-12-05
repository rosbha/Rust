use std::slice::Windows;

fn main() {
    let width = 34;
    let length = 10;
    println!("Calculating area: {}", area(width, length));
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}
