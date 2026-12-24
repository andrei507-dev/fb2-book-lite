//! Разбор книги для проверки: `cargo run -p fb2read --example dump -- книга.fb2 [папка для картинок]`.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let o = fb2read::book::open(&std::fs::read(&a[1]).expect("файл не читается")).unwrap_or_else(|e| panic!("{e}"));
    if let Some(dir) = a.get(2) {
        for (i, p) in o.pics.iter().enumerate() {
            std::fs::write(format!("{dir}/{i}"), &p.data).unwrap();
        }
    }
    println!("{}", serde_json::to_string(&o.book).unwrap());
}
