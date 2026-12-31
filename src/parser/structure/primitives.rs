use crate::parser::structure::storageType::PrimitiveType;
// =================================================================================================

// Реестр структур-примитивов.
//
// Их не стоит называть: `примитивные` — потому что это означает то, что они простые.
// Хотя отчасти это правда, то что они простые, но это неверное определение и название.
//
// Смысл в том что они: `примитив` — т.е. базовая единица языка.

// =================================================================================================

/// Параметры запуска.
///
/// В отличие от остальных у них есть линии (значения), и приходят они от запуска:
/// `argc` — сколько аргументов, `argv` — список самих аргументов.
pub const ArgsPrimitives: &[(&str, PrimitiveType)] = &[
  // Количество аргументов - это положительное число.
  ("argc", PrimitiveType::Usize),
  // Аргументы - это `StructureKind::Storage` с `String`.
  ("argv", PrimitiveType::String)
];

/// Методы-примитивы.
pub const MethodsPrimitives: &[&str] = &[
  //
  "type", "stype", "utype", "mut", "len",

  //
  "println", "print", "go", "exit",

  //
  "import", "importNative",
];

/// Имя занято структурой-примитивом.
#[inline]
pub fn isPrimitiveName(name: &str) -> bool
{
  PrimitiveType::isPrimitive(name) ||
  ArgsPrimitives.iter().any(|(n, _)| *n == name) ||
  MethodsPrimitives.iter().any(|n| *n == name)
}

/// Имя начинается с заглавной буквы - признак класса и модуля.
///
/// Метод, процедура и хранилище именуются строчными: `f(n: U8) { }`, `a { }`.
/// Класс и модуль - заглавными: `Name { }`, `Lib := import(...)`.
#[inline]
pub fn isCapitalizedName(name: &str) -> bool
{
  name.chars().next().map_or(false, |character: char| character.is_uppercase())
}

// =================================================================================================
