//! Contoh membuat struct untuk mengelompokkan data tentang seorang pengguna.

#[derive(Debug, PartialEq, Eq)]
pub struct User {
    pub active: bool,
    pub username: String,
    pub email: String,
    pub sign_in_count: u64,
}

pub fn create_user(username: String, email: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}

pub fn struct_tutorial() {
    let user = create_user(String::from("rustacean"), String::from("rust@example.com"));
    println!("{:?}", user);
}

#[cfg(test)]
mod tests {
    use super::{User, create_user, struct_tutorial};

    #[test]
    fn membuat_user_dengan_field_struct() {
        let user = create_user(String::from("rustacean"), String::from("rust@example.com"));

        assert_eq!(
            user,
            User {
                active: true,
                username: String::from("rustacean"),
                email: String::from("rust@example.com"),
                sign_in_count: 1,
            }
        );
        println!("Struct mengelompokkan beberapa field terkait dalam satu tipe data.");
    }

    #[test]
    fn menjalankan_contoh_struct() {
        struct_tutorial();
        println!("Contoh struct berhasil membuat dan menampilkan data pengguna.");
    }
}
