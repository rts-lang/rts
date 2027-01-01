use super::result::searchReturnLine;
use super::search::searchStructure;
use super::tags::searchFfiStructure;
use crate::_exit;
use crate::parser::structure::ffi::bridge;
use crate::parser::structure::ffi::scopeStack;
use crate::parser::structure::structure::{Structure, StructureKind};
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use std::sync::atomic::Ordering;
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

// Обрабатывает последовательности из `Token`:
// 
// - Читает `Token` ⟶ вложения или одиночные;
//
// - Читает последовательности из `Token` ⟶ `Line`;
//
// - Создаёт `Structure`.
//
// Всё это приводит к работе/вычислению этих записей как кода.
//
//
// `expression` — это набор `Token`, который позволяет получить их результат.
//
// `Поиск` в данном случае — нахождение последовательностей, которые парсер не просто читает,
// а запускает в процессе чтения. Т.е. они имеют семантическое значение.

// =================================================================================================

/// Эта функция занимается чтением [`Structure`] по ссылке на неё.
/// 
/// [`Structure`] — это набор [`Line`] из [`Token`]. Поэтому он ищет те конструкции/выражения,
/// которые способен обработать и тем самым запускает последовательности токенов.
//
// todo Исправить переполнение стека.
pub fn readStructureLines(structureLink: Arc<RwLock<Structure>>) -> ()
{
  // -----------------------------------------------------------------------------------------------

  // `isFfiBlock` — структура помечена тегом `[ffi]`.
  //
  // Пока читаем её линии, держим слот в FFI scope-стеке,
  // чтобы FFI вызовы внутри шли в этот `scope`.
  //
  // Сам `scope` создаётся лениво при первом FFI-вызове внутри.
  let isFfi: bool = structureLink.read().unwrap().isFfiBlock;
  if isFfi {
    scopeStack::enterFfiBlock();
  }

  // -----------------------------------------------------------------------------------------------

  // Получаем сколько линий вложено в структуру.
  let linesLength: usize =
  {
    let structure: RwLockReadGuard<Structure> = structureLink.read().unwrap();
    match &structure.lines {
      // Если линии есть, значит получаем сколько их необходимо прочитать.
      Some(lines) => lines.len(),
      // Если нет линий, то не читаем.
      None => return
    }
  };

  // -----------------------------------------------------------------------------------------------

  // Хранение исполняется один раз: линия-выражение после исполнения замораживается
  // своим результатом (см. `storageLineElement`). У класса и метода линии остаются исходными:
  // у класса элементы не читаются, тело метода исполняется на клоне при вызове.
  let freezeLines: bool =
  {
    let structure: RwLockReadGuard<Structure> = structureLink.read().unwrap();
    matches!(structure.kind, StructureKind::Storage { .. })
  };

  // -----------------------------------------------------------------------------------------------

  // Выполнение программы происходит до тех пор:
  //
  // - Пока не будет прочитаны все линии;
  //
  // - Пока не будет вызван `_exitCode` на `true`.
  //
  let mut lineLink: Arc<RwLock<Line>>;
  while !_exit.load(Ordering::Relaxed)
  {
    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    
    let lineIndex: usize = structureLink.read().unwrap().lineIndex.get();
    // Если все линии будут прочитаны — мы выйдем;
    // Это также защита от чтения линий за списком.
    if lineIndex >= linesLength {
      break;
    }

    lineLink =
    { // Получаем ссылку на линию через чтение текущей структуры;
      // Берём линию по индексу линии (она точно будет, поскольку выше мы это проверили).
      let structure: RwLockReadGuard<Structure> = structureLink.read().unwrap();
      let lines: &Vec< Arc<RwLock<Line>> > = structure.lines.as_ref().unwrap();
      lines[lineIndex].clone() // Клонируем нужную линию по индексу.
    };
    let line: RwLockReadGuard<Line> = lineLink.read().unwrap();
    
    // Проверяем, если линия пустая на токены, то не читаем и идём дальше.
    if line.tokens.is_none()
    {
      structureLink.read().unwrap().lineIndex.set(lineIndex + 1);
      continue;
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    
    // Если всё хорошо, то начинаем читать линии через специальные функции.

    // Ищем FFI структуру.
    if !searchFfiStructure(&line, structureLink.clone())
    {
      // Ищем структуры.
      if !searchStructure(&line, structureLink.clone())
      {
        // Читаем return.
        let tokens: &mut Vec<Token> =
          &mut line
            .tokens.clone() // Клонируем токены, для сохранения возможности повторного запуска.
            // todo Кстати не понятно, нужно ли клонировать. Дело в том, что в нужных местах сами
            //  структуры уже клонированы. Например методы так делают. А обычному коду по идее
            //  это не к чему, ведь он запускается один раз. Хотя возможно если речь о ветвлениях
            //  или возвратах назад через `go`, то это необходимо.
            .unwrap_or_default(); // todo Плохо.
        drop(line);
        if !searchReturnLine(
          lineLink.clone(),
          tokens.clone(), // Клонируются ещё раз, потому что могут быть изменены.
          structureLink.clone()
        )
        {
          // Ищем линейные структуры.

          // Линия-оператор: результат никому не нужен (`lib.print(x)`).
          let lineResult: Token = structureLink.read().unwrap()
            .expressionWith(tokens, &bridge::FfiExpect::Discard);

          // Хранение: линия замораживается своим результатом. Элемент `a.N` - это
          // токен линии, отдельного списка элементов нет. Линии-определения
          // (`k := 20`, `k { }`) сюда не попадают: их читает `searchStructure`,
          // их линии остаются исходными, а элементом читается значение структуры.
          if freezeLines {
            lineLink.write().unwrap().tokens = Some(vec![lineResult]);
          }
        }
      } else
      { // `searchStructure` обработал структуру.
        //
        // Например, структуру с условием (`?`); Если после этого у структуры появился `result` —
        // внутри структуры был `:=`, который поднялся до этой структуры. Прерываем чтение.
        //
        // Результат есть только у метода (см. `StructureKind`): `:=` в теле класса
        // и хранения писать некуда — их тело не прерывается.
        let hasResult: bool = match &structureLink.read().unwrap().kind
        {
          StructureKind::Method { result, .. } => result.is_some(),
          StructureKind::Condition { result } => result.is_some(),
          _ => false
        };
        if hasResult {
          break
        }
      }
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

    // Идём дальше
    let structure: RwLockReadGuard<Structure> = structureLink.read().unwrap();
    structure.lineIndex.set(structure.lineIndex.get() + 1);

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  }

  // -----------------------------------------------------------------------------------------------

  // Сбрасываем указатель линий для текущей структуры на `0`
  // для того чтобы можно было запускать повторно.
  structureLink.read().unwrap().lineIndex.set(0);

  // FFI-обёртка: снимаем свой слот со стека.
  //
  // Внутри `scope` дропается (если был создан) вместе с библиотеками
  // и `AllocatedMemory`, привязанными к нему. Делаем это после сброса
  // `lineIndex`, чтобы можно было перезапустить структуру — повторный запуск
  // снова пушнет свой слот.
  if isFfi {
    scopeStack::exitFfiBlock();
  }

  // -----------------------------------------------------------------------------------------------
}

// =================================================================================================
