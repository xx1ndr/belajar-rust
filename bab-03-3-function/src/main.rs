// nialai yang akan di panggil
fn main() {
    print_labeled_meansurement(5, 'h');
}

// untuk memanggil value dan unit label
fn print_labeled_meansurement(value: i32, unit_label: char) {
    println!("The meansurement is: {value}{unit_label}");
}
