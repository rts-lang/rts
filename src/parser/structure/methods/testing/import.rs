use crate::parser::runCodeFile;
use crate::parser::structure::structure::Structure;
use crate::parser::testing::{checkStructure, createDirectory, relativePath, showStructure, writeCodeFile};
use std::sync::{Arc, RwLock};
// =================================================================================================

// Тесты на `StructureKind::Module` через `import()`.
//
// Путь считается от файла, в котором он написан.

// =================================================================================================

/// Простой импорт одного файла.
#[test]
fn simple() -> ()
{
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let directory: String = createDirectory!();

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let testPath: String = writeCodeFile!(
    &directory,
    r#"
    hello() {{
      := 42
    }}

    value: Usize = 4
    "#
  );

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let testRel: String = relativePath!(&testPath);
  let mainPath: String = writeCodeFile!(
    &directory,
    r#"
    A := import("{testRel}")
    "#
  );

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let main: Arc<RwLock<Structure>> = runCodeFile(&mainPath);

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  checkStructure!(main, "A.hello", stype None);
  checkStructure!(main, "A.value", stype Usize, value "4");

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let _ = std::fs::remove_file(&testPath);
  let _ = std::fs::remove_file(&mainPath);
  let _ = std::fs::remove_dir(&directory);

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
}

// =================================================================================================

/// Дерево импортов по `relative` путям;
/// 
/// Для проверки создаются ручные папки и используются `absolute` пути
/// и далее подгоняются под реальные `relative`.
#[test]
fn nested() -> ()
{
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  // Структура:
  //   dir/
  //     main         — Импортирует `lib/a` и `lib/deep/c`
  //     lib/
  //       a          — Импортирует `b`, вызывает `b.hello()`
  //       b          — `hello() { := "b: hello" }`
  //       deep/
  //         c        — Импортирует `d`, вызывает `d.hello()`
  //         d        — `hello() { := "d: hello" }`
  
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  // Создание директорий.
  
  let directory: String = createDirectory!();
  
  let libraryDirectory: String = format!("{directory}/lib");
  std::fs::create_dir_all(&libraryDirectory).unwrap();
  
  let deepDirectory: String = format!("{libraryDirectory}/deep");
  std::fs::create_dir_all(&deepDirectory).unwrap();

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let bPath: String = writeCodeFile!(
    &libraryDirectory,
    r#"
    hello() {{
      := "b: hello"
    }}
    "#
  );

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let dPath: String = writeCodeFile!(
    &deepDirectory,
    r#"
    hello() {{
      := "d: hello"
    }}
    "#
  );

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let dRel: String = relativePath!(&dPath);
  let cPath: String = writeCodeFile!(
    &deepDirectory,
    r#"
    D := import("{dRel}")
    dHello := D.hello()

    hello() {{
      := "c: hello"
    }}
    "#
  );

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let bRel: String = relativePath!(&bPath);
  let cRelDeep: String = relativePath!(&cPath, "deep");
  let aPath: String = writeCodeFile!(
    &libraryDirectory,
    r#"
    B := import("{bRel}")
    bHello := B.hello()

    hello() {{
      := "a: hello"
    }}

    load() {{
      C := import("{cRelDeep}")
      := C.hello()
    }}
    "#
  );

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let aRel: String = relativePath!(&aPath, "lib");
  let cRel: String = relativePath!(&cPath, "lib/deep");
  let mainPath: String = writeCodeFile!(
    &directory,
    r#"
    A := import("{aRel}")
    C := import("{cRel}")
    "#
  );

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let main: Arc<RwLock<Structure>> = runCodeFile(&mainPath);

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  // `a.rt` импортировал `b.rt`; значение метода модуля вернулось в `bHello`.
  showStructure!(main, "A.bHello", stype);
  checkStructure!(
    main, "A.bHello",
    type String, stype String, value "b: hello"
  );
  checkStructure!(main, "A.hello", stype None);

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  // `c.rt` импортировал `d.rt`; то же для вложенного на уровень глубже.
  showStructure!(main, "C.dHello", stype);
  checkStructure!(
    main, "C.dHello",
    type String, stype String, value "d: hello"
  );
  checkStructure!(main, "C.hello", stype None);

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  let _ = std::fs::remove_file(&bPath);
  let _ = std::fs::remove_file(&aPath);
  let _ = std::fs::remove_file(&dPath);
  let _ = std::fs::remove_file(&cPath);
  let _ = std::fs::remove_file(&mainPath);
  let _ = std::fs::remove_dir(&deepDirectory);
  let _ = std::fs::remove_dir(&libraryDirectory);
  let _ = std::fs::remove_dir(&directory);
  
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
}

// =================================================================================================

// todo Тут тесты `mut`.

// todo `.[]` проверка. По сути это только именные как в `Class`, потому что это не хранилище.

// todo Тесты на то, что `Lib` - это `const`, и она не должна иметь тип. Скорее всего `Any`?
//  `None` она может быть при ошибке импорта - тоже нужен тест. А `Any` наверное потому, что
//  отдельного типа `Module` нет. Я не знаю нужен он или нет. Возможно он был бы нужен, если
//  имел своё особенное поведение по типу `String` или других `Примитивных типов`.

// =================================================================================================
