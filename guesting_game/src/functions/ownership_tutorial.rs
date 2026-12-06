//! Contoh kepemilikan, peminjaman, dan referensi di Rust.

use std::string;

pub fn ownership_tutorial() {
    println!("Hello, world!");

    //--------Ownership Rules--------
    // 1. Each value in Rust has avariable that's called this owner.
    // 2. There can only be one owner at a time.
    // 3. When the owner goes out of scope, the value will be dropped.

    {
        // s is not valid here, it's not yet declarated
        let s = String::from("Hello");
        // do stuff with s
    } // this scopes is now over, and is no longer valid

    let x = 5;
    let y = x; // copy

    let s1 = String::from("Hello");
    let s2 = s1.clone(); // Move ( not shaloow copy )

    println!("{}, world!", s1); // This will cause a compile-time error because s1 is no longer valid after the move to s2

    //------------------------------
    let some_string = String::from("Hello");
    takes_ownership(some_string);
    // println!("{}", some_string); // This will cause a compile-time error because s is no longer valid after the move to takes_ownership

    let some_integer = 5;
    make_copy(some_integer);
    println!("{}", some_integer); // This will work because integers are Copy types, so some_integer is still valid after the call to make_copy

    let s_1 = gives_ownership();
    let s_2 = String::from("Hello");
    let s_3 = takes_and_gives_back(s_2);
    println!("s_1: {}, s_3: {}", s_1, s_3);

    println!("---------------------------------");
    // let string_1=String::from("Hello");
    // let (string_2, length)=calculate_length(string_1);
    // println!("String: {}, Length: {}", string_2, length);

    let string_1 = String::from("Hello");
    let length = calculate_length_refrence(&string_1);
    println!("String: {}, Length: {}", string_1, length);

    let mut data_1 = String::from("Hello");
    change_data(&mut data_1);
    print!("{}", data_1);

    let mut data_s = String::from("Hallo");
    let r1 = &data_s;
    let r2 = &data_s;
    println!("{} {}", r1, r2);

    let r3 = &mut data_s;
    println!("{}", r3);
    // Contoh berikut menghasilkan error karena referensi mengarah ke nilai lokal.
    // let reference_to_nothing = dangle();

    println!("---------------------------------");
    let mut string = String::from("Hello world");
    let mut string2 = "Hello world";
    let hello = &string[..5];
    println!("{}", hello);
    let world = &string[6..];
    println!("{}", world);
    let word = first_word(&string);
    println!("{} word 1", word);
    let word = first_word(&string2);
    println!("{} word 2", word);
    string.clear();
    println!("---------------------------------");
    let a = [1, 2, 3, 4, 5];
    let slice = &a[0..2];
}

#[test]
fn feature() {
    ownership_tutorial();
}
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

// fn dangle() -> &String {
//     let value = String::from("Hello");
//     &value
// }

/// Mengembalikan String bersama panjangnya setelah ownership dipindahkan.
pub fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}

/// Menghitung panjang String melalui referensi tanpa memindahkan ownership.
pub fn calculate_length_refrence(s: &String) -> usize {
    let length = s.len();
    length
}

/// Mengubah String melalui referensi mutable.
pub fn change_data(some_string: &mut String) {
    some_string.push_str(" World");
}

/// Membuat String lalu memberikan ownership-nya kepada pemanggil.
pub fn gives_ownership() -> String {
    let some_string = String::from("hello");
    some_string
}

/// Meneruskan nilai bertipe Copy tanpa menghilangkan akses pemanggil.
pub fn make_copy(some_integer: i32) {
    println!("{}", some_integer);
}

/// Menerima lalu mengembalikan ownership sebuah String.
pub fn takes_and_gives_back(some_string: String) -> String {
    some_string
}

/// Mengambil ownership sebuah String dari pemanggil.
pub fn takes_ownership(some_string: String) {
    println!("{}", some_string);
}

#[cfg(test)]
mod tests {
    use super::{
        calculate_length, calculate_length_refrence, change_data, gives_ownership, make_copy,
        ownership_tutorial, takes_and_gives_back, takes_ownership,
    };

    #[test]
    fn menjalankan_contoh_kepemilikan() {
        ownership_tutorial();
        println!("Contoh berhasil: nilai String dipindahkan dan dipinjam sesuai aturan Rust.");
    }

    #[test]
    fn menghitung_panjang_dan_mengembalikan_ownership() {
        assert_eq!(
            calculate_length(String::from("Rust")),
            (String::from("Rust"), 4)
        );
        println!("String dikembalikan bersama panjangnya; ownership berpindah ke pemanggil.");
    }

    #[test]
    fn menghitung_panjang_melalui_referensi() {
        let text = String::from("Rust");
        assert_eq!(calculate_length_refrence(&text), 4);
        assert_eq!(text, "Rust");
        println!("Referensi membaca String tanpa mengambil ownership.");
    }

    #[test]
    fn mengubah_string_melalui_referensi_mutable() {
        let mut text = String::from("Hello");
        change_data(&mut text);
        assert_eq!(text, "Hello World");
        println!("Referensi mutable mengubah nilai String yang dipinjam.");
    }

    #[test]
    fn memberikan_ownership_string() {
        assert_eq!(gives_ownership(), "hello");
        println!("Pemanggil menerima ownership String yang dibuat oleh fungsi.");
    }

    #[test]
    fn menyalin_nilai_integer() {
        let number = 5;
        make_copy(number);
        assert_eq!(number, 5);
        println!("Nilai bertipe Copy tetap dapat digunakan oleh pemanggil.");
    }

    #[test]
    fn menerima_dan_mengembalikan_ownership_string() {
        assert_eq!(
            takes_and_gives_back(String::from("Rust")),
            String::from("Rust")
        );
        println!("Ownership String berpindah ke fungsi lalu kembali ke pemanggil.");
    }

    #[test]
    fn mengambil_ownership_string() {
        takes_ownership(String::from("Rust"));
        println!("Fungsi menerima ownership String dan menggunakannya.");
    }
}
