struct rect {
    length: u32,
    width: u32,
}
fn main() {
    let rect1 = rect {
        length: 30,
        width: 10,
    };
    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
}
fn area(rect: &rect) -> u32 {
    rect.length * rect.width
}
