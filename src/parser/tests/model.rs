use crate::parser::structure::structure::Structure;
use crate::parser::testing::{checkStructure, runCode};
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

// Модель структур: хранение, класс, метод.
//
// - Вид берётся из объявления, заглавная буква главнее `()`:
//   `Name { }` и `Name(...) { }` - класс, `name(...) { }` - метод, `name { }` - хранение.
// - Тело хранения и класса исполняется один раз при объявлении, тело метода - только при вызове.
//   Вызов заглавного имени всегда `None`: класс не запускается, запуск только у строчных.
// - Элемент хранения `a.N` - токен линии, замороженный своим результатом при объявлении;
//   у класса и метода `a.N` - `None`.
// - Ссылка на себя в теле хранения - `None`: пока тело исполняется, хранение себя
//   по имени не видит, как `a := a` в линейной записи. После объявления хранение
//   читается: одна линия - её элемент, несколько - ссылка.
// - `d: Name` копирует члены класса, `d: a` допускает только элементы хранения `a`.

// =================================================================================================
// Хранение.

/// Тело хранения исполняется один раз при объявлении, а чтение его не повторяет.
///
/// `bump()` увеличивает `count` и возвращает его - счётчик запусков.
#[test]
fn storageRunsOnceAtDeclaration() -> ()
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

/// Элемент хранения - результат линии, а не сама линия.
#[test]
fn storageElementIsLineResult() -> ()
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
fn storageActionLineIsNoneElement() -> ()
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
fn storageNumberAndNameAreOneElement() -> ()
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

/// Элемент за пределами хранения - `None`.
#[test]
fn storageOutOfBoundsIsNone() -> ()
{
  checkStructure!(
    r#"
    a { 10 }
    r := a.5
    "#,
    "r", type None
  );
}

/// Ссылка на себя внутри тела хранения - `None`: пока тело исполняется, хранение
/// себя по имени не видит, как `a := a` в линейной записи. И в одной линии, и в нескольких.
#[test]
fn storageSelfReferenceIsNone() -> ()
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

/// Чтение хранения после объявления: несколько линий - ссылка на себя.
/// Через ссылку чтение не идёт - это будущая зона `&`/`*`.
#[test]
fn storageReadByLinkAfterDeclaration() -> ()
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

// =================================================================================================
// Класс.

/// Тело класса исполняется при объявлении: члены доступны сразу.
#[test]
fn classBodyRunsAtDeclaration() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    count~ := 0
    bump() {
      count = count + 1
      = count
    }
    X {
      y := bump()
    }
    r := X.y
  "#);
  checkStructure!(mainLink, "count", value "1");
  checkStructure!(mainLink, "r", value "1");
}

/// У класса нет нумерованных элементов: `X.0` - `None`.
#[test]
fn classHasNoNumberedElements() -> ()
{
  checkStructure!(
    r#"
    X {
      y := 5
    }
    r := X.0
    "#,
    "r", type None
  );
}

/// Класс не запускается: `X()` тело заново не исполняет.
#[test]
fn classIsNotLaunched() -> ()
{
  checkStructure!(
    r#"
    count~ := 0
    bump() {
      count = count + 1
      = count
    }
    X {
      y := bump()
    }
    X()
    "#,
    "count", value "1"
  );
}

// =================================================================================================
// Метод.

/// Тело метода при объявлении не исполняется.
#[test]
fn methodBodyIsNotRunAtDeclaration() -> ()
{
  checkStructure!(
    r#"
    count~ := 0
    m() {
      count = count + 1
    }
    "#,
    "count", value "0"
  );
}

/// Метод снаружи пуст: аргумент вызова оригиналу не достаётся, номеров у метода нет.
#[test]
fn methodOutsideIsEmpty() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    f(n: U8) {
      = n + 1
    }
    x := f(5)
    r := f.n
    s := f.0
  "#);
  checkStructure!(mainLink, "x", value "6");
  checkStructure!(mainLink, "r", type None);
  checkStructure!(mainLink, "s", type None);
}

/// Метод с заглавной буквы - не метод: заглавная главнее `()`.
/// `Twice(n: U8) { }` - класс без параметров, вызов `Twice(4)` - `None`.
#[test]
fn capitalCallIsNone() -> ()
{
  checkStructure!(
    r#"
    Twice(n: U8) {
      = n + n
    }
    r := Twice(4)
    "#,
    "r", type None
  );
}

/// `Test(n: U8) { }` с заглавной - класс: тело исполняется при объявлении,
/// а `(n)` игнорируется - параметр `n` классу не создаётся.
#[test]
fn capitalWithParametersIsClass() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    Test(n: U8) {
      y := 5
    }
    c: Test
    r := c.y
  "#);
  checkStructure!(mainLink, "r", value "5");

  let main: RwLockReadGuard<Structure> = mainLink.read().unwrap();
  let testLink: Arc<RwLock<Structure>> = main
    .getStructureByScope("Test")
    .expect("class Test");
  let test: RwLockReadGuard<Structure> = testLink.read().unwrap();
  assert!(
    test.getStructureByLink("n").is_none(),
    "(n) of a capital declaration must not become a parameter"
  );
}

// =================================================================================================
// Экземпляр класса.

/// `d: X` копирует члены класса.
#[test]
fn instanceCopiesMembers() -> ()
{
  checkStructure!(
    r#"
    X {
      y := 1
    }
    c: X
    r := c.y
    "#,
    "r", value "1"
  );
}

/// Метод экземпляра видит члены экземпляра.
#[test]
fn instanceMethodSeesInstance() -> ()
{
  checkStructure!(
    r#"
    X {
      n := 4
      twice() {
        = n + n
      }
    }
    c: X
    r := c.twice()
    "#,
    "r", value "8"
  );
}

/// Копия берётся на момент назначения типа: позже изменённый класс созданных экземпляров не трогает.
#[test]
fn instanceIsCopyAtAssignment() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    X {
      n~ := 1
      inc() {
        n = n + 1
      }
    }
    c: X
    X.inc()
    d: X
    r := c.n
    s := X.n
    t := d.n
  "#);
  checkStructure!(mainLink, "r", value "1");
  checkStructure!(mainLink, "s", value "2");
  checkStructure!(mainLink, "t", value "2");
}

// =================================================================================================
// Тип-хранение.

/// `c: a` принимает элемент хранения `a`.
#[test]
fn storageTypeAcceptsElement() -> ()
{
  checkStructure!(
    r#"
    a {
      True
      False
    }
    c: a = a.0
    "#,
    "c", value "True"
  );
}

/// Значение вне элементов - `None`.
#[test]
fn storageTypeRejectsOtherValue() -> ()
{
  checkStructure!(
    r#"
    a {
      True
      False
    }
    c: a = 5
    "#,
    "c", type None
  );
}

// =================================================================================================
// Динамическая ссылка.

/// Выражение с оператором внутри `[]`.
#[test]
fn dynamicIndexWithOperator() -> ()
{
  checkStructure!(
    r#"
    a { 10; 20 }
    r := a.[0 + 1]
    "#,
    "r", value "20"
  );

  checkStructure!(
    r#"
    a { 10; 20 }
    r := a.[0+1]
    "#,
    "r", value "20"
  );
}

/// Имя строкой внутри `[]`.
#[test]
fn dynamicNameByString() -> ()
{
  checkStructure!(
    r#"
    a {
      b := 7
    }
    r := a.["b"]
    "#,
    "r", value "7"
  );
}

/// Имя, которого нет, - `None`, а не падение.
#[test]
fn dynamicMissingNameIsNone() -> ()
{
  checkStructure!(
    r#"
    a { 10 }
    r := a.["zz"]
    "#,
    "r", type None
  );
}

// =================================================================================================
