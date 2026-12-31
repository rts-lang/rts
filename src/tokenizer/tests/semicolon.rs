use crate::tokenizer::tokenizer::readTokens;
use crate::tokenizer::types::line::Line;
use std::sync::{Arc, RwLock};
// =================================================================================================

/// `;` и `\n` дают конец строки.
#[test]
fn endline() -> ()
{
  // Отдельные линии через `;`.
  let buffer: Vec<u8> = b"a { 1; 2; 3 }".to_vec();
  let result: Vec< Arc<RwLock<Line>> > = readTokens(&buffer, 0).0;

  assert_eq!(result.len(), 1, "Ожидалось 1 корневая линия.");
  
  let inner: usize = result[0].read().unwrap()
    .lines.as_ref().map(|lines| lines.len()).unwrap_or(0);
  assert_eq!(inner, 3, "Ожидалось 3 линии тела.");
  
  // Отдельные линии через `\n`.
  let buffer: Vec<u8> = b"a {\n  1\n  2\n  3\n}".to_vec();
  let result: Vec< Arc<RwLock<Line>> > = readTokens(&buffer, 0).0;

  assert_eq!(result.len(), 1, "Ожидалось 1 корневая линия.");

  let inner: usize = result[0].read().unwrap()
    .lines.as_ref().map(|lines| lines.len()).unwrap_or(0);
  assert_eq!(inner, 3, "Ожидалось 3 линии тела.");
}

// =================================================================================================
