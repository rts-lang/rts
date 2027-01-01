use crate::parser::bytes::Bytes;
use crate::parser::readStructureLines;
use crate::parser::structure::primitives::{isCapitalizedName, isPrimitiveName};
use crate::parser::structure::storageType::{PrimitiveType, StorageType};
use crate::parser::structure::structure::{Structure, StructureKind, StructureMut};
use crate::tokenizer::types::line::{lineOf, Line};
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

/// Ищет [`Structure`] с вложением - это структура выраженная через `{}`;
/// она может быть выражена двумя вариантами:
/// 
/// - В одну линию: `a := { 1; 2; 3 }`; // todo Может быть неточно, но раньше я помню оно уходило сюда вроде как.
/// 
/// - В несколько линий:
/// ```text
/// a {
///   1
///   2
///   3
/// }
/// ```
///
/// Структура с вложением бывает двух форм:
///
/// - `Named`: имеет имя, вид структуры задаёт объявление:
///
///   - `Name { ... }`: [`StructureKind::Class`];
///
///   - `name(<параметры>) -> <тип> { ... }`: [`StructureKind::Method`];
///     может иметь результат структуры через `:=` или `=`.
///
///   - `name: <тип> { ... }`: [`StructureKind::Storage`].
///
/// - `Unnamed`: не имеет имени, вид структуры задаёт объявление:
///   
///   - `x := { ... }`: [`StructureKind::Storage`];
///     То же самое что: `x { ... }`.
/// 
///   - `a := ? { ... }`: [`StructureKind::Condition`];
///     если нужно запустить и получить результат из
///     этой структуры через `:=` или `=`.
///
/// `[ffi] { ... }` из [`super::tags`] приходит сюда же с `isFfi = true`:
/// FFI-scope пушится внутри [`readStructureLines`] сам, явный
/// `enterFfiBlock`/`exitFfiBlock` здесь даст двойной `push`.
// todo Про FFI тег не знаю оправдание ли это? Можно просто по сути описать механику.
//
pub fn searchNestedStructure(
  lineTokens: &[Token],
  lineTokensLength: usize,
  lineLines: Vec< Arc<RwLock<Line>> >,
  parentLink: Arc<RwLock<Structure>>,
  isFfi: bool
) -> bool
{
  let lineLines: Vec< Arc<RwLock<Line>> > = {
    if lineLines.is_empty()
    { // `a {}` то же самое что `a { None }`;
      // И поэтому при вызове `a` мы получим `None`, потому что она пустая;
      // При этом это было явное намерение создать структуру.
      vec![
        lineOf!(vec![
          Token::newEmpty(TokenType::None)
        ])
      ]
    } else {
      lineLines
    }
  };
  
  // -----------------------------------------------------------------------------------------------
  
  // `Unnamed` форма `{ ... }`: токенов нет — имя взять неоткуда.
  if lineTokensLength == 0
  {
    // Создаём `unnamed` структуру.
    let mut newStructure: Structure =
      Structure::new(
        None, // Unnamed.
        StructureMut::Constant, // Не имеет `mut` и всегда статичен после прочтения.
        StructureKind::Storage {
          dataType: StorageType::Primitive(PrimitiveType::None),
          unionTypes: None
        },
        Some(lineLines),
        Some(parentLink.clone())
      );
    newStructure.isFfiBlock = isFfi;

    // Добавляем новую структуру в родителя.
    let newStructureLink: Arc<RwLock<Structure>> = Arc::new(RwLock::new(newStructure));
    parentLink.write().unwrap()
      .pushStructure(newStructureLink.clone());

    // Читаем тело сразу: без этого `unnamed` структура — мёртвый код.
    readStructureLines(newStructureLink);

    return true;
  }

  // -----------------------------------------------------------------------------------------------

  // Если в линии есть вложение, то это структура с вложением.
  if let Some(newStructureName) = lineTokens[0].getData().toString()
  { // Здесь первый токен — имя структуры.
    
    // Получаем имя структуры.
    let mut newStructureResultType: Option<&TokenType> = None; // Результат структуры.
    let mut parameters: Option< Vec<(Bytes, StorageType)> > = None; // Параметры структуры.
    if lineTokensLength > 1 && *lineTokens[1].getDataType() == TokenType::CircleBracketBegin
    { // Если токенов > 1 и 1 токен это `TokenType::CircleBracketBegin`
      // значит это вариант параметры + возможно результат.

      // Получаем параметры структуры.
      parameters =
        if let Some(lines) = &lineTokens[1].lines
        { // Берём первую линию внутри скобок (там обычно перечислены параметры).
          let mut result: Vec<(Bytes, StorageType)> = Vec::new();
          for lineLink in lines
          { // Берём вложенные токены в `TokenType::CircleBracketBegin`
            // получаем параметры из этих токенов, давая доступ к родительским структурам.
            let paramTokens: Vec<Token> = {
              let line: RwLockReadGuard<Line> = lineLink.read().unwrap();
              line.tokens.clone().unwrap_or_default()
            };
            result.extend(
              parentLink.read().unwrap().getStructureParameters(&paramTokens)
            );
          }
          Some(result)
        } else {
          None
        };

      // Если > 3 (т.е name () -> result), то значит это результат структуры.
      // todo: Может быть объединено с блоком кода ниже.
      if lineTokensLength > 3 &&
        *lineTokens[2].getDataType() == TokenType::Pointer &&
        *lineTokens[3].getDataType() != TokenType::None
      {
        // В таком случае просто читаем тип результата структуры.
        newStructureResultType = Some(lineTokens[3].getDataType());
      }
      // Если результата не было, то просто пропускаем.
      
    } else
    { // В этом случае это вариант только с результатом структуры.
      
      if lineTokensLength > 2 &&
        *lineTokens[1].getDataType() == TokenType::Pointer &&
        *lineTokens[2].getDataType() != TokenType::None
      {
        // В таком случае просто читаем тип результата структуры.
        newStructureResultType = Some(lineTokens[2].getDataType());
      }
      // Если результата не было, то просто пропускаем.
      
    }
    // Если параметров и результата не было, то просто пропускаем.
    
    // Имя структуры-примитива занято — параллельную структуру не создаём.
    if isPrimitiveName(&newStructureName) {
      return true;
    }

    // Вид структуры из синтаксиса; заглавная буква главнее `()`:
    //
    // - `Name { }` и `Name(...) { }` - класс (заглавная), тело исполняется при объявлении;
    //
    // - `name(...) { }` - метод, тело ждёт вызова;
    //
    // - `name { }` - хранение, тело исполняется при объявлении.
    //
    // Вызов заглавного имени всегда `None`: запуск только у строчных.
    //
    let isCapitalized: bool = isCapitalizedName(&newStructureName);

    // Есть ли у объявления список параметров `()` (в том числе пустой) — это признак метода.
    //
    // У класса `()` ничего не означает: `Name(n: U8) { }` - класс, `(n)` игнорируется.
    //
    let isMethodForm: bool = !isCapitalized && (parameters.is_some() ||
      (lineTokensLength > 1 && *lineTokens[1].getDataType() == TokenType::CircleBracketBegin));

    // Параметры метода: отдельные структуры-параметры, они же первые дети
    // (`procedure.rs` пишет в них значения аргументов вызова). Список живёт
    // в виде `Method { parameters }` - у класса и хранения поля параметров нет:
    // заглавная главнее `()`, объявление `Name(n: U8) { }` - класс без параметров.
    let mut parameterLinks: Vec< Arc<RwLock<Structure>> > = Vec::new();
    if isMethodForm
    {
      if let Some(parameters) = &parameters
      {
        for parameter in parameters
        {
          let parameterStructure: Structure = Structure::new(
            parameter.0.toString(),
            StructureMut::Constant, // todo По идее надо еще читать правила mut (в `getStructureParameters`).
            // Параметр - хранение: ячейка со своим ограничением (`n: U8`),
            // значение приходит при вызове (`procedure.rs`).
            //
            // Объединение типов `n: U8 | String`: набор `вариантов` хранится в виде,
            // как и у обычного объявления; `вариант` подбирается при каждом вызове.
            //
            StructureKind::Storage
            {
              dataType: parameter.1.clone(),
              unionTypes: match &parameter.1
              {
                StorageType::Union(variants) => Some(variants.clone()),
                _ => None
              }
            },
            None,
            None
          );
          parameterLinks.push(Arc::new(RwLock::new(parameterStructure)));
        }
      }
    }

    // Вид из синтаксиса: параметры и результат есть только у метода.
    //
    // Результат - объявленный тип `name(...) -> U8` (`newStructureResultType`):
    // `None` => процедура, `Some` => функция. У класса результата нет:
    // вызов заглавного имени всегда `None`; у хранения тоже - его тело
    // значение не возвращает, поэтому `-> T` при объявлении хранения не читается.
    let kind: StructureKind = if isCapitalized {
      StructureKind::Class
    } else if isMethodForm
    {
      StructureKind::Method
      {
        parameters: parameterLinks.clone(),
        result: newStructureResultType
          .map(|newStructureResultType| Token::newEmpty(*newStructureResultType))
      }
    } else
    {
      // Хранение: тип есть только у него (`StorageType` заведён только для этого
      // вида), из синтаксиса блока он не читается - как у класса и метода, `None`.
      StructureKind::Storage
      {
        dataType: StorageType::Primitive(PrimitiveType::None),
        unionTypes: None
      }
    };

    // Создаём новую структуру.
    let mut newStructure: Structure =
      Structure::new(
        Some(newStructureName),
        StructureMut::Constant, // todo По идее надо вычислять из синтаксиса.
        kind,
        Some(lineLines),
        Some(parentLink.clone())
      );
    newStructure.isFfiBlock = isFfi;

    // Параметры - первые дети метода: значения аргументов вызова пишутся
    // в первые `parameters.len()` детей (см. `procedure.rs`).
    for parameterLink in parameterLinks {
      newStructure.pushStructure(parameterLink);
    }

    // `[ffi]` только маркер `isFfiBlock`. Запуск тела — как у обычной структуры:
    // метод ждёт вызова, а хранение и класс (заглавная, с `()` или без) исполняются
    // при объявлении один раз: так `x { 10; f() }` и `X { y := f() }` ведут себя как линейная запись.
    let newStructureLink: Arc<RwLock<Structure>> = Arc::new(RwLock::new(newStructure));

    if isMethodForm || isCapitalized
    { // Метод виден по имени сразу: его тело ждёт вызова. Класс тоже виден в своём теле:
      // посчитанных элементов у него нет, чтение ссылки на себя тело заново не исполняет.
      parentLink.write().unwrap()
        .pushStructure(newStructureLink.clone());

      if !isMethodForm {
        readStructureLines(newStructureLink);
      }
    } else
    { // Хранение исполняет тело до того, как имя появится в родителе. Пока тело
      // исполняется, хранение себя по имени не видит - как `a := a` в линейной записи:
      // поиск уходит вверх мимо владельца, поэтому `a { b := a }` даёт `b = None`,
      // а не ссылку на ещё не посчитанное хранение, и зацикливание невозможно.
      // После объявления чтение прежнее: одна линия - её элемент, несколько - ссылка.
      readStructureLines(newStructureLink.clone());
      parentLink.write().unwrap()
        .pushStructure(newStructureLink);
    }
    return true;
  }

  // -----------------------------------------------------------------------------------------------

  false

  // -----------------------------------------------------------------------------------------------
}

// =================================================================================================
