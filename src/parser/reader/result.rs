use super::condition::replaceConditionExpression;
use crate::parser::structure::structure::{Structure, StructureKind};
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};
// =================================================================================================

/// Эта функция обрабатывает линию с `return` и определяет куда пишется результат:
/// 
/// - `:=`: В ближайшую именованную [`Structure`] вверх по области видимости;
/// 
/// - `=`: В текущую [`Structure`].
/// 
pub fn searchReturnLine(
  lineLink: Arc<RwLock<Line>>,
  mut tokens: Vec<Token>,
  structureLink: Arc<RwLock<Structure>>
) -> bool
{
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  if tokens.is_empty() {
    return false // Если в линии нет токенов, то мы её не читаем.
  }

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  // Это `return` (`:=`) или результат структуры с (`=`)?
  let firstType: TokenType = *tokens[0].getDataType();
  if !matches!(firstType, TokenType::Equals | TokenType::Creation) {
    return false
  }

  // Любой `StructureKind::Storage` пропустит линию и не будет её считать;
  // Поэтому `unnamed` тоже пропустит эту линию.
  //
  // Это нужно потому, что данный `kind` не может иметь результата как блока -
  // это сломало бы сам смысл и его устройство.
  //
  {
    let current: RwLockReadGuard<Structure> = structureLink.read().unwrap();
    if matches!(current.kind, StructureKind::Storage { .. }) {
      let mut line: RwLockWriteGuard<Line> = lineLink.write().unwrap();
      line.tokens = Some(vec![
        Token::newEmpty(TokenType::None)
      ]);
      
      return true;
    }
  }

  // Удаляем первый токен (`=` или `:=`), чтобы он не мешался.
  tokens.remove(0);

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Редактируемый родитель, поскольку мы собираемся присвоить значение его `result`.
  let newResultData: Token =
  {
    let line: RwLockReadGuard<Line> = lineLink.read().unwrap();
    
    // Структура с условием `= ? True { = 1 }`: `?` + условие заменяются результатом;
    //
    // Структуры выполняются без удержания блокировки.
    if let Some(replaced) =
      replaceConditionExpression(&tokens, &line.lines, &structureLink) {
        tokens = replaced;
      }
    drop(line);
    
    // Используем `expression`, чтобы получить результат выражения.
    let structure: RwLockReadGuard<Structure> = structureLink.read().unwrap();
    structure.expression(&mut tokens)
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  drop(tokens);
  
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Ищем куда писать `result`:
  //
  // - `:=` => Возврат результата только именной `Structure`.
  //           Поднимаемся через `.parent` до первого `name.is_some()`.
  //
  // - `=` => Пишем в текущую `structureLink` - т.е. текущую `Structure`.
  //
  let targetLink: Arc<RwLock<Structure>> = if firstType == TokenType::Creation
  {
    let mut currentLink: Arc<RwLock<Structure>> = structureLink.clone();
    loop
    {
      let current: RwLockReadGuard<Structure> = currentLink.read().unwrap();
      
      // Проверка на наличие имени у `Structure`.
      let hasName: bool = current.name.is_some();
      if hasName {
        break
      }
      
      // Берём нового родителя.
      let parent: Option< Arc<RwLock<Structure>> > = current.parent.clone();
      drop(current);
      
      match parent
      { // Поднимаемся выше, текущая `Structure` тоже была без имени.
        Some(parent) => currentLink = parent,
        // Дошли до самого верха, ничего выше `main` нет — `:=` игнорируется.
        None => return false
      };
    }
    currentLink
  } else {
    structureLink.clone()
  };

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  let mut structure: RwLockWriteGuard<Structure> = targetLink.write().unwrap();

  // Результат пишется только в метод (см. `StructureKind`): `=` пишет в тело,
  // `:=` поднимается до ближайшей именованной структуры. У класса и хранения
  // результата нет - их тело значение не возвращает, писать некуда.
  match &mut structure.kind
  {
    StructureKind::Method { result, .. } | StructureKind::Condition { result } =>
    {
      // Структура ожидает какой-то тип в результате,
      // либо это может быть `TokenType::None`. Но мы просто будем менять `data`.

      if result.is_some()
      { // Вариант, в котором результат ожидает возвращение определённого типа данных.
        if let Some(structureResult) = result
        { // Присваиваем новую data результату.
          structureResult.setData( newResultData.getData() );
        }
      } else
      { // Вариант, в котором тип результата был не указан;
        //
        // Используем `expression`, чтобы получить результат выражения;
        //
        // Присваиваем новый результат.
        *result = Some(newResultData);
      }
    }
    // У остальных видов результата нет: значение никуда не пишется.
    _ => {}
  }

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  // Всё успешно, это был результат.
  true

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
}

// =================================================================================================
