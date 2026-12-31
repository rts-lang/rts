use crate::parser::structure::storageType::union::union;
use crate::parser::structure::structure::{Structure, StructureKind};
use crate::parser::testing::{checkStructure, getStructure, runCode};
use std::sync::{Arc, RwLock};
// =================================================================================================

/// `Storage` структура с вложением исполняется один раз при объявлении.
///
/// `bump()` увеличивает `count` и возвращает его - счётчик запусков.
/// 
#[test]
fn runsOnceAtDeclaration() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    count~ := 0  # <- Ожидает перезаписи значения.
    bump() {
      count = count + 1  # <- Получем новое значение `+= 1`.
      = count  # <- Отдаём результат текущей структуры.
    }
    x {
      bump()  # <- Читается один раз.
    }
    r := x
    s := x
  "#);
  checkStructure!(mainLink, "count", value "1");
  checkStructure!(mainLink, "r", value "1");
}

/// Элемент хранилища - результат линии, а не сама линия.
/// 
/// Потому что: `всё есть структура`, а не `всё есть линия`.
/// 
#[test]
fn elementIsLineResult() -> ()
{
  checkStructure!(
    r#"
    a {
      10
      10 + 20  # <- Вложенная структура вычисляется при чтении линии.
      7
    }
    r := a.1
    "#,
    "r", value "30"
  );
}

/// Линия запустилась и не создала результат, значение у неё `None`.
#[test]
fn actionLineIsNoneElement() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a {
      10
      println(1)  # <- Вывод и остаток `None` так как это `процедура`.
      20
    }
    r := a.1
    s := a.2
  "#);
  checkStructure!(mainLink, "r", type None);
  checkStructure!(mainLink, "s", value "20");
}

/// Индекс и имя в `TokenType::Link` на другую структуру: `a.1` и `a.k`.
#[test]
fn numberAndNameAreOneElement() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a {
      10
      k := 20
    }
    r := a.1  # <- Структура по `.1` это `k`.
    s := a.k  # <- Прямое обращение к структуре по имени.
  "#);
  // checkStructure!(mainLink, "a.0", value "10"); todo Не сработает т.к. элемент - не структура.
  checkStructure!(mainLink, "r", value "20");
  checkStructure!(mainLink, "s", value "20");
}

/// Элемент за пределами хранилища - `None`.
#[test]
fn outOfBoundsIsNone() -> ()
{
  checkStructure!(
    r#"
    a { 10 }
    r := a.5  # <- Такого элемента не было.
    "#,
    "r", type None
  );
}

/// Ссылка на себя внутри тела хранилища - `None`: пока тело исполняется, хранилище
/// себя по имени не видит, как `a := a` в линейной записи. И в одной линии, и в нескольких.
#[test]
fn selfReferenceIsNone() -> ()
{
  checkStructure!(
    r#"
    a {
      b := a  # <- Не видит самого себя.
    }
    r := a.b  # <- Просто пустая.
    "#,
    "r", type None
  );

  checkStructure!(
    r#"
    a {
      x := 1
      b := a  # <- Не видит самого себя.
    }
    r := a.b  # <- Просто пустая.
    "#,
    "r", type None
  );
}

/// Чтение хранилища после объявления: несколько линий - ссылка на себя.
///
/// todo Через ссылку чтение не идёт - это будущая зона `&`/`*`.
///
#[test]
fn readByLinkAfterDeclaration() -> ()
{
  checkStructure!(
    r#"
    a {
      10
      20
    }
    b := a  # <- Ссылка на `a`.
    "#,
    "b", type Link
  );
}

/// У `StructureKind::Storage` не может быть результата - только у методов.
#[test]
fn ignoresResultType() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a -> U8 { 10 }
  "#);

  let storage: Arc<RwLock<Structure>> = getStructure(&mainLink, "a");
  assert!(matches!(storage.read().unwrap().kind, StructureKind::Storage { .. })); // todo По сути надо чтобы макрос `checkStructure!` имел `kind` проверку.
}

// =================================================================================================

/// Проверяет тип у структуры с вложением.
#[test]
#[ignore = "У структуры с вложением нет проверки типа сейчас"]
fn stype() -> ()
{
  checkStructure!(
    r#"
    a: U8 {  # <- Тип задаёт рамку хранения структур внутри.
      10
      20
    }
    "#,
    "a", stype U8
  );
}

/// Проверяет `union` тип у структуры с вложением.
#[test]
#[ignore = "У структуры с вложением нет проверки union типа сейчас"]
fn utype() -> ()
{
  checkStructure!(
    r#"
    a: U8 | String {  # <- `union` задаёт рамку хранения структур внутри.
      10
      "text"
    }
    "#,
    "a", utype union![U8, String]
  );
}

// =================================================================================================

// todo `mut` тесты тут. Но стоит помнить, что линейная запись - тоже может создавать `nested`. 

// =================================================================================================
