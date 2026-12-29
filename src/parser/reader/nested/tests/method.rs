use crate::parser::structure::structure::{Structure, StructureKind};
use crate::parser::structure::storageType::{PrimitiveType, StorageType};
use crate::parser::testing::{checkStructure, getStructure, runCode};
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

/// Тело метода при объявлении не исполняется.
#[test]
fn bodyIsNotRunAtDeclaration() -> ()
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
fn outsideIsEmpty() -> ()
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

/// Параметры метода видны в виде: `f(n: U8) { }` - один параметр `n` типа `U8`.
#[test]
fn hasParameters() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    f(n: U8) { }
  "#);
  let f: Arc<RwLock<Structure>> = getStructure(&mainLink, "f");

  let StructureKind::Method { parameters, .. } = &f.read().unwrap().kind else {
    panic!("`f` is not a `Method` kind");
  };

  assert_eq!(parameters.len(), 1);
  let parameter: RwLockReadGuard<Structure> = parameters[0].read().unwrap();
  assert_eq!(parameter.name.as_deref(), Some("n"));
  assert!(matches!(
    parameter.stype(),
    StorageType::Primitive(PrimitiveType::U8)
  ));
}

/// Результат метода виден в виде: `f() -> U8 { }` несёт тип результата,
/// `f() { }` без него - процедура, результат `None`.
#[test]
fn hasResult() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    f() -> U8 { }
    p() { }
  "#);

  let fLink: Arc<RwLock<Structure>> = getStructure(&mainLink, "f");
  let f: RwLockReadGuard<Structure> = fLink.read().unwrap();
  let StructureKind::Method { result, .. } = &f.kind else {
    panic!("`f` is not a `Method` kind");
  };
  assert!(result.is_some(), "declared result type must be visible in the kind");
  drop(f);

  let pLink: Arc<RwLock<Structure>> = getStructure(&mainLink, "p");
  let p: RwLockReadGuard<Structure> = pLink.read().unwrap();
  let StructureKind::Method { result, .. } = &p.kind else {
    panic!("`p` is not a `Method` kind");
  };
  assert!(result.is_none(), "procedure must have no result");
}

/// Параметр метода - хранение: ячейка со своим ограничением (`n: U8`),
/// значение приходит при вызове.
#[test]
fn parametersAreStorage() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    f(n: U8) { }
  "#);
  let f: Arc<RwLock<Structure>> = getStructure(&mainLink, "f");

  let children: Vec< Arc<RwLock<Structure>> > =
    f.read().unwrap().structures.read().unwrap().clone().unwrap_or_default();
  let parameter: &Arc<RwLock<Structure>> = children.first().expect("parameter n");

  assert!(matches!(parameter.read().unwrap().kind, StructureKind::Storage { .. }));
}

// =================================================================================================
