fn main() {
    let x = 5;// ini yang akan di panggil

    let x = x + 1;//dan ini soal yang akan muncul saat di panggil

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");//untuk memanggil nilai x
    }

    println!("The value of x is: {x}");//untuk memanggil nilai x
}
 