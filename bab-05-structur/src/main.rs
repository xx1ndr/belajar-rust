// untuk membuat struktur
struct Rectangle {
    width: u32,
    height: u32,
}

// nilai yang akan di panggil
fn main() {
    let rect1 =Rectangle {
        width: 30,
        height: 50,
    };

// untuk print pesan dan pemanggilan nilai
    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
}

// untuk mengkali kan antara nilai width dan heigh
fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}