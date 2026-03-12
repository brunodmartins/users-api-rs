mod core;

fn main() {
    println!("Hello, world!");

    let mut db = core::repository::memory_db::Database::new();

    let user = core::domain::model::User {
        id: 1,
        name: "Alice".to_string(),
        email: "alice@example.com".to_string(),
    };

    db.add_user(user);

    if let Some(u) = db.get_user(1) {
        println!("Found user: {} <{}>", u.name, u.email);
    } else {
        println!("User not found");
    }
}
