use crate::tokenizer::read::primitives::numbers::{getNumber, isFloatDotStart};
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
// =================================================================================================

// todo desc
#[test]
fn value() -> ()
{
  for (input, expectedType, expectedValue) in [
    // UInt
    ("0", TokenType::UInt, "0"),
    ("1", TokenType::UInt, "1"),
    ("1234567890", TokenType::UInt, "1234567890"),
    
    // Int
    ("-0", TokenType::Int, "-0"),
    ("-1", TokenType::Int, "-1"),
    ("-987654321", TokenType::Int, "-987654321"),
    
    // UFloat
    ("3.14", TokenType::UFloat, "3.14"),
    ("0.0", TokenType::UFloat, "0.0"),
    ("3.", TokenType::UFloat, "3.0"),
    (".14", TokenType::UFloat, "0.14"),
    (".0", TokenType::UFloat, "0.0"),
    (".", TokenType::UFloat, "0.0"),
    
    // Float
    ("-14.3", TokenType::Float, "-14.3"),
    ("-2.5", TokenType::Float, "-2.5"),
    ("-.5", TokenType::Float, "-0.5"),
    ("-.", TokenType::Float, "-0.0")
  ] 
  {
    let buffer: &[u8] = input.as_bytes();
    let bufferLength: usize = buffer.len();
    let mut index: usize = 0;
    let token: Token = getNumber(buffer, &mut index, bufferLength)
      .unwrap_or_else(|| panic!("getNumber returned None for '{}'", input));

    let tokenType: String = token.getDataType().to_string();
    let expectedTypeStr: String = expectedType.to_string();
    assert_eq!(tokenType, expectedTypeStr,
               "For '{}' expected type {}, got {}", input, expectedTypeStr, tokenType);
    let tokenData: String = token.getData().toString().unwrap_or_default();
    assert_eq!(tokenData, expectedValue,
               "For '{}' expected '{}', got '{}'", input, expectedValue, tokenData);
    assert_eq!(index, bufferLength, "Index did not reach the end for '{}'", input);
  }
}

// =================================================================================================

///todo desc
#[test]
fn floatDotStart() -> ()
{
  assert!(isFloatDotStart(b".", 0, 1));
  assert!(isFloatDotStart(b".0", 0, 2));
  assert!(isFloatDotStart(b".14", 0, 3));
  assert!(isFloatDotStart(b".+", 0, 2));
  assert!(!isFloatDotStart(b".field", 0, 6));
  assert!(!isFloatDotStart(b"._x", 0, 3));
  assert!(!isFloatDotStart(b"a", 0, 1));
}

// =================================================================================================

// todo desk
#[test]
fn index() -> ()
{
  for (input, expectedType, expectedValue, expectedIndex) in [
    ("123 ", TokenType::UInt, "123", 3),
    ("-42x", TokenType::Int, "-42", 3),
    ("3.14+", TokenType::UFloat, "3.14", 4),
    ("-5.5abc", TokenType::Float, "-5.5", 4),
    ("100500\n", TokenType::UInt, "100500", 6)
  ] 
  {
    let buffer: &[u8] = input.as_bytes();
    let bufferLength: usize = buffer.len();
    let mut index: usize = 0;
    let token: Token = getNumber(buffer, &mut index, bufferLength)
      .unwrap_or_else(|| panic!("getNumber returned None for '{}'", input));

    //
    let tokenType: String = token.getDataType().to_string();
    let expectedType: String = expectedType.to_string();
    assert_eq!(
      tokenType,
      expectedType,
      "For '{}' type {} was expected, got {}",
      input,
      expectedType,
      tokenType
    );

    //
    let tokenData: String = token.getData().toString().unwrap_or_default();
    assert_eq!(
      tokenData,
      expectedValue,
      "For '{}' value '{}' was expected, got '{}'",
      input,
      expectedValue,
      tokenData
    );

    //
    assert_eq!(
      index, expectedIndex,
      "For '{}' index should stop at {}, but stopped at {}",
      input, expectedIndex, index
    );
  }
  //
}

// =================================================================================================

// todo desk
#[test]
fn exponential() -> ()
{
  for (input, expectedType, expectedValue, expectedIndex) in [
    ("1e3", TokenType::UFloat, "1000.0", 3),
    ("1.5e-2", TokenType::UFloat, "0.015", 6),
    ("-3.14e+10", TokenType::Float, "-31400000000.0", 9),
    ("0e0", TokenType::UFloat, "0.0", 3),
    ("-1E-5", TokenType::Float, "-1e-5", 5),
    ("2e+5", TokenType::UFloat, "200000.0", 4),
    ("10e-1", TokenType::UFloat, "1.0", 5)
  ] 
  {
    let buffer: &[u8] = input.as_bytes();
    let bufferLength: usize = buffer.len();
    let mut index: usize = 0;

    let token: Token = getNumber(buffer, &mut index, bufferLength)
      .unwrap_or_else(|| panic!("getNumber returned None for '{}'", input));

    //
    let tokenType: String = token.getDataType().to_string();
    let expectedType: String = expectedType.to_string();
    assert_eq!(
      tokenType,
      expectedType,
      "For '{}' the type {} was expected, {} was received",
      input,
      expectedType,
      tokenType
    );

    //
    let tokenData: String = token.getData().toString().unwrap_or_default();
    assert_eq!(
      tokenData,
      expectedValue,
      "For '{}' the value '{}' was expected, '{}' was received",
      input,
      expectedValue,
      tokenData
    );

    //
    assert_eq!(
      index,
      expectedIndex,
      "For '{}' the index should stop at {}, but stopped at {}",
      input,
      expectedIndex,
      index
    );
  }
}

// =================================================================================================
