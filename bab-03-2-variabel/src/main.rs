use std::io;

fn main() {
    let a = [1,2,3,4,5];// table array

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];

    println!("The value of the element at index {index} is: {element}");// sama saja seperti bab 2 bedanya ini mencari tabel array
}
