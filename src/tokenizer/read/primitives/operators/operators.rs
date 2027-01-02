use crate::tokenizer::types::token::{Token};
use crate::tokenizer::types::tokenType::TokenType;
// =================================================================================================

/// Проверяет что байт является одиночным знаком.
pub const fn isSingleChar(byte: u8) -> bool
{
  matches!(byte, 
    b'+' | b'-' | b'*' | b'/' | b'=' | b'%' | b'^' |
    b'>' | b'<' | b'?' | b'!' | b'&' | b'|' | 
    b'(' | b')' | b'{' | b'}' | b'[' | b']' | 
    b':' | b',' | b'.' | b'~'
  )
}

// =================================================================================================

// todo desc
pub const operators: &[(&str, TokenType)] = &[
  // Одиночные математические
  ("+", TokenType::Plus),
  ("-", TokenType::Minus),
  ("*", TokenType::Multiply),
  ("/", TokenType::Divide),
  ("=", TokenType::Equals),
  ("%", TokenType::Modulo),
  ("^", TokenType::Exponent),

  // Двойные математические
  ("++", TokenType::UnaryPlus),
  ("+=", TokenType::PlusEquals),
  ("--", TokenType::UnaryMinus),
  ("-=", TokenType::MinusEquals),
  ("*=", TokenType::MultiplyEquals),
  ("/=", TokenType::DivideEquals),
  ("%=", TokenType::ModuloEquals),
  ("^=", TokenType::ExponentEquals),

  // Логические
  (">", TokenType::GreaterThan),
  ("<", TokenType::LessThan),
  ("!", TokenType::Not),
  (">=", TokenType::GreaterThanOrEquals),
  ("<=", TokenType::LessThanOrEquals),
  ("!=", TokenType::NotEquals),
  ("&", TokenType::Joint),
  ("|", TokenType::Inclusion),
  ("?", TokenType::Question),

  // Скобки
  ("(", TokenType::CircleBracketBegin),
  (")", TokenType::CircleBracketEnd),
  ("[", TokenType::SquareBracketBegin),
  ("]", TokenType::SquareBracketEnd),
  ("{", TokenType::FigureBracketBegin),
  ("}", TokenType::FigureBracketEnd),

  // Прочее
  (":", TokenType::Colon),
  (":=", TokenType::Creation),
  ("->", TokenType::Pointer),
  ("~", TokenType::Tilde),
  ("~~", TokenType::DoubleTilde),
  (",", TokenType::Comma),
  (".", TokenType::Dot)
];

/// Читает `buffer` по `index` и так находит `Token` двойного или одиночного оператора.
pub fn getOperator(buffer: &[u8], index: &mut usize, bufferLength: usize) -> Token
{
  // Ищем паттерн
  let mut best: Option<(usize, TokenType, usize)> = None;
  for (pattern, tokenType) in operators.iter()
  {
    let byte1: u8 = buffer[*index];
    let mut byte2: u8 = 0;
    let mut endIndex: usize = *index + 1; // Для одиночного знака.

    let patternLength: usize = pattern.len();
    
    // Второй знак пары берётся только вплотную к первому.
    //
    // Пробелы в RTS стираются, но между двумя знаками они значимы: `!=` — один оператор,
    // `! =` — два; `a - -b` — бинарный минус и унарный, а не `--`.
    // Отдельный токен для пробела не нужен: два раздельных оператора и есть информация о нём.
    if patternLength == 2
    {
      let nextIndex: usize = *index + 1;
      if nextIndex < bufferLength && isSingleChar(buffer[nextIndex])
      {
        byte2 = buffer[nextIndex];
        endIndex = nextIndex + 1;
      }
    }

    //
    let bytes: &[u8] = if patternLength == 2 {
      &[byte1, byte2]
    } else {
      &[byte1]
    };

    //
    if bytes == pattern.as_bytes()
    {
      match best
      {
        Some((bestLength, _, _)) if patternLength <= bestLength => {} // keep the longer one.
        _ => best = Some((patternLength, *tokenType, endIndex))
      }
    }
  }

  // result.
  if let Some((_length, tokenType, endIndex)) = best {
    *index = endIndex;
    return Token::newEmpty(tokenType);
  }
  Token::newEmpty(TokenType::None)
}

// =================================================================================================
