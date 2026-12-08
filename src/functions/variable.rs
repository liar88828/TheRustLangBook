//! Contoh deklarasi variabel, perubahan nilai melalui shadowing, dan konstanta.

pub fn variable() {
    // let mut x = 5;
    let x = 5;
    println!("The value of x is: {}", x);
    // x = 6;
    let x = "six";
    println!("The value of x is: {}", x);

    const SUBSCIBER_COUNT: u32 = 100_000;
}

#[cfg(test)]
mod tests {
    use super::variable;

    #[test]
    fn menampilkan_contoh_variabel() {
        variable();
        println!("Contoh variabel berjalan; shadowing membuat binding baru bernama sama.");
    }
}
