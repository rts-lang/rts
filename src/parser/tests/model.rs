use crate::parser::structure::structure::Structure;
use crate::parser::testing::{checkStructure, runCode};
use std::sync::{Arc, RwLock};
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
// - `d: Name` копирует члены класса, `d: a` допускает только элементы хранилища `a`.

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

/// `c: a` принимает элемент хранилища `a`.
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
