fn main() {
    let rect1 = (34, 10);
    println!("area is {}", area(rect1));
}
fn area(Dimension: (u32, u32)) -> u32 {
    Dimension.0 * Dimension.1
}
