// nilai yang akan di panggil
fn read(y: bool) {
    if y {
        println!("y is true!");
    }
}

// untuk pemanggilan nilai
fn main() {
    let x = true;
    read(x);
}