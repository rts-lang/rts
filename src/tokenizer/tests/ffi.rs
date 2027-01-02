use crate::tokenizer::tokenizer::readTokensSimple;
use crate::tokenizer::types::line::Line;
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

/// Диагностика: как именно токенайзер разбирает многострочную структуру
/// с FFI тегом: `[ffi] { ... }`.
/// 
/// Это нужно парсеру, чтобы понять, как подхватить структуру `{ ... }`
/// после тега `[ffi]`.
#[test]
fn multilineFfiBlock() -> ()
{
  let mut buffer: Vec<u8> =
    b"[ffi]\n{\n  lib: Pointer = importNative(\"./libhello.so\")\n  lib.hello(4)\n}\n".to_vec();
  let lines: Vec<Arc<RwLock<Line>>> = readTokensSimple(&mut buffer);
  //println!("total lines = {}", lines.len());
  for (i, line) in lines.iter().enumerate()
  {
    let guard: RwLockReadGuard<Line> = line.read().unwrap();
    let tokensStr: String = if let Some(token) = guard.tokens.as_ref()
    {
      token.iter()
        .map(|tok| format!("{}", tok.getDataType().to_string()))
        .collect::<Vec<_>>()
        .join(",")
    } else { "<None>".to_string() };
    let innerStr: String = if let Some(inner) = guard.lines.as_ref()
    {
      let mut s: String = String::new();
      for (j, il) in inner.iter().enumerate()
      {
        let ig: RwLockReadGuard<Line> = il.read().unwrap();
        let it: String = if let Some(token) = ig.tokens.as_ref()
        {
          token.iter()
            .map(|tok| format!("{}", tok.getDataType().to_string()))
            .collect::<Vec<_>>()
            .join(",")
        } else { "<None>".to_string() };
        s.push_str(&format!("  inner[{}] tokens=[{}]\n", j, it));
      }
      s
    } else { "<None>".to_string() };
    //println!("line[{}] tokens=[{}] has_lines={}\n{}", i, tokensStr, guard.lines.is_some(), innerStr);
  }
}

/// Однострочный анонимный `[ffi] { lib.hello(4) }` — для сравнения.
#[test]
fn oneLineFfiAnonymous() -> ()
{
  let mut buffer: Vec<u8> =
    b"[ffi] { lib.hello(4) }\n".to_vec();
  let lines: Vec<Arc<RwLock<Line>>> = readTokensSimple(&mut buffer);
  //println!("[one-line] total lines = {}", lines.len());
  for (i, line) in lines.iter().enumerate()
  {
    let guard: RwLockReadGuard<Line> = line.read().unwrap();
    let tokensStr: String = if let Some(token) = guard.tokens.as_ref()
    {
      token.iter()
        .map(|tok| format!("{}", tok.getDataType().to_string()))
        .collect::<Vec<_>>()
        .join(",")
    } else { "<None>".to_string() };
    //println!("  line[{}] tokens=[{}] has_lines={}", i, tokensStr, guard.lines.is_some());
  }
}

/// Диагностика: только `{ lib.hello(4) }` в одной строке (без `[ffi]`).
/// Это базовая линия для сравнения.
#[test]
fn plainBlock() -> ()
{
  let mut buffer: Vec<u8> =
    b"{ lib.hello(4) }\n".to_vec();
  let lines: Vec<Arc<RwLock<Line>>> = readTokensSimple(&mut buffer);
  //println!("[plain block] total lines = {}", lines.len());
  for (i, line) in lines.iter().enumerate()
  {
    let guard: RwLockReadGuard<Line> = line.read().unwrap();
    let tokensStr: String = if let Some(token) = guard.tokens.as_ref()
    {
      token.iter()
        .map(|tok| format!("{}", tok.getDataType().to_string()))
        .collect::<Vec<_>>()
        .join(",")
    } else { "<None>".to_string() };
    //println!("  line[{}] tokens=[{}] has_lines={}", i, tokensStr, guard.lines.is_some());
  }
}

// =================================================================================================
