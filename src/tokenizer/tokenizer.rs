use std::sync::{Arc, RwLock};
use crate::tokenizer::read::primitives::comments::{deleteComment};
use crate::tokenizer::read::primitives::numbers::{getNumber, isDigit, isFloatDotStart};
use crate::tokenizer::read::primitives::operators::{getOperator, isSingleChar};
use crate::tokenizer::read::primitives::quotes::getQuotes;
use crate::tokenizer::read::primitives::words::{getWord, isLetter};
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
// =================================================================================================

/// Вспомогательный макрос для добавления токенов start/end.
#[cfg(feature = "analyzer")]
fn pushLineToken(token: &mut Token, lineTokens: &mut Vec<Token>, start: usize, end: usize)
{
  token.start = start;
  token.end = end;
  lineTokens.push(token.clone());
}

// =================================================================================================

/// Забирает все токены из `lineTokens`, создаёт из них `Line` и добавляет в `linesLinks`;
///
/// Если токенов нет — ничего не делает.
fn pushLineFromTokens(
  lineTokens: &mut Vec<Token>,
  innerLines: Option< Vec< Arc<RwLock<Line>> > >,
  linesLinks: &mut Vec< Arc<RwLock<Line>> >
)
{
  let tokens: Vec<Token> = std::mem::take(lineTokens); // Пустой вектор для следующей.
  if !tokens.is_empty()
  {
    linesLinks.push(
      Arc::new(RwLock::new(Line {
        tokens: Some(tokens),
        lines: innerLines
      })
    ));
    //
  }
}

// =================================================================================================

// todo desc — вспомогательная func.
fn addSingleCharToken(
  buffer: &[u8],
  index: &mut usize,
  bufferLength: usize,
  lineTokens: &mut Vec<Token>
) -> ()
{
  #[cfg(feature = "analyzer")]
  {
    let start: usize = *index;
    let mut token: Token = getOperator(buffer, index, bufferLength);
    pushLineToken(&mut token, lineTokens, start, *index);
  }
  #[cfg(not(feature = "analyzer"))]
  {
    let token: Token = getOperator(buffer, index, bufferLength);
    lineTokens.push(token);
  }
}

// =================================================================================================

/// Обертка для простоты использования чтения токенайзера.
pub fn readTokensSimple(buffer: &mut Vec<u8>) -> Vec< Arc<RwLock<Line>> >
{
  // Требуем обязательно \n в конце для правильного чтения;
  if buffer.last() != Some(&b'\n') {
    buffer.push(b'\n');
  }

  readTokens(buffer, 0).0
}

/// Основная функция для чтения токенов и получения чистых линий из них;
/// Токены в этот момент не только сгруппированы в линии, но и имеют
/// предварительные базовые типы данных
/// 
/// **Параметры:**
///
/// - `buffer`: Байты для чтения;
///
/// - `index`: Основной индекс чтения;
pub(super) fn readTokens(
  buffer: &Vec<u8>,
  mut index: usize
) -> (Vec<Arc<RwLock<Line>>>, usize) // Возвращаем линии и новый индекс.
{
  let bufferLength: usize = buffer.len(); // Размер буфера байтов.
  let mut lineTokens: Vec<Token> = Vec::new(); // Прочитанные токены текущей линии.

  let mut linesLinks: Vec< Arc<RwLock<Line>> > = Vec::new(); // Ссылки на готовые линии.

  let mut byte: u8;
  while index < bufferLength
  { // Читаем байты.
    byte = buffer[index]; // Текущий байт.

    // Смотрим, является ли это endline.
    if byte == b'\n' || byte == b';'
    { // Проверяем: если последний токен — оператор, выражение не завершено; #85
      let isContinuation: bool = lineTokens.last()
        .is_some_and(|token: &Token| token.getDataType().isContinuationOperator());

      if isContinuation
      { // Перенос строки — просто пропускаем \n, чтение продолжается.
        index += 1;
      } else
      { // Действительно конец строки — вкладываем возможные скобки.

        // Добавляем новую линию.
        pushLineFromTokens(&mut lineTokens, None, &mut linesLinks);

        index += 1;
      }
    } else
    if byte == b'('
    { // Группировка выражения — как раньше, через `Token.lines`.
      index += 1; // Пропускаем открывающую скобку.
      
      // Возвращаем полученные линии и новый индекс.
      //
      // `readTokens` уже съел закрывающую `)` (ветка `close` ⟶ `index+=1`; `break`).
      // Повторный `skip` здесь ломает вложенность: `println(type(x))` —
      // внутренний вызов забирает `)` от type, этот `skip` забирает `)` от `println`,
      // и остаток файла читается внутри незакрытой скобки `println`.
      let (innerLines, newIndex): (Vec<Arc<RwLock<Line>>>, usize) =
        readTokens(buffer, index);
      index = newIndex;

      let mut bracketToken: Token = Token::newEmpty(TokenType::CircleBracketBegin);
      bracketToken.lines = Some(innerLines);
      lineTokens.push(bracketToken);
    } else
    if byte == b'['
    { // Группировка выражения — как раньше, через `Token.lines`.
      index += 1; // Пропускаем открывающую скобку.
      
      // Возвращаем полученные линии и новый индекс.
      //
      // readTokens уже съел закрывающую `]` — не skip-аем повторно (см. `)` выше).
      let (innerLines, newIndex): (Vec<Arc<RwLock<Line>>>, usize) =
        readTokens(buffer, index);
      index = newIndex;

      let mut bracketToken: Token = Token::newEmpty(TokenType::SquareBracketBegin);
      bracketToken.lines = Some(innerLines);
      lineTokens.push(bracketToken);
    } else
    if byte == b'{'
    { // Структура — замена отступа, вложение через `Line.lines`.
      index += 1; // Пропускаем открывающую скобку.
      
      // Возвращаем полученные линии и новый индекс.
      //
      // readTokens уже съел закрывающую `}` — не skip-аем повторно (см. `)` выше).
      let (innerLines, newIndex): (Vec<Arc<RwLock<Line>>>, usize) =
        readTokens(buffer, index);
      index = newIndex;

      // Добавляем новую линию. прежде здесь был вызов
      // `pushLineFromTokens(&mut lineTokens, Some(innerLines), &mut linesLinks)`,
      // но он терял структуру, если `lineTokens` пуст (например, когда структура
      // `{ ... }` идёт первым в строке, как в многострочном анонимном
      // `[ffi]\n{\n  ...\n}`). Фикс: пушим линию сами, причём с
      // пустым `tokens = Some(vec![])` если в текущей строке до `{`
      // ничего не было. `Some(vec![])` выбран, а не `None`, потому что
      // `readStructureLines` пропускает линии с `tokens == None`, а наш парсер
      // ловит "пустые токены + есть вложение" как анонимную FFI-структуру.
      let tokens: Vec<Token> = std::mem::take(&mut lineTokens);
      linesLinks.push(Arc::new(RwLock::new(Line {
        tokens: if tokens.is_empty() { Some(vec![]) } else { Some(tokens) },
        lines: Some(innerLines)
      })));
    } else
    if byte == b'}' || byte == b')' || byte == b']'
    { // Закрытие вложения.

      // Добавляем новую линию.
      pushLineFromTokens(&mut lineTokens, None, &mut linesLinks);

      index += 1;
      break
    } else
    if byte == b'#'
    { // Комментарий # / ## / ###; deleteComment сам находит границу по правилам уровня.
      #[cfg(feature = "analyzer")]
      let start: usize = index;
      deleteComment(buffer, &mut index, bufferLength); // Пропускает комментарий.

      // Analyzer сохраняет комментарий как токен — он виден как часть кода.
      #[cfg(feature = "analyzer")]
      {
        let mut token: Token = Token::newEmpty(TokenType::Comment);
        pushLineToken(&mut token, &mut lineTokens, start, index);
      }

      // Комментарий всегда завершает текущую линию — как `endline`;
      //
      // Добавляем новую линию. Если до комментария в линии ничего не было,
      // то линии не будет и комментарий не займёт номер элемента: `a.N`.
      pushLineFromTokens(&mut lineTokens, None, &mut linesLinks);
    } else
    // Получаем все возможные численные примитивные типы данных;
    //
    // После Word/Link точка — member/continuation (Dot), не float-примитив.
    // Иначе `a.0` и `a.\n0` съедались бы как UFloat `.0` / `0.0` (issue #31 follow-up).
    if isDigit(byte) || byte == b'-' || 
      (isFloatDotStart(buffer, index, bufferLength) && 
        !lineTokens.last().is_some_and(|token: &Token| {
          matches!(*token.getDataType(), TokenType::Word | TokenType::Link)
        })
      )
    { // Получаем все возможные численные примитивные типы данных (issue #31: `.1` / `.`).
      #[cfg(feature = "analyzer")]
      {
        let start: usize = index;
        if let Some(mut token) = getNumber(buffer, &mut index, bufferLength) {
          pushLineToken(&mut token, &mut lineTokens, start, index);
        } else
        { // Это был бинарный минус.
          addSingleCharToken(buffer, &mut index, bufferLength, &mut lineTokens);
        }
      }
      #[cfg(not(feature = "analyzer"))]
      {
        if let Some(token) = getNumber(buffer, &mut index, bufferLength) {
          lineTokens.push(token)
        } else
        { // Это был бинарный минус.
          addSingleCharToken(buffer, &mut index, bufferLength, &mut lineTokens);
        }
      }
    } else
    if isLetter(byte)
    { // Получаем все возможные и зарезервированные слова.
      //
      #[cfg(feature = "analyzer")]
      {
        let start: usize = index;
        let mut token: Token = getWord(buffer, &mut index, bufferLength);
        pushLineToken(&mut token, &mut lineTokens, start, index);
      }
      #[cfg(not(feature = "analyzer"))]
      {
        let token: Token = getWord(buffer, &mut index, bufferLength);
        lineTokens.push(token);
      }
    } else
    if matches!(byte, b'\'' | b'"' | b'`') 
    { // Проверяем, есть ли перед кавычкой токен `f`.
      let isFormatted: bool = !lineTokens.is_empty()
        && lineTokens.last().unwrap().getDataType() == &TokenType::Word
        && lineTokens.last().unwrap().getData().toString().unwrap_or_default() == "f";

      #[cfg(feature = "analyzer")]
      let startPos: usize = index; // Начало кавычки (для обычного токена).

      if isFormatted
      {
        // Удаляем токен `f`
        #[cfg(feature = "analyzer")]
        let startF: usize = {
          let fToken: Token = lineTokens.pop().unwrap();
          fToken.start
        };
        #[cfg(not(feature = "analyzer"))]
        {
          lineTokens.pop().unwrap();
        }

        let mut token: Token = getQuotes(buffer, &mut index, true); // formatted = true.

        // Устанавливаем тип (FormattedChar / FormattedString / FormattedRawString).
        let tokenType: TokenType =
          match byte
          {
            b'\'' => TokenType::FormattedChar,
            b'"' => TokenType::FormattedString,
            b'`' => TokenType::FormattedRawString,
            _ => unreachable!(),
          };
        token.setDataType(tokenType);

        #[cfg(feature = "analyzer")]
        {
          token.start = startF;
          token.end = index;
        }
        lineTokens.push(token);
      } else
      {
        #[cfg(feature = "analyzer")]
        let mut token: Token = getQuotes(&buffer, &mut index, false);
        #[cfg(not(feature = "analyzer"))]
        let token: Token = getQuotes(buffer, &mut index, false);
        
        //
        let tokenType: TokenType = *token.getDataType();
        if tokenType != TokenType::None {
          #[cfg(feature = "analyzer")]
          pushLineToken(&mut token, &mut lineTokens, startPos, index);
          #[cfg(not(feature = "analyzer"))]
          lineTokens.push(token);
        } else {
          index += 1;
        }
      }
    } else
    // Получаем возможные двойные и одиночные символы.
    if isSingleChar(byte) {
      addSingleCharToken(buffer, &mut index, bufferLength, &mut lineTokens);
    } else
    { // Если мы ничего не нашли из возможного, значит этого нет в синтаксисе;
      // Поэтому просто идём дальше.
      index += 1;
    }
    //
  }

  // Если после цикла остались токены без завершающего \n / ; — не теряем их.
  // Иначе `println(type(x))` (вложенные скобки) может съесть закрывающие `)`
  // так, что top-level lineTokens так и не попадут в linesLinks.
  pushLineFromTokens(&mut lineTokens, None, &mut linesLinks);

  // Возвращаем готовые ссылки на линии.
  (linesLinks, index)
}

// =================================================================================================
