//! Contoh tipe angka, boolean, dan karakter yang tersedia di Rust.

pub fn data_type() {
    // integers
    let a = 98_222; // Decimal
    let b = 0xff; // Hex
    let c = 0o77; //Octal
    let d = 0b1111_0000; //Binary
    let e = b'A'; //Byte (u8 only)
    // integer overflow
    let f: u8 = 255;

    // Floating-point numbers

    let f = 2.0;
    let g: f32 = 3.0;

    // addition
    let sum = 5.10;
    // subtraction
    let difference = 95.5 - 4.3;
    // multiplication
    let product = 4 * 30;
    // division
    let quotient = 10.0 / 3.0;
    //remander
    let remainder = 43 % 5;

    // Booleans
    let t = true;
    let f: bool = false;
    // Characters
    let c = 'z';
    let z = 'ℤ';
    let heart_eyed_cat = '😻';
}

#[cfg(test)]
mod tests {
    use super::data_type;

    #[test]
    fn menampilkan_contoh_tipe_data() {
        data_type();
        println!("Contoh tipe data berjalan untuk angka, boolean, dan karakter.");
    }
}
