use crate::parser::structure::structure::{Structure, StructureKind, StructureMut};
use crate::parser::structure::storageType::{PrimitiveValueKind, StorageType};
use crate::tokenizer::tokenizer::readTokensSimple;
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

// Вспомогательные вещи для тестов парсера.
//
// todo desc надо или нет?

// =================================================================================================

/// Считает выражение из токенов и возвращает токен-результат.
///
/// Для тестов Token/TokenType: структуры и StorageType тут не участвуют, поэтому нет `a = ...`.
///
pub(super) fn expressionOf(code: &str) -> Token
{
  let mut buffer: Vec<u8> = code.as_bytes().to_vec();
  let lines: Vec< Arc<RwLock<Line>> > = readTokensSimple(&mut buffer);
  
  let mut tokens: Vec<Token> = lines.first()
    .unwrap_or_else(|| panic!("Expression `{}` has no lines", code))
    .read().unwrap().tokens.clone()
    .unwrap_or_else(|| panic!("Expression `{}` has no tokens", code));
  
  let main: Structure = Structure::new(
    Some(String::from("main")),
    StructureMut::Constant,
    StructureKind::Method { parameters: Vec::new(), result: None },
    None,
    None
  );
  
  main.expression(&mut tokens)
}

/// Возвращает структуру по `name` из выполненного кода; если её нет — паника.
///
/// `"a"` — по области видимости; `"a.b"` — строго вниз по пути.
///
pub(super) fn getStructure(main: &Arc<RwLock<Structure>>, name: &str) -> Arc<RwLock<Structure>>
{
  let mainGuard: RwLockReadGuard<Structure> = main.read().unwrap();
  let found: Option< Arc<RwLock<Structure>> > =
    if name.contains('.') {
      mainGuard.getStructureByLink(name)
    } else {
      mainGuard.getStructureByScope(name)
    };
  found.unwrap_or_else(|| panic!("Structure '{}' was not created", name))
}

/// Токен структуры: тип токена, строковое значение.
fn tokenOf(main: &Arc<RwLock<Structure>>, name: &str) -> (TokenType, String)
{
  let structure: Arc<RwLock<Structure>> = getStructure(main, name);
  let structureLock: RwLockReadGuard<Structure> = structure.read().unwrap();
  
  let line: RwLockReadGuard<Line> = structureLock.lines.as_ref()
    .unwrap_or_else(|| panic!("Structure '{}' has no lines", name))[0].read().unwrap();
  let token: &Token = line.tokens.as_ref()
    .unwrap_or_else(|| panic!("Structure '{}' has no tokens", name))
    .first().unwrap();
  
  (*token.getDataType(), token.getData().toString().unwrap_or_default())
}

// =================================================================================================

/// Числовой примитив как `вариант` типизации: `primitiveValueNumber("10")` — это `a: 10`.
pub(super) fn primitiveValueNumber(data: &str) -> StorageType
{
  StorageType::PrimitiveValue(PrimitiveValueKind::Number, String::from(data))
}

/// Строковый примитив как `вариант` типизации: `primitiveValueText("x")` — это `a: "x"`.
pub(super) fn primitiveValueText(data: &str) -> StorageType
{
  StorageType::PrimitiveValue(PrimitiveValueKind::String, String::from(data))
}

// =================================================================================================

// Грани возвращают `Err(текст)`, а не паникуют: `checkStructure!` паникует сам, а `tryCheckStructure!` отдаёт
// `Result`, поэтому ошибку сверки можно проверить без паники и без вывода в `--nocapture`.

/// `kind` — вид структуры.
pub(super) fn checkKind(main: &Arc<RwLock<Structure>>, name: &str, code: &str, expected: &str) -> Result<(), String>
{
  let structure: Arc<RwLock<Structure>> = getStructure(main, name);
  let structureLock: RwLockReadGuard<Structure> = structure.read().unwrap();
  let kind: &str = structureLock.kind.name();
  if kind == expected { return Ok(()); }
  Err(format!(
    "check kind in `{}` for '{}': expected '{}', got '{}'",
    code, name, expected, kind
  ))
}

/// `type` — тип токена.
pub(super) fn checkType(main: &Arc<RwLock<Structure>>, name: &str, code: &str, expected: &TokenType) -> Result<(), String>
{
  let (tokenType, _): (TokenType, String) = tokenOf(main, name);
  if tokenType == *expected { return Ok(()); }
  Err(format!(
    "check type in `{}` for '{}': expected '{}', got '{}'",
    code, name, expected.to_string(), tokenType.to_string()
  ))
}

/// `stype` — тип структуры.
pub(super) fn checkStype(main: &Arc<RwLock<Structure>>, name: &str, code: &str, expected: &StorageType) -> Result<(), String>
{
  let structure: Arc<RwLock<Structure>> = getStructure(main, name);
  let structureLock: RwLockReadGuard<Structure> = structure.read().unwrap();
  if structureLock.stype() == *expected { return Ok(()); }
  Err(format!(
    "check stype in `{}` for '{}': expected '{}', got '{}'",
    code, name, expected.to_string(), structureLock.stype().to_string()
  ))
}

/// `utype` — полный объявленный тип: набор вариантов объединения или `stype`, если объединения нет.
pub(super) fn checkUtype(main: &Arc<RwLock<Structure>>, name: &str, code: &str, expected: &StorageType) -> Result<(), String>
{
  let structure: Arc<RwLock<Structure>> = getStructure(main, name);
  let structureLock: RwLockReadGuard<Structure> = structure.read().unwrap();
  let utype: StorageType = structureLock.utype();
  if utype == *expected { return Ok(()); }
  Err(format!(
    "check utype in `{}` for '{}': expected '{}', got '{}'",
    code, name, expected.to_string(), utype.to_string()
  ))
}

/// `value` — значение структуры.
pub(super) fn checkValue(main: &Arc<RwLock<Structure>>, name: &str, code: &str, expected: &str) -> Result<(), String>
{
  let (_, data): (TokenType, String) = tokenOf(main, name);
  if data == expected { return Ok(()); }
  Err(format!(
    "check value in `{}` for '{}': expected '{}', got '{}'",
    code, name, expected, data
  ))
}

/// `mut` — уровень изменения структуры.
pub(super) fn checkMut(main: &Arc<RwLock<Structure>>, name: &str, code: &str, expected: &StructureMut) -> Result<(), String>
{
  let structure: Arc<RwLock<Structure>> = getStructure(main, name);
  let structureLock: RwLockReadGuard<Structure> = structure.read().unwrap();
  let mutable: StructureMut = structureLock.mutable.clone();
  if mutable == *expected { return Ok(()); }
  Err(format!(
    "check mut in `{}` for '{}': expected '{}', got '{}'",
    code, name, expected.to_string(), mutable.to_string()
  ))
}

/// `lines` — сколько строк внутри структуры.
pub(super) fn checkLines(main: &Arc<RwLock<Structure>>, name: &str, code: &str, expected: usize) -> Result<(), String>
{
  let structure: Arc<RwLock<Structure>> = getStructure(main, name);
  let structureLock: RwLockReadGuard<Structure> = structure.read().unwrap();
  let lines: usize = structureLock.lines.as_ref().map(|l| l.len()).unwrap_or(0);
  if lines == expected { return Ok(()); }
  Err(format!(
    "check lines in `{}` for '{}': expected '{}', got '{}'",
    code, name, expected, lines
  ))
}

// =================================================================================================

/// Печатает ровно запрошенные грани структуры по пути:
/// `kind`/`type`/`stype`/`utype`/`value`/`mut`/`lines`.
///
/// Для отладки кейсов без `assert`: не паникует. У метода и модуля токена нет —
/// `type`/`value` печатаются как `<none>`. Грани различаются между собой:
/// `type` — тип токена (`type(a)` в `.rt`), `stype` — тип структуры (`stype(a)`),
/// `utype` — полный объявленный тип (`utype(a)`).
// todo Другие варианты тут?
///
/// В `cargo test` вывод виден только с `-- --nocapture`
/// (или `RUST_TEST_NOCAPTURE=1`).
///
pub(super) fn printStructureFacets(
  main: &Arc<RwLock<Structure>>,
  name: &str,
  facets: &[&str]
) -> ()
{
  for facet in facets
  {
    match *facet
    {
      "kind" | "type" | "stype" | "utype" | "value" | "mut" | "lines" => (),
      _ => panic!("showStructure: unknown facet '{}' for '{}'", facet, name)
    }
  }

  let structure: Arc<RwLock<Structure>> = getStructure(main, name);
  let structureLock: RwLockReadGuard<Structure> = structure.read().unwrap();

  // Токен читается без паники: у методов и модулей его может не быть.
  let token: Option<(TokenType, String)> = structureLock.lines.as_ref()
    .and_then(|lines| lines.first())
    .and_then(|line| line.read().unwrap().tokens.clone())
    .and_then(|tokens| tokens.first().map(|token|
      (*token.getDataType(), token.getData().toString().unwrap_or_default())
    ));

  let mut parts: Vec<String> = Vec::new();

  for facet in facets
  {
    match *facet
    {
      "kind" => parts.push(format!("kind={}", structureLock.kind.name())),
      "type" => parts.push(match &token
      {
        Some((tokenType, _)) => format!("type={}", tokenType.to_string()),
        None => String::from("type=<none>")
      }),
      "stype" => parts.push(format!("stype={}", structureLock.stype().to_string())),
      "utype" => parts.push(format!("utype={}", structureLock.utype().to_string())),
      "value" => parts.push(match &token
      {
        Some((_, data)) => format!("value={}", data),
        None => String::from("value=<none>")
      }),
      "mut" => parts.push(format!("mut={}", structureLock.mutable.to_string())),
      "lines" => parts.push(format!(
        "lines={}",
        structureLock.lines.as_ref().map(|lines| lines.len()).unwrap_or(0)
      )),
      _ => () // Проверено выше.
    }
  }

  println!("show for '{}' | {}", name, parts.join(", "));
}

// =================================================================================================

/// Проверка структуры одной строкой; выполняет код и сверяет только указанные грани.
///
/// Грани юзаются в любом наборе — ровно те, что проверяет `.rt` файл: где-то сверяются
/// `type` и `stype`, где-то только один из них, где-то ещё и значение. Порядок граней
/// фиксированный — `kind` ⟶ `type` ⟶ `stype` ⟶ `utype` ⟶ `value`, как в `.rt` файлах (`type(a) | stype(a) = a`):
/// ```ignore
/// checkStructure!("a { 10 }", "a", kind Storage); // Вид структуры.
///
/// checkStructure!("a: U8 = 300", "a", type UInt, stype U8, value "255");
/// 
/// checkStructure!("a := 0.0", "a", type UFloat, stype F32); // Без значения.
/// 
/// checkStructure!("a := 10", "a", stype U8); // Только `stype`.
/// 
/// checkStructure!("a: U8 | 10 = 10", "a", stype primitiveValueNumber("10"), utype union![U8, primitiveValueNumber("10")]);
/// ```
///
/// Типы можно писать коротко — по имени варианта (`type UInt`, `stype U8`, `kind Storage`);
/// полные формы `TokenType::UInt` и `StorageType::Primitive(PrimitiveType::U8)`
/// тоже работают; для вида полная форма — строка с именем (`kind "Storage"`).
/// 
/// Две формы, имя структуры всегда строкой:
/// ```ignore
/// checkStructure!("a := 10", "a", value "10"); // Код.
/// 
/// checkStructure!(main, "a", value "10"); // Выполненный `main`.
/// ````
///
/// Паникует на первой неверной грани; `tryCheckStructure!` вместо паники возвращает `Err`.
/// 
macro_rules! checkStructure
{
  ($($arguments:tt)*) =>
  {
    if let Err(message) = $crate::parser::testing::tryCheckStructure!($($arguments)*)
    {
      panic!("{}", message);
    }
  };
}

pub(super) use checkStructure;

// =================================================================================================

/// Упрощение граней: короткая форма — к полной.
///
/// Грани идут в порядке: `kind` ⟶ `type` ⟶ `stype` ⟶ `utype` ⟶ `value` ⟶ `mut` ⟶ `lines`.
/// У каждой грани две формы — короткая (имя варианта) и полная (выражение):
/// ```ignore
/// checkStructure!("a: U8 = 10", "a", stype U8); // Короткая.
/// 
/// checkStructure!("a: U8 = 10", "a", stype StorageType::Primitive(PrimitiveType::U8)); // Полная.
/// ```
///
/// Короткая форма приводится к полной одинаково для всех граней: правило одно на грань,
/// и одинаковое для всех — короткая форма `type` разбирается так же, как `stype` или `mut`.
/// 
macro_rules! simplifyFacets
{
  // Грани структуры: `main`, имя структуры, код.
  ($main:expr, $name:expr, $code:literal, $($facets:tt)*) =>
  {{
    $crate::parser::testing::simplifyFacets!(@helpers);
    $crate::parser::testing::simplifyFacets!(
      @step [$main, $name, $code] (); $($facets)* ,
    )
  }};

  // Грани выражения: только код.
  (@expression $code:expr, $($facets:tt)*) =>
  {{
    $crate::parser::testing::simplifyFacets!(@helpers);
    $crate::parser::testing::simplifyFacets!(
      @step [$code] (); $($facets)* ,
    )
  }};

  // Сокращения граней. Объявлены внутри раскрытия — наружу не торчат:
  // работают только на другие макросы и на сокращения граней.
  (@helpers) =>
  {
    // Короткая форма типа токена: `UInt` вместо `TokenType::UInt`.
    //
    // Имя подставляется как вариант `TokenType`, поэтому сокращение работает только
    // для вариантов этого перечисления.
    //
    #[allow(unused_macros)]
    macro_rules! simplifyType
    {
      ($tokenType:ident) =>
      {
        $crate::tokenizer::types::tokenType::TokenType::$tokenType
      };
    }

    // Короткая форма типа-примитива: `U8` вместо `StorageType::Primitive(PrimitiveType::U8)`.
    //
    // Имя подставляется как вариант `PrimitiveType`, поэтому сокращение работает только
    // для примитивов из этого перечисления; `Custom` и прочие не-примитивы — нет.
    //
    #[allow(unused_macros)]
    macro_rules! simplifyStype
    {
      ($primitive:ident) =>
      {
        $crate::parser::structure::storageType::StorageType::Primitive(
          $crate::parser::structure::storageType::PrimitiveType::$primitive
        )
      };
    }

    // Короткая форма типа-примитива для грани `utype` — то же, что и для `stype`.
    #[allow(unused_macros)]
    macro_rules! simplifyUtype
    {
      ($primitive:ident) =>
      {
        $crate::parser::structure::storageType::StorageType::Primitive(
          $crate::parser::structure::storageType::PrimitiveType::$primitive
        )
      };
    }

    // Короткая форма уровня изменения: `Variable` вместо `StructureMut::Variable`.
    //
    // Имя подставляется как вариант `StructureMut`, поэтому сокращение работает только
    // для вариантов этого перечисления.
    //
    #[allow(unused_macros)]
    macro_rules! simplifyMut
    {
      ($mutability:ident) =>
      {
        $crate::parser::structure::structure::StructureMut::$mutability
      };
    }

    // Короткая форма вида: `Storage` вместо строки с именем вида.
    //
    // Варианты перечислены здесь, поэтому сокращение работает только для них.
    //
    #[allow(unused_macros)]
    macro_rules! simplifyKind
    {
      (Main) => { "Main" };
      (Class) => { "Class" };
      (Method) => { "Method" };
      (Storage) => { "Storage" };
      (Condition) => { "Condition" };
      (Module) => { "Module" };
    }
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Разделитель между гранями.
  (@step [$($context:tt)*] ($($done:tt)*); , $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)*); $($rest)*
    )
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Грань `kind`: короткая форма — имя варианта.
  (@step [$($context:tt)*] ($($done:tt)*); kind $k:ident, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , kind simplifyKind!($k)); $($rest)*
    )
  };

  // Грань `kind`: полная форма — выражение.
  (@step [$($context:tt)*] ($($done:tt)*); kind $k:expr, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , kind $k); $($rest)*
    )
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Грань `type`: короткая форма — имя варианта.
  (@step [$($context:tt)*] ($($done:tt)*); type $t:ident, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , type simplifyType!($t)); $($rest)*
    )
  };

  // Грань `type`: полная форма — выражение.
  (@step [$($context:tt)*] ($($done:tt)*); type $t:expr, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , type $t); $($rest)*
    )
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Грань `stype`: короткая форма — имя примитива.
  (@step [$($context:tt)*] ($($done:tt)*); stype $s:ident, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , stype simplifyStype!($s)); $($rest)*
    )
  };

  // Грань `stype`: полная форма — выражение.
  (@step [$($context:tt)*] ($($done:tt)*); stype $s:expr, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , stype $s); $($rest)*
    )
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Грань `utype`: короткая форма — имя примитива.
  (@step [$($context:tt)*] ($($done:tt)*); utype $u:ident, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , utype simplifyUtype!($u)); $($rest)*
    )
  };

  // Грань `utype`: полная форма — выражение.
  (@step [$($context:tt)*] ($($done:tt)*); utype $u:expr, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , utype $u); $($rest)*
    )
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Грань `value`: только полная форма — выражение.
  (@step [$($context:tt)*] ($($done:tt)*); value $v:expr, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , value $v); $($rest)*
    )
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Грань `mut`: короткая форма — имя варианта.
  (@step [$($context:tt)*] ($($done:tt)*); mut $m:ident, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , mut simplifyMut!($m)); $($rest)*
    )
  };

  // Грань `mut`: полная форма — выражение.
  (@step [$($context:tt)*] ($($done:tt)*); mut $m:expr, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , mut $m); $($rest)*
    )
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Грань `lines`: только полная форма — выражение.
  (@step [$($context:tt)*] ($($done:tt)*); lines $l:expr, $($rest:tt)*) =>
  {
    $crate::parser::testing::simplifyFacets!(
      @step [$($context)*] ($($done)* , lines $l); $($rest)*
    )
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Грани кончились: сверяем структуру.
  (@step [$main:expr, $name:expr, $code:literal] ($($done:tt)*); ) =>
  {{
    $crate::parser::testing::checkFacets!($main, $name, $code $($done)*)
  }};

  // Грани кончились: сверяем выражение.
  (@step [$code:expr] ($($done:tt)*); ) =>
  {{
    $crate::parser::testing::checkExpressionFacets!($code $($done)*)
  }};
}

#[allow(unused_imports)]
pub(super) use simplifyFacets;

// =================================================================================================

/// Проверка граней: значения типов здесь уже приведены к `StorageType`.
///
/// Порядок граней тот же, что и в `tryCheckStructure!`:
/// `kind` ⟶ `type` ⟶ `stype` ⟶ `utype` ⟶ `value` ⟶ `mut` ⟶ `lines`.
///
macro_rules! checkFacets
{
  ($main:expr, $name:expr, $code:literal $(, kind $k:expr)? $(, type $t:expr)? $(, stype $s:expr)? $(, utype $u:expr)? $(, value $v:expr)? $(, mut $m:expr)? $(, lines $l:expr)? $(,)?) =>
  {{
    (|| -> Result<(), String>
    {
      $(
        $crate::parser::testing::checkKind($main, $name, $code, &$k)?;
      )?
      $(
        $crate::parser::testing::checkType($main, $name, $code, &$t)?;
      )?
      $(
        $crate::parser::testing::checkStype($main, $name, $code, &$s)?;
      )?
      $(
        $crate::parser::testing::checkUtype($main, $name, $code, &$u)?;
      )?
      $(
        $crate::parser::testing::checkValue($main, $name, $code, &$v)?;
      )?
      $(
        $crate::parser::testing::checkMut($main, $name, $code, &$m)?;
      )?
      $(
        $crate::parser::testing::checkLines($main, $name, $code, $l)?;
      )?
      Ok(())
    })()
  }};
}

#[allow(unused_imports)]
pub(super) use checkFacets;

/// Версия `checkStructure!` без паники: возвращает `Result<(), String>`,
/// где первая неверная грань — `Err` с сообщением. Формы и грани те же.
macro_rules! tryCheckStructure
{
  // Код: `tryCheckStructure!("a := 10", "a", value "10")`.
  ($code:literal, $name:expr, $($facets:tt)*) =>
  {{
    let main: ::std::sync::Arc<::std::sync::RwLock<$crate::parser::structure::structure::Structure>> =
      $crate::parser::testing::runCode!($code);
    $crate::parser::testing::simplifyFacets!(&main, $name, $code, $($facets)*)
  }};

  // Структура: `tryCheckStructure!(main, "a", value "10")`.
  ($main:expr, $name:expr, $($facets:tt)*) =>
  {{
    let main = &$main;
    $crate::parser::testing::simplifyFacets!(main, $name, "", $($facets)*)
  }};
}

#[allow(unused_imports)]
pub(super) use tryCheckStructure;

// =================================================================================================

/// Выполняет код и возвращает основную структуру `main`.
///
/// Код с переносами — сырой строкой `r#"..."#`, без `\n` внутри строки:
/// ```ignore
/// let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
///   a = 5
///   type { a }
/// "#);
/// ```
///
/// Код без переносов — обычной строкой:
/// ```ignore
/// let mainLink: Arc<RwLock<Structure>> = runCode!("a := 10");
/// ````
///
macro_rules! runCode
{
  ($code:expr) =>
  {{
    let mut buffer: Vec<u8> = $code.as_bytes().to_vec();
    $crate::parser::runCodeBytes(&mut buffer)
  }};
}

pub(super) use runCode;

// =================================================================================================

/// Отладка без assert: печатает содержимое структуры по пути, не паникует.
///
/// Все поля руками писать не нужно — макрос сам выводит то, что внутри,
/// по пути от выполненной структуры. По выводу записываются правильные
/// ожидания в `checkStructure!`:
/// ```ignore
/// showStructure!(main, "a.bHello", stype);
/// // show for 'a.bHello' | stype=String
/// ```
///
/// Печатается ровно запрошенное; грани различаются между собой:
/// ```ignore
/// showStructure!(main, "a", type, stype, utype, value);
/// // show for 'a' | type=UInt, stype=U8, utype=U8, value=10
/// ```
///
/// Грани: `type` — тип токена (`type(a)` в `.rt`), `stype` — тип структуры (`stype(a)`),
/// `utype` — полный объявленный тип (`utype(a)`), `value` — значение (`{a}`),
/// `mut` — уровень изменения, `lines` — сколько строк внутри.
/// У метода и модуля токена нет — `type`/`value` печатаются как `<none>`.
/// Грань хотя бы одна: ровно перечисленное, `все сразу` без перечисления — нет.
///
/// Вывод в консоль:
/// ```text
/// cargo test -- --nocapture --test-threads=1
/// 
/// cargo test testName -- --nocapture
/// ```
///
macro_rules! showStructure
{
  // `showStructure!(main, "a.bHello", stype)` — выполненная структура,
  // путь и грани без ожиданий.
  ($main:expr, $name:expr $(, $facet:ident)+ $(,)?) =>
  {{
    let main = &$main;
    $crate::parser::testing::printStructureFacets(
      main, $name, &[$(stringify!($facet)),*]
    );
  }};
}

#[allow(unused_imports)]
pub(super) use showStructure;

// =================================================================================================

/// Смоук-тесты самого `tryCheckStructure!`: разные наборы граней компилируются и реально сверяются.
/// Проверка выражения из токенов (без `a = ...`): сверяются только указанные грани.
///
/// Грани: `type` — тип токена результата, `value` — его значение; порядок `type` ⟶ `value`.
///
/// ```ignore
/// checkExpression!("(1e308 + 1e308) - (1e308 + 1e308)", type UFloat, value "0");
/// 
/// checkExpression!("1e309", value &f64::MAX.to_string()); // Только значение.
/// ```
///
/// Тип токена можно писать коротко — по имени варианта (`type UFloat`);
/// полная форма `TokenType::UFloat` тоже работает.
///
/// Паникует на первой неверной грани.
///
macro_rules! checkExpression
{
  ($code:expr, $($facets:tt)*) =>
  {{
    $crate::parser::testing::simplifyFacets!(@expression $code, $($facets)*)
  }};
}

pub(super) use checkExpression;

/// Сверка граней выражения: значения типов здесь уже приведены к `TokenType`.
///
/// Порядок граней: `type` ⟶ `value`.
///
macro_rules! checkExpressionFacets
{
  ($code:expr $(, type $t:expr)? $(, value $v:expr)?) =>
  {{
    let code: &str = $code;
    let token: $crate::tokenizer::types::token::Token = $crate::parser::testing::expressionOf(code);
    $(
      let expectedType: $crate::tokenizer::types::tokenType::TokenType = $t;
      assert!(
        *token.getDataType() == expectedType,
        "check expression type in `{}`: expected '{}', got '{}'",
        code, expectedType.to_string(), token.getDataType().to_string()
      );
    )?
    $(
      let expectedValue: &str = &$v;
      let data: String = token.getData().toString().unwrap_or_default();
      assert!(
        data == expectedValue,
        "check expression value in `{}`: expected '{}', got '{}'",
        code, expectedValue, data
      );
    )?
  }};
}

#[allow(unused_imports)]
pub(super) use checkExpressionFacets;

// =================================================================================================

pub(super) static FileCounter: AtomicUsize = AtomicUsize::new(0);
pub(super) static LibraryCounter: AtomicUsize = AtomicUsize::new(0);

// =================================================================================================

/// Создаёт папку в `/tmp` с уникальным номером и возвращает путь к ней.
///
/// Для тестов с `import()`, где несколько `.rt` файлов лежат в одной папке.
/// ```ignore
/// let dir: String = createDirectory!();
/// let aPath: String = writeCodeFile!(&dir, r#"hello() {{ = 42 }}"#);
/// let aRel: String = relativePath!(&aPath);
/// let mainPath: String = writeCodeFile!(&dir, r#"a := import("{aRel}")"#);
/// ```
///
macro_rules! createDirectory
{
  () =>
  {{
    let id: usize = $crate::parser::testing::FileCounter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

    let directoryPath: std::path::PathBuf = std::env::temp_dir().join(format!("rtsDir-{id}"));

    std::fs::create_dir_all(&directoryPath)
      .unwrap_or_else(|error| panic!("Create dir `{}`: {}", directoryPath.display(), error));

    directoryPath.to_string_lossy().replace('\\', "/")
  }};
}

pub(super) use createDirectory;

// =================================================================================================

/// Absolute path ⟶ relative для `import()` в RTS-коде.
///
/// Берёт последний компонент пути; опциональный префикс каталога:
///
/// ```ignore
/// relativePath!(&path) // `/tmp/x/10.rt` ⟶ `./10.rt`
/// 
/// relativePath!(&path, "lib") // ⟶ `./lib/10.rt`
/// 
/// relativePath!(&path, "lib/deep" // ⟶ `./lib/deep/10.rt`
/// ```
///
macro_rules! relativePath
{
  ($absolute:expr) =>
  {{
    $crate::parser::testing::relativePathFrom(($absolute).as_ref(), None)
  }};

  ($absolute:expr, $dir:expr) =>
  {{
    $crate::parser::testing::relativePathFrom(($absolute).as_ref(), Some(($dir).as_ref()))
  }};
}

pub(super) use relativePath;

/// Absolute path ⟶ `./[dir/]name.rt` для `import()`.
pub(super) fn relativePathFrom(absolute: &str, dir: Option<&str>) -> String
{
  let name: std::borrow::Cow<str> = std::path::Path::new(absolute)
    .file_name()
    .unwrap_or_else(|| panic!("relativePath: no file name in `{absolute}`"))
    .to_string_lossy();
  match dir
  {
    None => format!("./{name}"),
    Some(d) => format!("./{}/{name}", d.trim_matches('/'))
  }
}

// =================================================================================================

/// Записывает код в `.rt` с уникальным номером, возвращает **absolute** path.
/// 
/// ```ignore
/// writeCodeFile!(code)` // ⟶ `/tmp/{id}.rt`
/// 
/// writeCodeFile!(dir, code) // ⟶ `{dir}/{id}.rt` (несколько файлов в одной папке для `import`)
/// ```
/// 
/// Rust литерал проходит через `format!`: `{libraryPath}` / `{rel}` подставляются из `scope`.
/// Уже готовая `String` пишется как есть (без повторного `format!`).
/// 
/// ```ignore
/// let path: String = writeCodeFile!(r#"a := 10"#);
/// 
/// let path: String = writeCodeFile!(r#"lib = importNative("{libraryPath}")"#);
/// 
/// let path: String = writeCodeFile!(&dir, r#"hello() { = 42 }"#);
/// ```
///
macro_rules! writeCodeFile
{
  // Rust литерал — `format!` (подстановка `{name}` из окружающего scope).
  ($code:literal) =>
  {{
    let id: usize = $crate::parser::testing::FileCounter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path: std::path::PathBuf = std::env::temp_dir().join(format!("-{id}.rt"));
    let content: String = format!($code);
    std::fs::write(&path, &content)
      .unwrap_or_else(|error| panic!("Write of `{}`: {}", path.display(), error));
    path.to_string_lossy().replace('\\', "/")
  }};

  ($dir:expr, $code:literal) =>
  {{
    let id: usize = $crate::parser::testing::FileCounter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path: std::path::PathBuf = std::path::PathBuf::from($dir).join(format!("-{id}.rt"));
    let content: String = format!($code);
    std::fs::write(&path, &content)
      .unwrap_or_else(|error| panic!("Write of `{}`: {}", path.display(), error));
    path.to_string_lossy().replace('\\', "/")
  }};

  // Уже собранная строка (например, результат внешнего `format!`).
  ($code:expr) =>
  {{
    let id: usize = $crate::parser::testing::FileCounter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path: std::path::PathBuf = std::env::temp_dir().join(format!("-{id}.rt"));
    std::fs::write(&path, $code)
      .unwrap_or_else(|error| panic!("Write of `{}`: {}", path.display(), error));
    path.to_string_lossy().replace('\\', "/")
  }};

  ($dir:expr, $code:expr) =>
  {{
    let id: usize = $crate::parser::testing::FileCounter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path: std::path::PathBuf = std::path::PathBuf::from($dir).join(format!("-{id}.rt"));
    std::fs::write(&path, $code)
      .unwrap_or_else(|error| panic!("Write of `{}`: {}", path.display(), error));
    path.to_string_lossy().replace('\\', "/")
  }};
}

pub(super) use writeCodeFile;

// =================================================================================================

/// Собирает C-код в динамическую библиотеку `.so` в `/tmp` с уникальным номером.
/// 
/// ```ignore
/// let libraryPath: String = buildLibrary!(r#"int add(int a, int b) { return a + b; }"#);
/// ```
///
macro_rules! buildLibrary
{
  ($code:expr) =>
  {{
    let id: usize = $crate::parser::testing::LibraryCounter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

    // Временный `.c` файл.
    let sourcePath: std::path::PathBuf = std::env::temp_dir().join(format!("rtsSource-{id}.c"));

    std::fs::write(&sourcePath, $code)
      .unwrap_or_else(|error| panic!("Write of `{}`: {}", sourcePath.display(), error));

    // Компиляция.
    let libraryPath: std::path::PathBuf = std::env::temp_dir().join(format!("rtsLibrary-{id}.so"));

    let result: std::process::Output = std::process::Command::new("cc")
      .args(["-shared", "-fPIC", "-o"])
      .arg(&libraryPath)
      .arg(&sourcePath)
      .output()
      .unwrap_or_else(|error| panic!("Build: cc was not started: {}", error));

    // Удаляем исходник.
    let _ = std::fs::remove_file(&sourcePath);

    assert!(
      result.status.success(),
      "Build failed: {}",
      String::from_utf8_lossy(&result.stderr)
    );

    libraryPath.to_string_lossy().replace('\\', "/")
  }};
}

pub(super) use buildLibrary;

// =================================================================================================

#[cfg(test)]
mod tests
{
  use crate::parser::structure::structure::{Structure, StructureMut};
  use crate::parser::structure::storageType::{PrimitiveType, StorageType};
  use crate::tokenizer::types::tokenType::TokenType;
  use std::sync::{Arc, RwLock};
  // ===============================================================================================

  /// Вторая форма: выполненный `main` вместо кода; в тексте ошибки кода нет.
  #[test]
  fn mainSource() -> ()
  {
    let mainLink: Arc<RwLock<Structure>> = runCode!("a := 10");
    checkStructure!(mainLink, "a", stype U8, value "10");
    assert_eq!(
      tryCheckStructure!(mainLink, "a", value "11").unwrap_err(),
      "check value in `` for 'a': expected '11', got '10'"
    );
  }

  /// Имя через точку — путь вниз: `f.n`.
  #[test]
  fn dottedName() -> ()
  {
    checkStructure!("f {\n  n := 1\n}\n", "f.n", value "1");
  }

  /// Только `type`.
  #[test]
  fn typeOnly() -> ()
  {
    checkStructure!("a := 10", "a", type UInt);
  }

  /// Только `stype`.
  #[test]
  fn stypeOnly() -> ()
  {
    checkStructure!("a := 10", "a", stype U8);
  }

  /// Только `value`.
  #[test]
  fn valueOnly() -> ()
  {
    checkStructure!("a := 10", "a", value "10");
  }

  /// Только `utype`: без объединения равен `stype`, с объединением — набор вариантов.
  #[test]
  fn utypeOnly() -> ()
  {
    checkStructure!("a := 10", "a", utype U8);
    checkStructure!(
      "a: U8 | String = 10", "a",
      utype StorageType::Union(vec![StorageType::Primitive(PrimitiveType::U8), StorageType::Primitive(PrimitiveType::String)])
    );
  }

  /// `stype` и `value` без `type`.
  #[test]
  fn stypeAndValue() -> ()
  {
    checkStructure!("a := 10", "a", stype U8, value "10");
  }

  /// Все грани и висячая запятая.
  #[test]
  fn allFacetsTrailingComma() -> ()
  {
    checkStructure!("a := 10", "a", type UInt, stype U8, value "10",);
  }

  /// Короткая форма примитива (`stype U8`) равна полной
  /// (`stype StorageType::Primitive(PrimitiveType::U8)`).
  ///
  /// Формы можно смешивать в разных гранях типа.
  ///
  #[test]
  fn shortPrimitiveType() -> ()
  {
    checkStructure!("a := 10", "a", stype U8);
    checkStructure!("a := 10", "a", stype StorageType::Primitive(PrimitiveType::U8));
    checkStructure!("a := 10", "a", stype U8, utype StorageType::Primitive(PrimitiveType::U8));
    checkStructure!("a := 10", "a", stype StorageType::Primitive(PrimitiveType::U8), utype U8);
    checkStructure!("a := 10", "a", stype U8, utype U8);
    // Ошибка сверки — та же, что и у полной формы.
    assert_eq!(
      tryCheckStructure!("a := 10", "a", stype U16).unwrap_err(),
      tryCheckStructure!("a := 10", "a", stype StorageType::Primitive(PrimitiveType::U16)).unwrap_err()
    );
  }

  /// Короткая форма типа токена (`type UInt`) равна полной (`type TokenType::UInt`).
  ///
  /// Короткая форма типа токена смешивается с короткой формой типа структуры.
  ///
  #[test]
  fn shortTokenType() -> ()
  {
    checkStructure!("a := 10", "a", type UInt);
    checkStructure!("a := 10", "a", type TokenType::UInt);
    checkStructure!("a := 10", "a", type UInt, stype U8, value "10");
    checkStructure!("a := 10", "a", type TokenType::UInt, stype U8, value "10");
    // Ошибка сверки — та же, что и у полной формы.
    assert_eq!(
      tryCheckStructure!("a := 10", "a", type Int).unwrap_err(),
      tryCheckStructure!("a := 10", "a", type TokenType::Int).unwrap_err()
    );
    // `checkExpression!` — тот же принцип.
    checkExpression!("1 < 2", type True);
    checkExpression!("1 < 2", type TokenType::True);
  }

  /// Короткая форма уровня изменения (`mut Variable`) равна полной
  /// (`mut StructureMut::Variable`).
  ///
  /// Формы можно смешивать с короткими формами других граней.
  ///
  #[test]
  fn shortStructureMut() -> ()
  {
    checkStructure!("a := 10", "a", mut Constant);
    checkStructure!("a := 10", "a", mut StructureMut::Constant);
    checkStructure!("a := 10", "a", type UInt, stype U8, value "10", mut Constant);
    checkStructure!("a := 10", "a", type UInt, stype U8, value "10", mut StructureMut::Constant);
    // Короткая форма `mut` работает с любой формой граней типа.
    checkStructure!("a := 10", "a", stype U8, value "10", mut Constant);
    checkStructure!("a := 10", "a", stype StorageType::Primitive(PrimitiveType::U8), value "10", mut Constant);
    checkStructure!("a := 10", "a", utype U8, value "10", mut Constant);
    checkStructure!("a := 10", "a", utype StorageType::Primitive(PrimitiveType::U8), value "10", mut Constant);
    checkStructure!(
      "a := 10", "a",
      stype U8, utype StorageType::Primitive(PrimitiveType::U8), value "10", mut Constant
    );
    // Ошибка сверки — та же, что и у полной формы.
    assert_eq!(
      tryCheckStructure!("a := 10", "a", mut Variable).unwrap_err(),
      tryCheckStructure!("a := 10", "a", mut StructureMut::Variable).unwrap_err()
    );
    // И сверка ловит неверную грань, а не проходит молча.
    assert_eq!(
      tryCheckStructure!("a := 10", "a", mut Variable).unwrap_err(),
      "check mut in `a := 10` for 'a': expected 'Variable', got 'Constant'"
    );
  }

  /// Висячая запятая после граней — допустима.
  #[test]
  fn trailingCommaOnly() -> ()
  {
    checkStructure!("a := 10", "a",);
    checkStructure!("a := 10", "a", type UInt,);
    assert!(tryCheckStructure!("a := 10", "a",).is_ok());
  }

  /// Сверка ловит неверную грань, а не проходит молча. Через `tryCheckStructure!`: паники нет.
  #[test]
  fn catchesMismatch() -> ()
  {
    assert_eq!(
      tryCheckStructure!("a := 10", "a", type Int).unwrap_err(),
      "check type in `a := 10` for 'a': expected 'Int', got 'UInt'"
    );
    assert_eq!(
      tryCheckStructure!("a := 10", "a", stype U16).unwrap_err(),
      "check stype in `a := 10` for 'a': expected 'U16', got 'U8'"
    );
    assert_eq!(
      tryCheckStructure!("a := 10", "a", value "11").unwrap_err(),
      "check value in `a := 10` for 'a': expected '11', got '10'"
    );
    assert_eq!(
      tryCheckStructure!("a: U8 | String = 10", "a", utype U8).unwrap_err(),
      "check utype in `a: U8 | String = 10` for 'a': expected 'U8', got 'U8 | String'"
    );
    // Верные грани — `Ok`.
    assert!(tryCheckStructure!("a := 10", "a", type UInt, stype U8, value "10").is_ok());
  }

  /// `showStructure!` не паникует и печатает ровно запрошенные грани
  /// (смотреть с `-- --nocapture`).
  #[test]
  fn showStructure() -> ()
  {
    let mainLink: Arc<RwLock<Structure>> = runCode!("a := 10");
    showStructure!(mainLink, "a", stype);
    showStructure!(mainLink, "a", type, stype, value);
    showStructure!(mainLink, "a", mut, lines,);
  }

  /// Путь через точку и метод без токена: не паникует, печатает `type=<none>`.
  #[test]
  fn showStructureDottedAndValueless() -> ()
  {
    let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
      f(n: UInt) {
        = n
      }
      f(1)
    "#);
    showStructure!(mainLink, "f.n", value);
    showStructure!(mainLink, "f", stype, type);
  }

  // ===============================================================================================
}

// =================================================================================================
