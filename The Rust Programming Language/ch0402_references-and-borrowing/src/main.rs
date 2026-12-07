fn main() {
    // 반환 값과 스코프
    println!("01.--------------------------------");
    let s1 = String::from("hello");
    let (s2, len) = calculate_length(s1);
    println!("The length of '{}' is {}.", s2, len);

    println!("99.--------------------------------");
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}
