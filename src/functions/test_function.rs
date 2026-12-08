//! Contoh memanggil fungsi lain dan menggunakan hasilnya.

pub fn test_function() {
    let sum = super::my_function::my_function(11, 22);
    println!("The sum is: {}", sum);
}

#[cfg(test)]
mod tests {
    use super::test_function;

    #[test]
    fn memanggil_fungsi_penjumlahan() {
        test_function();
        println!("Fungsi pemanggil menjalankan fungsi penjumlahan dan menampilkan hasilnya.");
    }
}
