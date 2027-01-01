use crate::parser::structure::structure::{Structure, StructureKind};
use crate::parser::testing::{checkStructure, getStructure, runCode};
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

/// Тело класса исполняется при объявлении: члены доступны сразу.
#[test]
fn bodyRunsAtDeclaration() -> ()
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
    xy := X.y
  "#);
  checkStructure!(mainLink, "count", value "1");
  checkStructure!(mainLink, "xy", value "1");
}

/// У класса нет нумерованных элементов: `X.0` - `None`.
#[test]
fn hasNoNumberedElements() -> ()
{
  checkStructure!(
    r#"
    X {
      y := 5
    }
    x0 := X.0
    "#,
    "x0", type None
  );
}

/// Класс не запускается: `X()` тело заново не исполняет.
#[test]
fn isNotLaunched() -> ()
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
    result := Twice(4)
    "#,
    "result", type None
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
    cy := c.y
  "#);
  checkStructure!(mainLink, "cy", value "5");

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

/// У класса нет параметров: `Name(n: U8) { }` — класс, `(n)` игнорируется.
///
/// Заглавная буква главнее `()`: список параметров у класса не создаётся.
#[test]
fn ignoresParameterList() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    Name(n: U8) { }
  "#);

  let class: Arc<RwLock<Structure>> = getStructure(&mainLink, "Name");
  let classGuard: RwLockReadGuard<Structure> = class.read().unwrap();
  assert!(matches!(classGuard.kind, StructureKind::Class));

  // Параметр `n` не создан: у класса нет параметров.
  assert!(
    classGuard.getStructureByLink("n").is_none(),
    "(n) of a capital declaration must not become a parameter"
  );
}

// =================================================================================================

// todo `mut` тесты тут.

// todo `Name { = 5 }` по сути невозможен? `:=`/`=` Это же не метод или блок `Condition`.
//  Тогда его следует закрыть как `Storage` + тесты?

// todo `.[]` тесты тут. Но только именные и поэтому что-то будет если не именные. `None`?

// todo Могут быть ещё более сложные примеры методов и хранения по идее здесь - их же тоже надо проверять?

// =================================================================================================
