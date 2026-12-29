use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};
use crate::{_exit, _exitCode, _sourcePath};
use crate::parser::readStructureLines;
use crate::parser::structure::ffi::bridge;
use crate::parser::structure::structure::{Structure, StructureKind};
use crate::parser::structure::storageType::{PrimitiveType, StorageType};
use crate::tokenizer::types::line::Line;
#[cfg(not(target_family = "wasm"))]
use std::io;
#[cfg(not(target_family = "wasm"))]
use std::io::Write;
use std::sync::atomic::Ordering;
#[cfg(not(target_family = "wasm"))]
use crate::logger::logger::formatPrint;
use crate::parser::structure::methods::parameters::Parameters;
use crate::tokenizer::types::token::Token;
// =================================================================================================

/// Это набор `процедур-примитивов`, а также работа пользовательских процедур.
///
/// `Процедура` — это разновидность `метода`, которая не возвращает значение.
struct Procedure;

impl Procedure
{
  // ===============================================================================================

  /// Выводит несколько значений;
  ///
  /// Выводит несколько значений и \n в конце.
  fn print(structure: &Structure, parameters: &Parameters, newline: bool) -> ()
  {
    #[cfg(not(target_family = "wasm"))]
    if let Some(parameters) = parameters.getAllExpressions(structure)
    {
      for parameter in parameters.iter()
      {
        formatPrint( parameter.getData().toString().unwrap_or_default().as_str() );
        if newline {
          formatPrint("\n")
        }
        io::stdout().flush().unwrap();
      }
    }
  }

  // ===============================================================================================

  /// Запускаем линию выше заново.
  //
  // todo Должна принимать количество на которое поднимает наверх.
  fn go(structure: &Structure) -> ()
  {
    if let Some(parentLink) = &structure.parent
    { // Получаем ссылку на линию.
      let parent: RwLockReadGuard<Structure> = parentLink.read().unwrap();
      let lineIndexBuffer: usize = parent.lineIndex.get();

      if let Some(lines) = &parent.lines
      {
        let lineLink: Arc<RwLock<Line>> = lines[lineIndexBuffer].clone();

        // Используем линию parent а также сам parent для нового запуска.
        drop(parent);
        // todo Я пока что убрал это, все равно оно давно не работало;
        //  дело в том, что `searchStructure` внутренний метод и я не уверен, что его следует
        //  так использовать. Возможно, есть варианты куда лучше.
        //searchStructure(
        //  &lineLink.read().unwrap(),
        //  parentLink.clone()
        //);
      }
      //
    }
  }

  // ===============================================================================================

  /* todo
  "ex" =>
  { // exit block up
    println!("ex");
  }
  */

  // ===============================================================================================

  /// Завершает чтение всех структур с определённым кодом или кодом ошибки.
  fn exit(structure: &Structure, parameters: &Parameters) -> ()
  {
    if let Some(parameter0) = parameters.getExpression(structure,0)
    {
      _exit.store(true, Ordering::Relaxed);
      _exitCode.store(
        parameter0
          .getData().toString().unwrap_or_default()
          .parse::<i32>().unwrap_or(1),
        Ordering::Relaxed
      );
    }
  }

  // ===============================================================================================
}

// =================================================================================================

impl Structure
{
  // ===============================================================================================

  /// Запускает стандартные процедуры;
  /// Процедура — это такая структура, которая не возвращает результат.
  ///
  /// Но кроме того, запускает не стандартные методы;
  /// Из нестандартных методов, процедуры могут вернуть результат,
  /// в таком случае, их следует считать функциями.
  //
  // todo Вынести все стандартные варианты в отдельный модуль (теперь когда #68, надо ли?)
  //
  // todo Кстати было замечено что 2 и последующие параметры могут обрабатывать не верно, а 1 норм.
  //   Пример был когда у 2 параметра `None` — то его не видно, а 1 был виден, при проверках `type`/`stype`.
  pub fn procedureCall(&self, structureName: &str, parameters: Parameters) -> ()
  {
    // Запуск только у строчных имён. Заглавная буква - класс (см. `nested.rs`):
    // класс не запускается, `Name()` всегда `None`, даже если объявлен как `Name() { }`.
    if structureName.starts_with(|c: char| c.is_lowercase()) // todo if -> match
    { // Если название в нижнем регистре — то это точно процедура.
      match structureName
      { // Проверяем на сходство стандартных функций
        "println" => Procedure::print(self, &parameters, true),
        "print" => Procedure::print(self, &parameters, false),
        "go" => Procedure::go(self),
        "exit" => Procedure::exit(self, &parameters),
        // -----------------------------------------------------------------------------------------
        _ =>
        { // Если не найдено совпадений среди стандартных процедур,
          // значит это нестандартный метод.
          if let Some(calledStructureLink) = self.getStructureByScope(structureName)
          {
            // 1. Вычисляем значения переданных аргументов в контексте вызывающей стороны;
            // Они здесь точно есть, но в Some мы оборачиваем чтобы не делать clone ниже при take.
            let mut parametersValues: Vec<Option<Token>> = parameters
              .getAllExpressions(self)
              .unwrap_or_default()
              .into_iter()
              .map(Some)
              .collect();

            // Глубоко клонируем структуру метода — изоляция вызова: аргументы, локальные
            // переменные и изменения body не попадают в оригинал и не видны следующему
            // вызову. parent остаётся ссылкой на оригинал (нужно для scope поиска вверх).
            let calledClone: Arc<RwLock<Structure>> =
              Arc::new(RwLock::new(calledStructureLink.read().unwrap().deepClone()));

            // 2. Присваиваем значения параметрам КЛОНА.
            // Параметры берутся из вида: `parameters` есть только у метода,
            // у хранения и класса этого поля нет - их вызов аргументы не получает.
            // Оригинал метода аргументов не получает: `f.n` снаружи - `None`.
            let parameterLinks: Vec< Arc<RwLock<Self>> > =
              match &calledClone.read().unwrap().kind
              {
                StructureKind::Method { parameters, .. } => parameters.clone(),
                _ => Vec::new()
              };

            for (idx, calledStructureStructureLink) in parameterLinks.iter().enumerate()
            {
              if idx < parametersValues.len()
              { // Проходит по количеству параметров вида: значение каждого
                // аргумента попадает в свою структуру-параметр.
                let mut calledStructureStructure: RwLockWriteGuard<Self> =
                  calledStructureStructureLink.write().unwrap();

                // Забираем токен один раз
                let mut token: Token = parametersValues[idx].take().unwrap(); // Здесь токен еще точно есть.

                // Приводим значение под тип параметра.
                //
                // todo:
                //  Кстати не должен ли `getAllExpressions()` сам делать приведение?
                //  Много таких мест в коде с params.
                //
                // Тип есть только у вида `Storage` (параметр - хранение), вместе
                // с объединением: под каждый вызов подбирается свой вариант.
                if let StructureKind::Storage { dataType, unionTypes } =
                  &mut calledStructureStructure.kind
                {
                  match unionTypes.clone()
                  { // Объединение `n: U8 | String`: под каждый вызов подбирается свой вариант.
                    Some(variants) =>
                    {
                      *dataType = StorageType::Union(variants).normalizeUnion(&mut token);
                    }
                    None =>
                    { // Одиночный тип параметра: `n: U8`.
                      dataType.castToken(&mut token);
                    }
                  }
                }

                // ABI-композит `String`: `.pointer`/`.length`;
                //
                // Считаем до перемещения токена в `lines` ниже.
                let stringFields: Option<[Arc<RwLock<Self>>; 2]> =
                  if calledStructureStructure.stype() == StorageType::Primitive(PrimitiveType::String) {
                    bridge::stringFields(&token)
                  } else {
                    None
                  };

                // Устанавливаем `lines` параметра как линию с одним токеном – переданным значением.
                calledStructureStructure.lines = Some(vec![
                  Arc::new(RwLock::new(Line {
                    tokens: Some(vec![token]),
                    lines: None
                  }))
                ]);

                if let Some(fields) = stringFields
                { // Сбрасываем возможные поля с предыдущего вызова — `pushStructure`
                  // только добавляет, а `calledStructureStructure` переиспользуется
                  // между вызовами (см. todo Выше про отсутствие копии структуры).
                  *calledStructureStructure.structures.write().unwrap() = None;
                  for field in fields { calledStructureStructure.pushStructure(field); }
                }
              }
            }

            // 3. Запускаем исполнение тела функции.
            // Пока оно исполняется, "текущий файл" — тот, где функция написана
            // (нужно для import() внутри функции из импортированного файла).
            //
            let calledSourcePath: Option<Arc<String>> =
              calledStructureLink.read().unwrap().sourcePath.clone();
            let previousSourcePath: Option<Arc<String>> =
              _sourcePath.with(|sourcePath| sourcePath.borrow().clone());
            _sourcePath.with(|sourcePath|
              *sourcePath.borrow_mut() = calledSourcePath
            );
            readStructureLines(calledClone.clone());
            _sourcePath.with(|sourcePath|
              *sourcePath.borrow_mut() = previousSourcePath
            );
            // Переносим `result` из вида копии в вид оригинала, чтобы caller `function.rs`
            // мог прочитать его через `getStructureByScope`.
            //
            // Результат есть только у метода (см. `StructureKind`): вызов структуры
            // другого вида (например, хранения) тело исполняет, но значение некуда
            // перенести - такой вызов всегда `None`.
            //
            // todo Процедура не должна писать `.result` никогда. Но для `function` можно
            //  передать флаг сюда — тогда менять логику конкретно под их запуски.
            let clonedResult: Option<Token> = match &calledClone.read().unwrap().kind
            {
              StructureKind::Method { result, .. } => result.clone(),
              _ => None
            };
            if let StructureKind::Method { result, .. } =
              &mut calledStructureLink.write().unwrap().kind
            {
              *result = clonedResult;
            }
          }
        }
        // -----------------------------------------------------------------------------------------
      }
      // Всё успешно, это была стандартная процедура.
    } // Заглавное имя не запускается: заглавная - класс, запускать нечего.
  }

  // ===============================================================================================
}

// =================================================================================================
