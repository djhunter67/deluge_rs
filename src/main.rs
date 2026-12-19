use std::env;

// Available if you need it!
// use serde_bencode

#[allow(dead_code)]
fn decode_bencoded_value(
    encoded_value: &str,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    // If encoded_value starts with a digit, it's a number
    if encoded_value.chars().next().unwrap().is_ascii_digit() {
        // Example: "5:hello" -> "hello"
        let colon_index = encoded_value.find(':').unwrap();
        let number_string = &encoded_value[..colon_index];
        let number = number_string.parse::<usize>().unwrap();
        let string = &encoded_value[colon_index + 1..colon_index + 1 + number];
        Ok(serde_json::Value::String(string.to_string()))
    } else if encoded_value.chars().next().unwrap().eq(&'i') {
        // Example: "i52e"  -> 52
        let last_idx = encoded_value.find('e').unwrap();
        let number_string = &encoded_value[1..last_idx];

        Ok(serde_json::Value::Number(
            number_string
                .parse::<isize>()
                .expect("fail to parse")
                .into(),
        ))
    } else if encoded_value.contains('i') && encoded_value.contains(':') {
        println!("Found the encoded value of mixtures: {encoded_value}");

        // get the number after the first character and the colon
        let colon_idx = &encoded_value.find(':').unwrap_or(1);
        let str_len = &encoded_value[1..*colon_idx].parse().unwrap_or(0);
        println!("The string length: {str_len}");

        // Count from the colon to the str_len to capture the word
        let word = &encoded_value[*colon_idx + 1..*str_len + *colon_idx + 1];
        println!("The encapsulated word: {word}");

        // After the str_len make the next char index 0
        let new_word = &encoded_value[str_len + 1..];

        // The new word contains a number of variable width
        let mut number = String::new();
        for letter in new_word.chars() {
            match letter.is_numeric() {
                true => number.push(letter),
                false => continue,
            }
        }

        // let number = number.parse().unwrap_or(0);

        println!("The number as a string: {number}");
        let value_str = serde_json::Value::String(number);
        let value_num = serde_json::Value::String(word.to_string());

        Ok(serde_json::Value::Array(vec![value_str, value_num]))
    } else {
        panic!("Unhandled encoded value: {}", encoded_value)
    }
}

// Usage: your_program.sh decode "<encoded_value>"
fn main() {
    let args: Vec<String> = env::args().collect();
    let command = &args[1];

    if command == "decode" {
        // You can use print statements as follows for debugging, they'll be visible when running tests.
        // eprintln!("Logs from your program will appear here!");

        let encoded_value = &args[2];
        let decoded_value = decode_bencoded_value(encoded_value);
        println!("{}", decoded_value.expect("value exists"));
    } else {
        println!("unknown command: {}", args[1])
    }
}
