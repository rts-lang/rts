use crate::parser::structure::structure::{Structure, StructureKind};
use crate::parser::testing::{checkStructure, getStructure, runCode};
use std::sync::{Arc, RwLock};
// =================================================================================================

/// Тело хранения исполняется один раз при объявлении, а чтение его не повторяет.
///
/// `bump()` увеличивает `count` и возвращает его - счётчик запусков.
#[test]
fn runsOnceAtDeclaration() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    count~ := 0
    bump() {
      count = count + 1
      = count
    }
    x {
      bump()
    }
    r := x
    s := x
  "#);
  checkStructure!(mainLink, "count", value "1");
  checkStructure!(mainLink, "r", value "1");
}

/// Элемент хранилища - результат линии, а не сама линия.
#[test]
fn elementIsLineResult() -> ()
{
  checkStructure!(
    r#"
    a {
      10
      10 + 20
      7
    }
    r := a.1
    "#,
    "r", value "30"
  );
}

/// Линия-действие остаётся элементом со своим номером, значение у неё `None`.
#[test]
fn actionLineIsNoneElement() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a {
      10
      println(1)
      20
    }
    r := a.1
    s := a.2
  "#);
  checkStructure!(mainLink, "r", type None);
  checkStructure!(mainLink, "s", value "20");
}

/// Индекс и имя - два адреса одного элемента: `a.1` и `a.k`.
#[test]
fn numberAndNameAreOneElement() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a {
      10
      k := 20
    }
    r := a.1
    s := a.k
  "#);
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
    r := a.5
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
      b := a
    }
    r := a.b
    "#,
    "r", type None
  );

  checkStructure!(
    r#"
    a {
      x := 1
      b := a
    }
    r := a.b
    "#,
    "r", type None
  );
}

/// Чтение хранилища после объявления: несколько линий - ссылка на себя.
/// Через ссылку чтение не идёт - это будущая зона `&`/`*`.
#[test]
fn readByLinkAfterDeclaration() -> ()
{
  checkStructure!(
    r#"
    a {
      10
      20
    }
    b := a
    "#,
    "b", type Link
  );
}

/// У хранилища нет результата: `a -> U8 { 10 }` — хранилище, `-> U8` игнорируется.
///
/// Результат есть только у метода (`StructureKind::Method { result }`).
#[test]
fn ignoresResultType() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a -> U8 { 10 }
  "#);

  let storage: Arc<RwLock<Structure>> = getStructure(&mainLink, "a");
  assert!(matches!(storage.read().unwrap().kind, StructureKind::Storage { .. }));
}

// =================================================================================================
