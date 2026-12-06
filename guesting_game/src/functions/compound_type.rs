//! Contoh tipe gabungan tuple dan array.

pub fn compound_type() {
    // Compound types
    let tup = ("Let's get Rusty", 100_000);
    let (channel, sub_count) = tup;
    let sub_count = tup.1;

    let error_code = [200, 404, 500];
    let not_found = error_code[1];
    // let x=error_code[3]; // This will cause a panic at runtime because the index is out of bounds

    let byte = [0; 8];
}

#[cfg(test)]
mod tests {
    use super::compound_type;

    #[test]
    fn menampilkan_contoh_tuple_dan_array() {
        compound_type();
        println!(
            "Tuple menyimpan beberapa nilai berbeda, sedangkan array menyimpan nilai bertipe sama."
        );
    }
}
