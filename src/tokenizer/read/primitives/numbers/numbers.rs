use crate::tokenizer::read::primitives::skipWhitespaceBytes;
use crate::tokenizer::read::primitives::words::isLetter;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
// =================================================================================================

/// Проверяет, что байт является цифрой.
pub const fn isDigit(byte: u8) -> bool
{
  byte >= b'0' && byte <= b'9'
}

// =================================================================================================

/// Точка может начинать float-примитив (`.1`, `.`), а не только быть
/// оператором member-access (`obj.field`).
///
/// Числовая точка: после опциональных пробелов идёт цифра,
/// либо это `голая` точка (конец буфера / не буква и не `_`).
pub fn isFloatDotStart(buffer: &[u8], index: usize, bufferLength: usize) -> bool
{
  if index >= bufferLength || buffer[index] != b'.' {
    return false;
  }

  let mut temp: usize = index + 1;
  skipWhitespaceBytes(buffer, &mut temp, bufferLength, b" \t");

  // `.1`, `. 14`.
  if temp < bufferLength && isDigit(buffer[temp]) {
    return true;
  }

  // Голая `.` = `0.0` — не member access (после точки не идентификатор).
  if temp >= bufferLength {
    return true;
  }

  let next: u8 = buffer[temp];
  // Буква / `_` ⟶ member access (`a.b`), иначе числовой ноль.
  !(next == b'_' || isLetter(next))
}

// =================================================================================================

/// Проходит `buffer` по `index` и так находит `Token` числа:
/// 
/// - `UInt`: беззнаковое число;
/// 
/// - `Int`: знаковое число;
/// 
/// - `UFloat`: беззнаковое дробное число;
/// 
/// - `Float`: знаковое дробное число.
///
/// Здесь нет `Complex` и `Rational` так как это платформо-зависимые вещи и должны быть
/// реализованы отдельно.
//
// todo Однако синтаксис `Complex` и `Rational` можно рассматривать в будущем.
///
/// Число здесь набор цифр, а также определённых знаков для отрицательного и дробного числа.
pub fn getNumber(buffer: &[u8], index: &mut usize, bufferLength: usize) -> Option<Token>
{
  let mut savedIndex: usize = *index; // Index buffer.
  let mut result: String = String::new();

  let mut hasDot: bool = false; // Dot check.
  let mut negative: bool = false; // Negative check.
  let mut hasExponential: bool = false; // `e`, `e+`, `e-`.
  let mut hasDigit: bool = false;

  let mut currentByte: u8; // Текущий символ.
  while savedIndex < bufferLength
  {
    currentByte = buffer[savedIndex]; // Значение текущего символа.
    
    if currentByte == b' ' || currentByte == b'\t'
    { // Внутренние пробелы (`12 34 . 20`) — ок;
      // Хвостовые (`123 `) не трогаем — их забирает токенайзер между токенами.
      let mut temp: usize = savedIndex + 1;
      skipWhitespaceBytes(buffer, &mut temp, bufferLength, b" \t");
      if temp < bufferLength
      {
        let next: u8 = buffer[temp];
        let canContinue: bool = isDigit(next)
          || (next == b'.' && !hasDot)
          || (!hasExponential && (next == b'e' || next == b'E'));
        if canContinue
        {
          savedIndex = temp;
          continue;
        }
      }
      break;
    }

    if !negative && buffer[*index] == b'-'
    { // `Int`/`Float`
      // Логика тут простая — токенайзер должен вложить минус в число, потому что он рядом.
      // Любое алгебраическое выражение будь то `10-20` — всегда `-20` общая сущность.
      // Поэтому и раскрывается потом как: `10+(-20)`. Поэтому если минус перед числом —
      // он обязательно должен быть втянут в него. Поэтому для чисел он всегда унарный;
      // Для выражений: `a-b` он будет уже бинарный т.к. там логика парсера идет.
      // Т.е. — бинарный минус это когда ты не можешь применить его без парсера.
      result.push(currentByte as char);
      negative = true;
      savedIndex += 1;

      // Пропуск пустот.
      let mut temp: usize = savedIndex;
      skipWhitespaceBytes(buffer, &mut temp, bufferLength, b" \t\n");
      
      //
      if temp < bufferLength && (isDigit(buffer[temp]) || isFloatDotStart(buffer, temp, bufferLength)) {
        savedIndex = temp;
      } else {
        return None; // Это было не число.
      }
    } else
    if isDigit(currentByte)
    { // `UInt`.
      result.push(currentByte as char);
      hasDigit = true;
      savedIndex += 1;
    } else
    if currentByte == b'.' && !hasDot
    { // `UFloat`.

      // Нужно, чтобы читать: `12 34 . 20` и `0.\n10` ⟶ `0.10`.
      let mut temp: usize = savedIndex + 1;
      skipWhitespaceBytes(buffer, &mut temp, bufferLength, b" \t\n");
      let hasDigitAfterDot: bool = temp < bufferLength && isDigit(buffer[temp]);

      //
      if hasDigit || hasDigitAfterDot || isFloatDotStart(buffer, savedIndex, bufferLength)
      {
        hasDot = true;
        result.push(currentByte as char);
        savedIndex += 1;
        if hasDigitAfterDot {
          savedIndex = temp;
        }
      } else {
        break;
      }
    } else
    if !hasExponential && (currentByte == b'e' || currentByte == b'E')
    { // Это должно быть `float`, без повторений `E`.
      if !hasDigit && !hasDot {
        break;
      }

      //
      hasExponential = true;
      result.push(currentByte as char);
      savedIndex += 1;
      hasDot = true; // Если будет `integer` — то станет от этого `float`.

      // Нужно, чтобы читать: `12 34 e + 2`.
      let mut temp: usize = savedIndex;
      skipWhitespaceBytes(buffer, &mut temp, bufferLength, b" \t");
      if temp < bufferLength && (buffer[temp] == b'+' || buffer[temp] == b'-') {
        result.push(buffer[temp] as char);
        savedIndex = temp + 1;
      }
    } else {
      break;
    }
  }

  if result.is_empty() || result == "-" {
    return None;
  }

  // `.` / `-.` — f64::parse не принимает одиночную точку.
  if hasDot && !hasDigit
  {
    result = if negative {
      String::from("-0.0")
    } else {
      String::from("0.0")
    };
  }

  // Каноническая запись через `{:?}`.
  // 
  // Например, для `f64`:
  //
  // - `0.0` ⟶ `0.0`;
  //
  // - `3.` ⟶ `3.0`;
  //
  // - `.5` ⟶ `0.5`;
  //
  // - `1e3` ⟶ `1000.0`;
  //
  // - `1e20` ⟶ `1e20`.
  //
  // Точка всегда сохраняется для целых `float`,
  // `e`-нотация — только для больших/маленьких чисел.
  //
  // Раньше использовался `to_string()`, который выкидывал точку/`e` для целых
  // `float`: `1.0` ⟶ `1`. Из-за этого `data` переставал рассматриваться как
  // `Float`/`UFloat` при новом чтении токенайзера.
  if hasDot
  {
    if let Ok(v) = result.parse::<f64>()
    {
      result = format!("{:?}", v);
    }
  }

  *index = savedIndex;

  // Next return.
  Some(
    match (hasDot, negative)
    { // `dot`, `negative`.
      (true, true)  => Token::new( TokenType::Float,  result ),
      (true, false) => Token::new( TokenType::UFloat, result ),
      (false, true) => Token::new( TokenType::Int,    result ),
      _             => Token::new( TokenType::UInt,   result )
    }
  )
  //
}

// =================================================================================================
