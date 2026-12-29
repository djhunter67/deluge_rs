use std::env;

use deluge_rs::decode_bencoded_value;




// Usage: your_program.sh decode "<encoded_value>"
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    let command = &args[1];

    if command.eq(&"decode") {
        let encoded_value = &args[2];
        let decoded_value = decode_bencoded_value(encoded_value);
        println!("{}", decoded_value.expect("value exists"));
    } else {
        println!("unknown command: {}", args[1])
    }

    Ok(())
}
