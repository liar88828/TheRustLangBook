//! Contoh fungsi dengan parameter dan nilai kembalian.

pub fn my_function(x: i32, y: i32) -> i32 {
    println!("Hello, world!");
    println!("The value of x is: {}", x);
    println!("The value of y is: {}", y);
    let sum = x + y;
    // return sum;// bisa
    sum
}

#[cfg(test)]
mod tests {
    use super::my_function;

    #[test]
    fn menjumlahkan_parameter() {
        assert_eq!(my_function(11, 22), 33);
        println!("Fungsi menerima dua parameter dan mengembalikan hasil penjumlahannya.");
    }
}
