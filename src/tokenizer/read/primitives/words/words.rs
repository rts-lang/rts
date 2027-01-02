use crate::tokenizer::read::primitives::numbers::isDigit;
use crate::tokenizer::read::primitives::skipWhitespaceBytes;
use crate::tokenizer::types::token::{Token};
use crate::tokenizer::types::tokenType::TokenType;
// =================================================================================================

/// Проверяет что байт является буквой `a-z` / `A-Z`.
pub const fn isLetter(byte: u8) -> bool
{
  (byte|32) >= b'a' && (byte|32) <= b'z'
}

// =================================================================================================

/// Читает `buffer` по `index` и так находит `Token` слова;
///
/// Здесь сразу находятся зарезервированные языком слова.
pub fn getWord(buffer: &[u8], index: &mut usize, bufferLength: usize) -> Token
{
  let mut savedIndex: usize = *index; // Index buffer.
  let mut result: String = String::from(buffer[savedIndex] as char);
  savedIndex += 1;
  let mut isLink: bool = false;

  let mut currentByte: u8; // Текущий символ.
  while savedIndex < bufferLength
  {
    currentByte = buffer[savedIndex]; // Значение текущего символа.

    // Пропуск пустот;
    // В языке нет наводящих слов статуса — поэтому не будет `let a`.
    if currentByte == b' ' || currentByte == b'\t'
    {
      savedIndex += 1;
      continue;
    }
    
    if isLink && currentByte == b'['
    { // Динамический сегмент `a.[выражение]`: читаем до парной `]` целиком,
      // вместе с пробелами, операторами и строками внутри.
      // Незакрытая `[` на строке не читается как сегмент: ссылка остаётся как была.
      let mut depth: usize = 0;
      let mut readIndex: usize = savedIndex;
      while readIndex < bufferLength && buffer[readIndex] != b'\n'
      {
        if buffer[readIndex] == b'[' {
          depth += 1;
        } else 
        if buffer[readIndex] == b']'
        {
          depth -= 1;
          if depth == 0 {
            break;
          }
        }
        readIndex += 1;
      }
      if readIndex < bufferLength && buffer[readIndex] == b']' && depth == 0
      {
        result.push_str(&String::from_utf8_lossy(&buffer[savedIndex..=readIndex]));
        savedIndex = readIndex + 1;
        continue;
      }
    }

    if (isDigit(currentByte) || currentByte == b'.') || // Либо число, либо `.` как ссылка.
      (isLink && (currentByte == b'[' || currentByte == b']')) // В случае ссылки мы можем читать динамические `[]`.
    {
      result.push(currentByte as char);
      savedIndex += 1;
      if currentByte == b'.'
      { // Только если есть `.` то мы знаем, что это ссылка.
        isLink = true;
      }

      // Пропуск пустот;
      // Перенос строки допустим только после `.`: это оператор в конце строки,
      // выражение не завершено (`a.\n  b`, `a.\n  0`). Без оператора строка завершена (`a.0\nb`).
      let mut temp: usize = savedIndex;
      let whitespace: &[u8] = if currentByte == b'.' { b" \t\n" } else { b" \t" };
      skipWhitespaceBytes(buffer, &mut temp, bufferLength, whitespace);
      // После `.` можно продолжить и буквой (`a.b`), и цифрой (`a.0` / `a.\n0`)
      if temp < bufferLength && (isLetter(buffer[temp]) || isDigit(buffer[temp])) {
        savedIndex = temp;
      }
    } else
    {
      if isLetter(currentByte)
      {
        result.push(currentByte as char);
        savedIndex += 1;
      } else {
        break;
      }
      //
    }
  }

  *index = savedIndex;

  //
  if isLink
  { // Ссылка.
    Token::new(TokenType::Link, result)
  } else
  { // Обычное или ключевое слово.
    //
    // Ключевые слова здесь только значения: `True`, `False` и `None`.
    // Имена типов (`String`, `U8`, `Any` и так далее) — это обычные слова,
    // их читает парсер: по скобке он понимает, что это вызов,
    // а по реестру примитивов — что это имя типа.
    match result.as_str()
    {
      "True" => Token::new(TokenType::True, result),
      "False" => Token::new(TokenType::False, result),
      "None" => Token::newEmpty(TokenType::None),
      _ => Token::new(TokenType::Word, result)
    }
  }
  //
}

// =================================================================================================
