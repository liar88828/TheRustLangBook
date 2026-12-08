//! Contoh fungsi lokal dan nilai yang disimpan di stack atau heap.

pub fn stack_and_heap() {
    fn a() {
        let x = "hello"; // stack
        let y = 22; // stack
        b();
    }

    fn b() {
        let x = String::from("Hello"); // heap
    }

    a();
}

#[cfg(test)]
mod tests {
    use super::stack_and_heap;

    #[test]
    fn menjalankan_contoh_stack_dan_heap() {
        stack_and_heap();
        println!("Fungsi lokal dijalankan; String memiliki data yang dialokasikan di heap.");
    }
}
