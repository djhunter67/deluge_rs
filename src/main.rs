use std::env;

#[derive(Debug, PartialEq, Clone)]
pub enum BencodedValue {
    String(String),
    Integer(i64),
    List(Vec<BencodedValue>),
    Dictionary(Vec<(Vec<u8>, BencodedValue)>),
}

fn decode_bencoded_value(encoded_value: &str) -> anyhow::Result<serde_json::Value> {
    // If encoded_value starts with a digit, it's a number
    if encoded_value.chars().next().unwrap().is_ascii_digit() {
        Ok(serde_json::Value::String(decode_string(encoded_value)?))
    } else if encoded_value.chars().next().unwrap().eq(&'i') {
        // Example: "i52e"  -> 52
        Ok(serde_json::Value::Number(
            decode_list(encoded_value)?.into(),
        ))
    } else if encoded_value.starts_with('l') && encoded_value.ends_with('e') {
        // Test case here: "l5:helloi52e"
        println!("Found the encoded value of mixtures: {encoded_value}");

        // get the number after the first character and the colon
        let colon_idx = encoded_value.find(':').unwrap_or(1);
        let str_len = &encoded_value[1..colon_idx].parse().unwrap_or(0);

        println!("The string length: {str_len}");

        // Count from the colon to the str_len to capture the word
        let word = &encoded_value[colon_idx + 1..*str_len as usize + colon_idx + 1];
        println!("The encapsulated word: {word}");

        // After the str_len make the next char index 0
        let new_word = &encoded_value[*str_len as usize + 1..];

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
    } else if encoded_value.starts_with('d') && encoded_value.ends_with('e') {
        // Test case here is a list: "d3:foo3:bar5:helloi52ee"
        println!("The case to run: {encoded_value}");
        Ok(serde_json::Value::Null)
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

fn decode_string(encoded_string: &str) -> anyhow::Result<String> {
    // Example: "5:hello" -> "hello"
    let colon_index = encoded_string.find(':').unwrap();
    let number_string = &encoded_string[..colon_index];
    let number = number_string.parse::<usize>().unwrap();
    let string = &encoded_string[colon_index + 1..colon_index + 1 + number];
    Ok(string.to_string())
}

fn decode_list(encoded_string: &str) -> anyhow::Result<isize> {
    let last_idx = encoded_string.find('e').unwrap_or(1);
    let number_string = &encoded_string[1..last_idx];
    match number_string.parse::<isize>() {
        Ok(num) => Ok(num),
        Err(err) => {
            eprintln!("Error converting the number: {err}");
            Err(anyhow::Error::msg("Unable to convert to a number: {err}"))
        }
    }
}

fn _decode_dicts(encoded_str: &str) -> anyhow::Result<String> {
    Ok(String::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    // --------------------------------------------------
    // STRING TESTS
    // --------------------------------------------------

    #[rstest]
    #[case(b"0:", b"")]
    #[case(b"1:a", b"a")]
    #[case(b"5:hello", b"hello")]
    #[case(b"11:hello world", b"hello world")]
    fn test_decode_strings(#[case] input: &[u8], #[case] expected: &[u8]) {
        let result = decode(input).unwrap();

        assert_eq!(result, BencodeValue::Bytes(expected.to_vec()));
    }

    #[test]
    fn test_decode_binary_string() {
        let input = b"4:\x00\x01\x02\xff";

        let result = decode(input).unwrap();

        assert_eq!(result, BencodeValue::Bytes(vec![0, 1, 2, 255]));
    }

    // --------------------------------------------------
    // INTEGER TESTS
    // --------------------------------------------------

    #[rstest]
    #[case(b"i0e", 0)]
    #[case(b"i1e", 1)]
    #[case(b"i52e", 52)]
    #[case(b"i-1e", -1)]
    #[case(b"i-52e", -52)]
    #[case(b"i9223372036854775807e", i64::MAX)]
    #[case(b"i-9223372036854775808e", i64::MIN)]
    fn test_decode_integers(#[case] input: &[u8], #[case] expected: i64) {
        let result = decode(input).unwrap();

        assert_eq!(result, BencodeValue::Integer(expected));
    }

    // --------------------------------------------------
    // LIST TESTS
    // --------------------------------------------------

    #[test]
    fn test_decode_empty_list() {
        let result = decode(b"le").unwrap();

        assert_eq!(result, BencodeValue::List(vec![]));
    }

    #[test]
    fn test_decode_single_element_list() {
        let result = decode(b"l5:helloe").unwrap();

        assert_eq!(
            result,
            BencodeValue::List(vec![BencodeValue::Bytes(b"hello".to_vec())])
        );
    }

    #[test]
    fn test_decode_multiple_element_list() {
        let result = decode(b"l5:helloi52ee").unwrap();

        assert_eq!(
            result,
            BencodeValue::List(vec![
                BencodeValue::Bytes(b"hello".to_vec()),
                BencodeValue::Integer(52),
            ])
        );
    }

    #[test]
    fn test_decode_mixed_list() {
        let result = decode(b"l5:helloi42e4:teste").unwrap();

        assert_eq!(
            result,
            BencodeValue::List(vec![
                BencodeValue::Bytes(b"hello".to_vec()),
                BencodeValue::Integer(42),
                BencodeValue::Bytes(b"test".to_vec()),
            ])
        );
    }

    // --------------------------------------------------
    // DICTIONARY TESTS
    // --------------------------------------------------

    #[test]
    fn test_decode_empty_dictionary() {
        let result = decode(b"de").unwrap();

        assert_eq!(result, BencodeValue::Dictionary(vec![]));
    }

    #[test]
    fn test_decode_single_dictionary_entry() {
        let result = decode(b"d3:foo3:bare").unwrap();

        assert_eq!(
            result,
            BencodeValue::Dictionary(vec![(
                b"foo".to_vec(),
                BencodeValue::Bytes(b"bar".to_vec())
            )])
        );
    }

    #[test]
    fn test_decode_multiple_dictionary_entries() {
        let result = decode(b"d3:bar3:baz3:foo3:bare").unwrap();

        assert_eq!(
            result,
            BencodeValue::Dictionary(vec![
                (b"bar".to_vec(), BencodeValue::Bytes(b"baz".to_vec())),
                (b"foo".to_vec(), BencodeValue::Bytes(b"bar".to_vec()))
            ])
        );
    }

    #[test]
    fn test_decode_dictionary_with_integer() {
        let result = decode(b"d3:fooi52ee").unwrap();

        assert_eq!(
            result,
            BencodeValue::Dictionary(vec![(b"foo".to_vec(), BencodeValue::Integer(52))])
        );
    }

    // --------------------------------------------------
    // NESTED STRUCTURE TESTS
    // --------------------------------------------------

    #[test]
    fn test_decode_nested_list() {
        let result = decode(b"ll5:helloei42ee").unwrap();

        assert_eq!(
            result,
            BencodeValue::List(vec![
                BencodeValue::List(vec![BencodeValue::Bytes(b"hello".to_vec())]),
                BencodeValue::Integer(42)
            ])
        );
    }

    #[test]
    fn test_decode_nested_dictionary() {
        let result = decode(b"d4:infod3:agei30eee").unwrap();

        assert_eq!(
            result,
            BencodeValue::Dictionary(vec![(
                b"info".to_vec(),
                BencodeValue::Dictionary(vec![(b"age".to_vec(), BencodeValue::Integer(30))])
            )])
        );
    }

    #[test]
    fn test_decode_list_containing_dictionary() {
        let result = decode(b"ld3:foo3:bare").unwrap();

        assert_eq!(
            result,
            BencodeValue::List(vec![BencodeValue::Dictionary(vec![(
                b"foo".to_vec(),
                BencodeValue::Bytes(b"bar".to_vec())
            )])])
        );
    }

    // --------------------------------------------------
    // MALFORMED INPUT TESTS
    // --------------------------------------------------

    #[rstest]
    #[case(b"")]
    #[case(b"i")]
    #[case(b"ie")]
    #[case(b"i- e")]
    #[case(b"i03e")]
    #[case(b"i-0e")]
    #[case(b"i9223372036854775808e")]
    #[case(b"5:abc")]
    #[case(b"05:hello")]
    #[case(b":hello")]
    #[case(b"l")]
    #[case(b"l5:hello")]
    #[case(b"d")]
    #[case(b"d3:foo")]
    #[case(b"d3:fooe")]
    #[case(b"x")]
    #[case(b"i52eXYZ")]
    fn test_reject_malformed_input(#[case] input: &[u8]) {
        assert!(
            decode(input).is_err(),
            "Expected decoding to fail for: {:?}",
            input
        );
    }

    // --------------------------------------------------
    // CANONICAL DICTIONARY TESTS
    // --------------------------------------------------

    #[test]
    fn test_validate_canonical_dictionary() {
        let result = decode(b"d3:bar3:baz3:foo3:bare").unwrap();

        assert!(validate_canonical(&result).is_ok());
    }

    #[test]
    fn test_reject_unsorted_dictionary() {
        let result = decode(b"d3:foo3:bar3:bar3:baze").unwrap();

        // Parsing succeeds because the structure is valid.
        assert!(result.is_ok());

        // Canonical validation fails because keys are unsorted.
        assert!(validate_canonical(&result.unwrap()).is_err());
    }

    #[test]
    fn test_reject_duplicate_dictionary_keys() {
        let result = decode(b"d3:foo3:bar3:foo3:baze").unwrap();

        assert!(validate_canonical(&result).is_err());
    }

    #[test]
    fn test_validate_nested_dictionary_ordering() {
        let result = decode(b"d4:infod3:foo3:bare").unwrap();

        assert!(validate_canonical(&result).is_ok());
    }

    #[test]
    fn test_reject_noncanonical_nested_dictionary() {
        let result = decode(b"d4:infod3:foo3:bar3:abc3:defee").unwrap();

        assert!(validate_canonical(&result).is_err());
    }
}
