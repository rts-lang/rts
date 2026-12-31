use crate::parser::structure::storageType::PrimitiveType;
// =================================================================================================

// Реестр `Примитивных структур` и `Примитивных методов`.
//
// Их смысл не в том, что они `простые`, а в том, что они базовые единицы языка;
// хотя отчасти они `простые`, потому что на них строятся более сложные абстракции.

// =================================================================================================

/// Параметры запуска для `main`.
pub const ArgsPrimitives: &[(&str, PrimitiveType)] = &[
  // Количество аргументов - это положительное число.
  ("argc", PrimitiveType::Usize),
  // Аргументы - это `StructureKind::Storage` с `String`.
  ("argv", PrimitiveType::String)
];

/// `Примитивные методы`.
pub const MethodsPrimitives: &[&str] = &[
  //
  "type", "stype", "utype", "mut", "len",

  //
  "println", "print", "go", "exit",

  //
  "import", "importNative",
];

/// Проверяет занято ли имя `Примитивным типом`.
#[inline]
pub fn isPrimitiveName(name: &str) -> bool
{
  PrimitiveType::isPrimitive(name) ||
  ArgsPrimitives.iter().any(|(n, _)| *n == name) ||
  MethodsPrimitives.iter().any(|n| *n == name)
}

/// Только `StructureKind::Class` и `StructureKind::Module` начинаются с заглавной буквы.
///
/// Например: `Name { ...` или `Lib := import(...)`.
/// 
#[inline]
pub fn isCapitalizedName(name: &str) -> bool
{
  name.chars().next().map_or(false, |character: char| character.is_uppercase())
}

// =================================================================================================
