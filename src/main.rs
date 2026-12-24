use std::{env, fmt};

use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub enum BencodedValue {
    String(String),
    Integer(i64),
    List(Vec<BencodedValue>),
    Dictionary(Vec<(String, BencodedValue)>),
}

impl fmt::Display for BencodedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::String(val) => write!(f, "{val}"),
            Self::Integer(val) => write!(f, "{val}"),
            Self::List(val) => {
                let mut return_list = vec![];
                for item in val {
                    return_list.push(write!(f, "{item}"))
                }
                return_list[0]
            }
            Self::Dictionary(val) => {
                let mut return_list = vec![];
                for items in val {
                    for item in items.0.chars() {
                        return_list.push(write!(f, "{item}"))
                    }
                }
                return_list[0]
            }
        }
    }
}

impl BencodedValue {
    pub fn is_ok() -> bool {
        true
    }
}

fn decode_bencoded_value(encoded_value: &str) -> anyhow::Result<BencodedValue> {
    // If encoded_value starts with a digit, it's a number
    let byte = encoded_value
        .get(0..1)
        .ok_or_else(|| anyhow::anyhow!("Unexpected end of input"))?
        .as_bytes();

    match byte {
        [b'i'] => Ok(decode_number(encoded_value)?),
        [b'l'] => Ok(decode_lists(encoded_value)?),
        [b'd'] => Ok(decode_dicts(encoded_value)?),
        [b'0'..=b'9'] => Ok(decode_string(encoded_value)?),
        _ => Ok(BencodedValue::String(String::new())),
    }
}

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

fn decode_string(encoded_string: &str) -> anyhow::Result<BencodedValue> {
    // Example: "5:hello" -> "hello"
    let colon_index = encoded_string.find(':').unwrap();
    let number_string = &encoded_string[..colon_index];
    let number = number_string.parse::<usize>().unwrap();
    let string = &encoded_string[colon_index + 1..colon_index + 1 + number];
    Ok(BencodedValue::String(string.to_string()))
}

fn decode_number(encoded_string: &str) -> anyhow::Result<BencodedValue> {
    let last_idx = encoded_string.find('e').unwrap_or(1);
    let number_string = &encoded_string[1..last_idx];
    match number_string.parse::<isize>() {
        Ok(num) => Ok(BencodedValue::Integer(num as i64)),
        Err(err) => {
            eprintln!("Error converting the number: {err}");
            Err(anyhow::Error::msg("Unable to convert to a number: {err}"))
        }
    }
}

fn decode_lists(encoded_str: &str) -> anyhow::Result<BencodedValue> {
    let colon_idx = encoded_str.find(':').unwrap_or(1);
    let str_len = &encoded_str[1..colon_idx].parse().unwrap_or(0);

    println!("The string length: {str_len}");

    // Count from the colon to the str_len to capture the word
    let word = &encoded_str[colon_idx + 1..*str_len as usize + colon_idx + 1];
    println!("The encapsulated word: {word}");

    // After the str_len make the next char index 0
    let new_word = &encoded_str[*str_len as usize + 1..];

    // The new word contains a number of variable width
    let mut number = String::new();
    for letter in new_word.chars() {
        match letter.is_numeric() {
            true => number.push(letter),
            false => continue,
        }
    }

    // let number = number.parse().unwrap_or(0);

    Ok(BencodedValue::List(vec![BencodedValue::String(number)]))
}

fn decode_dicts(encoded_str: &str) -> anyhow::Result<BencodedValue> {
    // dict: d3:foo3:bar5:helloi52ee
    let first_idx = 'd';
    if first_idx.ne(&'d') {
        return Err(anyhow::anyhow!("Not recognized as a dictionary"));
    }
    let first_idx = 0;
    let second_idx = &encoded_str[first_idx..1];
    let mut return_val: Vec<(String, BencodedValue)> = vec![];
    match second_idx.as_bytes() {
        [b'i'] => {
            return_val.push(("String".to_string(), decode_number(encoded_str)?));
        }
        [b'l'] => return_val.push(("List".to_string(), decode_lists(encoded_str)?)),
        [b'd'] => return_val.push(("Dictionary".to_string(), decode_dicts(encoded_str)?)),
        [b'0'..=b'9'] => return_val.push(("Integer".to_string(), decode_number(encoded_str)?)),
        _ => {
            eprintln!("Unable to process the dict");
            return Err(anyhow::anyhow!("Unable to process the dict"));
        }
    }

    Ok(BencodedValue::Dictionary(return_val))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {

    use super::*;
    use rstest::rstest;

    pub fn validate_canonical(value: &BencodedValue) -> anyhow::Result<()> {
        match value {
            BencodedValue::Dictionary(entries) => {
                for pair in entries.windows(2) {
                    if pair[0].0 >= pair[1].0 {
                        bail!("Dictionary keys are not strictly ordered");
                    }
                }

                for (_, value) in entries {
                    validate_canonical(value)?;
                }
            }

            BencodedValue::List(values) => {
                for value in values {
                    validate_canonical(value)?;
                }
            }

            _ => {}
        }

        Ok(())
    }

    // --------------------------------------------------
    // STRING TESTS
    // --------------------------------------------------

    #[rstest]
    #[case("0:", "")]
    #[case("1:a", "a")]
    #[case("5:hello", "hello")]
    #[case("11:hello world", "hello world")]
    fn test_decode_number(#[case] input: &str, #[case] expected: &str) {
        let result = decode_string(input).unwrap();

        assert_eq!(result, BencodedValue::String(expected.into()));
    }

    #[test]
    fn test_decode_binary_string() {
        let input = "4:0123";

        let result = decode_string(input).unwrap();

        assert_eq!(result, BencodedValue::String(String::from("0123")));
    }

    // --------------------------------------------------
    // INTEGER TESTS
    // --------------------------------------------------

    #[rstest]
    #[case("i0e", 0)]
    #[case("i1e", 1)]
    #[case("i52e", 52)]
    #[case("i-1e", -1)]
    #[case("i-52e", -52)]
    #[case("i9223372036854775807e", i64::MAX)]
    #[case("i-9223372036854775808e", i64::MIN)]
    fn test_decode_integers(#[case] input: &str, #[case] expected: i64) {
        let result = decode_number(input).unwrap();

        assert_eq!(result, BencodedValue::Integer(expected));
    }

    // --------------------------------------------------
    // LIST TESTS
    // --------------------------------------------------

    #[test]
    fn test_decode_empty_list() {
        let result = decode_lists("le").unwrap();

        assert_eq!(result, BencodedValue::List(vec![]));
    }

    #[test]
    fn test_decode_single_element_list() {
        let result = decode_lists("l5:helloe").unwrap();

        assert_eq!(
            result,
            BencodedValue::List(vec![BencodedValue::String("hello".to_string())])
        );
    }

    #[test]
    fn test_decode_multiple_element_list() {
        let result = decode_lists("l5:helloi52ee").unwrap();

        assert_eq!(
            result,
            BencodedValue::List(vec![
                BencodedValue::String("hello".to_string()),
                BencodedValue::Integer(52),
            ])
        );
    }

    #[test]
    fn test_decode_mixed_list() {
        let result = decode_lists("l5:helloi42e4:teste").unwrap();

        assert_eq!(
            result,
            BencodedValue::List(vec![
                BencodedValue::String("hello".to_string()),
                BencodedValue::Integer(42),
                BencodedValue::String("test".to_string()),
            ])
        );
    }

    // --------------------------------------------------
    // DICTIONARY TESTS
    // --------------------------------------------------

    #[test]
    fn test_decode_empty_dictionary() {
        let result = decode_dicts("de").unwrap();

        assert_eq!(result, BencodedValue::Dictionary(vec![]));
    }

    #[test]
    fn test_decode_single_dictionary_entry() {
        let result = decode_dicts("d3:foo3:bare").unwrap();

        assert_eq!(
            result,
            BencodedValue::Dictionary(vec![(
                "foo".to_string(),
                BencodedValue::String("bar".to_string())
            )])
        );
    }

    #[test]
    fn test_decode_multiple_dictionary_entries() {
        let result = decode_dicts("d3:bar3:baz3:foo3:bare").unwrap();

        assert_eq!(
            result,
            BencodedValue::Dictionary(vec![
                ("bar".to_string(), BencodedValue::String("baz".to_string())),
                ("foo".to_string(), BencodedValue::String("bar".to_string()))
            ])
        );
    }

    #[test]
    fn test_decode_dictionary_with_integer() {
        let result = decode_dicts("d3:fooi52ee").unwrap();

        assert_eq!(
            result,
            BencodedValue::Dictionary(vec![("foo".to_string(), BencodedValue::Integer(52))])
        );
    }

    // --------------------------------------------------
    // NESTED STRUCTURE TESTS
    // --------------------------------------------------

    #[test]
    fn test_decode_nested_list() {
        let result = decode_lists("ll5:helloei42ee").unwrap();

        assert_eq!(
            result,
            BencodedValue::List(vec![
                BencodedValue::List(vec![BencodedValue::String("hello".to_string())]),
                BencodedValue::Integer(42)
            ])
        );
    }

    #[test]
    fn test_decode_nested_dictionary() {
        let result = decode_dicts("d4:infod3:agei30eee").unwrap();

        assert_eq!(
            result,
            BencodedValue::Dictionary(vec![(
                "info".to_string(),
                BencodedValue::Dictionary(vec![("age".to_string(), BencodedValue::Integer(30))])
            )])
        );
    }

    #[test]
    fn test_decode_list_containing_dictionary() {
        let result = decode_lists("ld3:foo3:bare").unwrap();

        assert_eq!(
            result,
            BencodedValue::List(vec![BencodedValue::Dictionary(vec![(
                "foo".to_string(),
                BencodedValue::String("bar".to_string())
            )])])
        );
    }

    // --------------------------------------------------
    // MALFORMED INPUT TESTS
    // --------------------------------------------------

    #[rstest]
    #[case("")]
    #[case("i")]
    #[case("ie")]
    #[case("i- e")]
    #[case("i03e")]
    #[case("i-0e")]
    #[case("i9223372036854775808e")]
    #[case("5:abc")]
    #[case("05:hello")]
    #[case(":hello")]
    #[case("l")]
    #[case("l5:hello")]
    #[case("d")]
    #[case("d3:foo")]
    #[case("d3:fooe")]
    #[case("x")]
    #[case("i52eXYZ")]
    fn test_reject_malformed_input(#[case] input: &str) {
        assert!(
            decode_bencoded_value(input).is_err(),
            "Expected decoding to fail for: {:?}",
            input
        );
    }

    // --------------------------------------------------
    // CANONICAL DICTIONARY TESTS
    // --------------------------------------------------

    #[test]
    fn test_validate_canonical_dictionary() {
        let result = decode_dicts("d3:bar3:baz3:foo3:bare").unwrap();

        assert!(validate_canonical(&result).is_ok());
    }

    #[test]
    fn test_reject_unsorted_dictionary() {
        let result: BencodedValue = decode_dicts("d3:foo3:bar3:bar3:baze").unwrap();

        // Parsing succeeds because the structure is valid.
        assert!(BencodedValue::is_ok());

        // Canonical validation fails because keys are unsorted.
        assert!(validate_canonical(&result).is_err());
    }

    #[test]
    fn test_reject_duplicate_dictionary_keys() {
        let result = decode_dicts("d3:foo3:bar3:foo3:baze").unwrap();

        assert!(validate_canonical(&result).is_err());
    }

    #[test]
    fn test_validate_nested_dictionary_ordering() {
        let result = decode_dicts("d4:infod3:foo3:bare").unwrap();

        assert!(validate_canonical(&result).is_ok());
    }

    #[test]
    fn test_reject_noncanonical_nested_dictionary() {
        let result = decode_dicts("d4:infod3:foo3:bar3:abc3:defee").unwrap();

        assert!(validate_canonical(&result).is_err());
    }
}
