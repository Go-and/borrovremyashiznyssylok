fn main() {
    let result;
    {
        let text = String::from("временный текст");
        result = get_first_word(&text);
        println!("{}", result); // OK: text все еще существует
    }
    // println!("{}", result); // ОШИБКА: text уже удален!
}

fn get_first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}