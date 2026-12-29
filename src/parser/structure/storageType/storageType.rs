use crate::parser::bytes::Bytes;
use crate::parser::structure::storageType::PrimitiveType;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
use serde::{Deserialize, Serialize};
use std::num::IntErrorKind;
// =================================================================================================

// Идея простая — т.к. мы имеем хранение в токенах, то это абстрактные данные;
// Вообще сам по себе токен бесконечен;
//
// Когда из `Token` ⟶ `Line` ⟶ `Structure`, то `Structure` привязана к FFI уже,
// поэтому требует определенные физические типы;
//
// Внутри это все еще токены, но через `StorageType` — мы контролируем их.
//
//
// Поэтому нам следует "нормализовать" — т.е. привести к нужной форме 
// токены при хранении в `Structure`;
// 
// `StorageType` как раз указывает — как мы должны хранить токены и в каком виде.

// =================================================================================================

/// Вид примитива-значения.
/// 
/// Они также могут контактировать при перечислении через `|` уже в [`StorageType::Union`].
/// 
/// Для FFI их значения преобразовываются отдельно т.к. не являются типами-примитивами.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PrimitiveValueKind
{
  /// Число;
  /// 
  /// `a: 10 = 10`.
  Number,
  
  /// Строка;
  /// 
  /// `a: "text" = "text"`.
  String
}

// =================================================================================================

/// Тип данных структуры.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum StorageType
{
  /// Примитивные и пользовательские типы.
  /// 
  /// Формально пользовательские типы это не примитив, но они должны находиться в этой группе.
  Primitive(PrimitiveType),

  /// Примитив-значение как граница типизации: `a: 10 = 10`.
  ///
  /// Это ограничение значения — допустимо только точное совпадение.
  PrimitiveValue(PrimitiveValueKind, String),
  
  /// Объединение типов: `a: U8 | String = ...`.
  ///
  /// Хранится не "пересечение", а список допустимых вариантов,
  /// и в структуре единовременно лежит ровно один из них.
  ///
  /// **Семантика**:
  /// 
  /// - При присваивании выбирается тот вариант, в который значение
  ///   помещается как есть, либо в который оно приводится;
  /// 
  /// - Если ни один вариант не подходит и привести нельзя — `None`;
  /// 
  /// - При полной мутабельности `~~` тип может меняться, поэтому объединение
  ///   можно указать, но оно ничего не ограничивает.
  ///
  /// Пустой список вариантов равносилен `None`.
  ///
  /// Вариантом может быть и [`StorageType::PrimitiveValue`]: `a: 10 | 20`, `a: "text" | U8`.
  Union(Vec<Self>)
}

// =================================================================================================

// todo Можно заменить данные на keywords из words.rs, 
//   но их не хватит т.к. тут есть другие, 
//   + здесь structure type
impl ToString for StorageType
{ // todo convert ⟶ fmt::Display ?
  fn to_string(&self) -> String
  {
    match self
    { //
      Self::Primitive(PrimitiveType::None) => String::from("None"),
      Self::Primitive(PrimitiveType::Any) => String::from("Any"),
      
      //
      Self::Primitive(PrimitiveType::True) => String::from("True"),
      Self::Primitive(PrimitiveType::False) => String::from("False"),

      // Беззнаковые.
      Self::Primitive(PrimitiveType::U8) => String::from("U8"),
      Self::Primitive(PrimitiveType::U16) => String::from("U16"),
      Self::Primitive(PrimitiveType::U32) => String::from("U32"),
      Self::Primitive(PrimitiveType::U64) => String::from("U64"),
      // U128 нет т.к. это не FFI совместимый тип данных (зависит от `chillffi`).
      Self::Primitive(PrimitiveType::Usize) => String::from("Usize"),

      // Знаковые.
      Self::Primitive(PrimitiveType::I8) => String::from("I8"),
      Self::Primitive(PrimitiveType::I16) => String::from("I16"),
      Self::Primitive(PrimitiveType::I32) => String::from("I32"),
      Self::Primitive(PrimitiveType::I64) => String::from("I64"),
      // I128 нет т.к. это не FFI совместимый тип данных (зависит от `chillffi`).
      Self::Primitive(PrimitiveType::Isize) => String::from("Isize"),

      // Плавающие.
      // F16 нет т.к. это не FFI совместимый тип данных (зависит от `chillffi`).
      Self::Primitive(PrimitiveType::F32) => String::from("F32"),
      Self::Primitive(PrimitiveType::F64) => String::from("F64"),

      // Указатель.
      Self::Primitive(PrimitiveType::Pointer) => String::from("Pointer"),
      // Алиас от `Pointer`, но для FFI — отдельный примитив (см. `abiType`).
      Self::Primitive(PrimitiveType::CString) => String::from("CString"),
      Self::Primitive(PrimitiveType::RawString) => String::from("RawString"),
      Self::Primitive(PrimitiveType::String) => String::from("String"),

      //
      Self::Primitive(PrimitiveType::List) => String::from("List"),

      // Пользовательский тип.
      Self::Primitive(PrimitiveType::Custom(value)) => value.clone(),

      // Объединение типов.
      Self::Union(variants) => variants
        .iter()
        .map(|variant: &Self| variant.to_string())
        .collect::<Vec<String>>()
        .join(" | "),

      // Примитив-значение.
      Self::PrimitiveValue(PrimitiveValueKind::Number, value) => value.clone(),
      Self::PrimitiveValue(PrimitiveValueKind::String, value) => format!("\"{}\"", value)
    }
  }
}

// =================================================================================================

impl StorageType
{
  /// ABI / storage тип: примитив сводится к natural-форме значения.
  ///
  /// `Primitive(String, _)` ⟶ `String`; `Primitive(Number, v)` ⟶ наименьший числовой
  /// ABI-тип для `v`; `Primitive(CString)` ⟶ `Pointer` (алиас); всё остальное — как есть.
  /// 
  /// Нужен там, где `dataType` участвует в FFI, string-полях и `castToken`, а не в `stype`.
  //
  // todo Я бы изменил название и desc и так далее. Потому что слишком непонятная штука.
  pub fn abiType(&self) -> Self
  {
    match self
    {
      //
      Self::PrimitiveValue(PrimitiveValueKind::String, _) => Self::Primitive(PrimitiveType::String),
      // `CString` — алиас от `Pointer`: в ABI-форме это указатель.
      Self::Primitive(PrimitiveType::CString) => Self::Primitive(PrimitiveType::Pointer),
      //
      Self::PrimitiveValue(PrimitiveValueKind::Number, value) =>
      {
        // Те же правила, что naturalType для числового токена: через временный UInt/Int.
        let tokenType: TokenType = 
          if value.starts_with('-') {
            TokenType::Int
          } else
          if value.contains('.') {
            TokenType::UFloat
          } else {
            TokenType::UInt
          };
        let mut token: Token = Token::new(tokenType, value.clone());
        Self::naturalType(&mut token)
      }
      other => other.clone()
    }
  }

  /// Тип, который значение занимает само по себе, без учёта объявления.
  ///
  /// Для числа это наименьший ABI-тип, в который оно помещается
  /// (и насыщение по границам самого широкого типа, #71);
  /// для строки — `String`. Токен при этом не очищается,
  /// в отличие от `Token::getStorageType()`, который чистит всё нечисловое.
  pub fn naturalType(token: &mut Token) -> Self
  {
    match token.getDataType()
    {
      TokenType::None => Self::Primitive(PrimitiveType::None),
      TokenType::Any => Self::Primitive(PrimitiveType::Any),
      TokenType::True => Self::Primitive(PrimitiveType::True),
      TokenType::False => Self::Primitive(PrimitiveType::False),
      TokenType::String => Self::Primitive(PrimitiveType::String),
      TokenType::RawString => Self::Primitive(PrimitiveType::RawString),
      // Числа: ширину и насыщение считает сам getStorageType.
      TokenType::UInt | TokenType::Int | TokenType::UFloat | TokenType::Float =>
        token.getStorageType(),
      // Неизвестное — трактуем как отсутствие значения.
      _ => Self::Primitive(PrimitiveType::None)
    }
  }

  /// Приводит `Token` в рамки `примитива`.
  pub fn castToken(&self, token: &mut Token) -> ()
  {
    match self
    {
      // Примитив: просто каст.
      Self::Primitive(primitive) => primitive.castToken(token),
      
      // Для остальных ничего не делаем.
      _ => {}
    }
  }
  
  // ===============================================================================================
}

// =================================================================================================

impl Token
{
  // ===============================================================================================
  
  /// Вычисляет [`StorageType`] на основе токена.
  /// 
  /// Удобно, когда нет рамок структуры (не указан её тип) и нужно понять, 
  /// что в неё положили, но при этом в рамках [`StorageType`].
  /// 
  /// Если станет `None` — то токен будет очищен.
  //
  // todo Было бы хорошо убрать как-то mut отсюда.
  pub fn getStorageType(&mut self) -> StorageType
  {
    fn result(selfToken: &mut Token, storageType: StorageType) -> StorageType
    {
      if storageType == StorageType::Primitive(PrimitiveType::None) {
        selfToken.setData(None);
      }
      storageType
    }
    
    //
    let dataType: &TokenType = self.getDataType();
    
    // Строки: без этого значение без аннотации (`a := "text"`) получало `None`,
    // а токен очищался.
    // 
    // Поля `pointer` и `length` тоже зависят от этого типа.
    //
    // Идёт до чтения данных: у пустой строки `""` данных нет, но это всё равно `String`.
    match dataType
    {
      TokenType::String => return StorageType::Primitive(PrimitiveType::String),
      TokenType::RawString => return StorageType::Primitive(PrimitiveType::RawString),
      _ => {}
    }

    // Получаем строку из данных токена.
    let data: String = if let Some(string) = self.getData().toString() {
      string
    } else {
      return result(self, StorageType::Primitive(PrimitiveType::None))
    };

    // Токены `UInt`/`Int`/`UFloat`/`Float` бесконечны, а ABI типы структур ограничены;
    //
    // Если число вышло за самый крайний ABI тип, то это константное поведение:
    // тип становится крайним (`U64`, `I64`, `F64`), а значение — его границей;
    //
    // Здесь хранится новое значение, если оно изменилось.
    let mut newData: Option<String> = None;

    let storageType: StorageType = match dataType 
    {
      TokenType::None => StorageType::Primitive(PrimitiveType::None),
      TokenType::Any => StorageType::Primitive(PrimitiveType::Any),
      //
      TokenType::True => StorageType::Primitive(PrimitiveType::True),
      TokenType::False => StorageType::Primitive(PrimitiveType::False),
      // Ссылка — не значение, а указатель на структуру: своего типа у неё нет,
      // но данные сохраняются — ссылка должна остаться ссылкой.
      TokenType::Link => return StorageType::Primitive(PrimitiveType::None),
      //
      TokenType::UInt => 
      {
        match data.parse::<u64>() 
        {
          Ok(value) if value <= u8::MAX  as u64 => StorageType::Primitive(PrimitiveType::U8),
          Ok(value) if value <= u16::MAX as u64 => StorageType::Primitive(PrimitiveType::U16),
          Ok(value) if value <= u32::MAX as u64 => StorageType::Primitive(PrimitiveType::U32),
          Ok(_) => StorageType::Primitive(PrimitiveType::U64),
          // Больше `U64`: вид ошибки говорит, что это переполнение числа.
          Err(error) if *error.kind() == IntErrorKind::PosOverflow => 
          {
            newData = Some( u64::MAX.to_string() );
            StorageType::Primitive(PrimitiveType::U64)
          }
          // Что-то непонятное.
          Err(_) => StorageType::Primitive(PrimitiveType::None)
        }
      }
      TokenType::Int => 
      {
        match data.parse::<i64>() 
        {
          Ok(value) if value >= i8::MIN  as i64 && value <= i8::MAX  as i64 => StorageType::Primitive(PrimitiveType::I8),
          Ok(value) if value >= i16::MIN as i64 && value <= i16::MAX as i64 => StorageType::Primitive(PrimitiveType::I16),
          Ok(value) if value >= i32::MIN as i64 && value <= i32::MAX as i64 => StorageType::Primitive(PrimitiveType::I32),
          Ok(_) => StorageType::Primitive(PrimitiveType::I64),
          // Меньше или больше `I64`: вид ошибки говорит, что это переполнение числа.
          Err(error) => match error.kind() 
          {
            IntErrorKind::NegOverflow => 
            {
              newData = Some( i64::MIN.to_string() );
              StorageType::Primitive(PrimitiveType::I64)
            }
            IntErrorKind::PosOverflow => 
            {
              newData = Some( i64::MAX.to_string() );
              StorageType::Primitive(PrimitiveType::I64)
            }
            // Что-то непонятное.
            _ => StorageType::Primitive(PrimitiveType::None)
          }
        }
      }
      //
      TokenType::UFloat | TokenType::Float => 
      {
        match data.parse::<f64>() 
        {
          Ok(value) if value.is_nan() => StorageType::Primitive(PrimitiveType::None),
          Ok(value) if value >= f32::MIN as f64 && value <= f32::MAX as f64 => StorageType::Primitive(PrimitiveType::F32),
          Ok(value) => 
          { // Самый крайний тип; `inf` становится границей `F64`.
            if value.is_infinite() 
            {
              let border: f64 = if value.is_sign_negative() { f64::MIN } else { f64::MAX };
              newData = Some( format!("{:e}", border) );
            }
            StorageType::Primitive(PrimitiveType::F64)
          }
          // Что-то непонятное.
          Err(_) => StorageType::Primitive(PrimitiveType::None)
        }
      }
      // Для остальных типов — `None`, и токен очищается.
      //
      // todo Сейчас могут попасть лишние т.к. они не объявлены выше.
      _ => StorageType::Primitive(PrimitiveType::None)
    };

    if let Some(newData) = newData {
      self.setData( Bytes::from(newData) );
    }
    result(self, storageType)
    //
  }

  /// Вычисляет `[StorageType`] на основе токена;
  /// 
  /// Но делает это упрощенно по имени токена — т.е. когда мы явно знаем уже тип в строке.
  /// 
  /// Например: токен хранит `U64` ⟶ получаем `StorageType::U64`.
  pub fn getStorageTypeSimple(&self) -> StorageType
  {
    let tokenData: String = self.to_string();
    let storageTypeName: &str = tokenData.as_str();
    
    if PrimitiveType::isPrimitive(storageTypeName) {
      StorageType::Primitive(
        PrimitiveType::fromName(storageTypeName).unwrap() // Здесь точно есть т.к. проверено `is` выше.
      )
    } else
    { // Всё остальное — `custom`.
      StorageType::Primitive(PrimitiveType::Custom(tokenData))
    }
    //
  }

  // ===============================================================================================
}

// =================================================================================================
