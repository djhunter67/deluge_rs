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
        let last_idx = encoded_value.find('e').unwrap();
        let number_string = &encoded_value[1..last_idx];

        Ok(serde_json::Value::Number(
            number_string
                .parse::<isize>()
                .expect("fail to parse")
                .into(),
        ))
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
        eprintln!("Logs from your program will appear here!");

        // TODO: Uncomment the code below to pass the first stage
        let encoded_value = &args[2];
        let decoded_value = decode_bencoded_value(encoded_value);
        println!("{}", decoded_value.expect("value exists"));
    } else {
        println!("unknown command: {}", args[1])
    }
}
