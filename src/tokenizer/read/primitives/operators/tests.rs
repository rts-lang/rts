use crate::tokenizer::read::primitives::operators::{getOperator, operators};
use crate::tokenizer::types::token::{Token};
use crate::tokenizer::types::tokenType::TokenType;
// =================================================================================================

// todo desk
#[test]
fn value() -> ()
{
  for (pat, expectedType) in operators.iter() 
  {
    let buffer: &[u8] = pat.as_bytes();
    let bufferLength: usize = buffer.len();
    let mut index: usize = 0;
    let token: Token = getOperator(buffer, &mut index, bufferLength);

    //
    let tokenType: String = token.getDataType().to_string();
    let expectedType: String = expectedType.to_string();
    assert_eq!(
      tokenType,
      expectedType,
      "For '{}' type {} was expected, got {}",
      pat,
      expectedType,
      tokenType
    );

    // For operators, the value is always empty.
    let tokenData: String = token.getData().toString().unwrap_or_default();
    assert_eq!(
      tokenData,
      "",
      "Operator '{}' should have an empty value, got '{}'",
      pat,
      tokenData
    );

    //
    assert_eq!(
      index, bufferLength,
      "Index for '{}' should advance by {} (string length), stopped at {}",
      pat, bufferLength, index
    );
  }
  //
}

// =================================================================================================

// todo desk
#[test]
fn index() -> ()
{
  for (input, expectedType, expectedIndex) in [
    ("+ 1", TokenType::Plus, 1),
    /* todo Может плохо работать с #85, нужен контроль
    ("++x", TokenType::UnaryPlus, 2),
    ("-=abc", TokenType::MinusEquals, 2),
    */
    ("!=   ", TokenType::NotEquals, 2),
    ("->7", TokenType::Pointer, 2),
    ("~~ ", TokenType::DoubleTilde, 2),
    ("...", TokenType::Dot, 1)
  ] 
  {
    let buffer: &[u8] = input.as_bytes();
    let bufferLength: usize = buffer.len();
    let mut index: usize = 0;
    let token: Token = getOperator(buffer, &mut index, bufferLength);

    //
    let tokenType: String = token.getDataType().to_string();
    let expectedType: String = expectedType.to_string();
    assert_eq!(
      tokenType,
      expectedType,
      "For '{}' the expected type was {}, got {}",
      input,
      expectedType,
      tokenType
    );

    // For operators, the value is always empty.
    let tokenData: String = token.getData().toString().unwrap_or_default();
    assert_eq!(
      tokenData,
      "",
      "Operator '{}' must have an empty value, got '{}'",
      input,
      tokenData
    );

    // 
    assert_eq!(
      index, expectedIndex,
      "For '{}' the index should stop at {}, but stopped at {}",
      input, expectedIndex, index
    );
  }
  //
}

// =================================================================================================
