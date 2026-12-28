use crate::parser::structure::structure::{Structure, StructureKind};
use crate::parser::structure::structureType::{PrimitiveType, StructureType};
use crate::parser::testing::{checkStructure, getStructure, runCode};
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

// Виды структур (`StructureKind`): общие поля лежат в `Structure`,
// видовые - в виде, по которому они отсеиваются.
//
// - Параметры и результат видны только у метода: `Method { parameters, result }`.
//   У класса и хранения этих полей нет: `Name(n: U8) { }` - класс, `(n)` игнорируется,
//   `a -> U8 { }` - хранение, `-> U8` игнорируется.
// - Хранение - это ограничение: набор своих элементов. Блочная форма (`a { 10 }`),
//   линейная (`a := 10`), изначальные примитивы (`U8`, `String`) и параметры
//   метода - всё это один вид `Storage`.
// - При глубоком клонировании параметры метода перепривязываются к копии,
//   а результат сбрасывается: вызов копии не должен писать в оригинал.

// =================================================================================================
// Параметры и результат у вида.

/// Параметры метода видны в виде: `f(n: U8) { }` - один параметр `n` типа `U8`.
#[test]
fn methodHasParameters() -> ()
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
    parameter.dataType,
    StructureType::Primitive(PrimitiveType::U8)
  ));
}

/// Результат метода виден в виде: `f() -> U8 { }` несёт тип результата,
/// `f() { }` без него - процедура, результат `None`.
#[test]
fn methodHasResult() -> ()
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

/// У класса и хранения полей параметров и результата нет: `Name(n: U8) { }` -
/// класс, `(n)` игнорируется; `a -> U8 { }` - хранение, `-> U8` игнорируется.
#[test]
fn classAndStorageHaveNoParameters() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    Name(n: U8) { }
    a -> U8 { 10 }
  "#);

  let class: Arc<RwLock<Structure>> = getStructure(&mainLink, "Name");
  assert!(matches!(class.read().unwrap().kind, StructureKind::Class));

  let storage: Arc<RwLock<Structure>> = getStructure(&mainLink, "a");
  assert!(matches!(storage.read().unwrap().kind, StructureKind::Storage));
}

/// Линейная запись - то же хранение: `a := 10` создаёт `Storage`.
///
/// Хранение - это ограничение, набор своих элементов; линейная запись - то же
/// хранение в одну линию, отдельного вида для неё нет.
#[test]
fn linearIsStorage() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a := 10
  "#);
  let a: Arc<RwLock<Structure>> = getStructure(&mainLink, "a");

  assert!(matches!(a.read().unwrap().kind, StructureKind::Storage));
}

/// Линейная и блочная запись - одно и то же: `a := 10` то же самое, что `a { 10 }`.
///
/// Обе формы создают хранение одного вида с одним элементом: значение и элемент
/// линии читаются одинаково, вид структуры совпадает.
#[test]
fn linearIsBlockForm() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a := 10
    b { 10 }
    r := a[0]
    s := b[0]
  "#);

  let a: Arc<RwLock<Structure>> = getStructure(&mainLink, "a");
  let b: Arc<RwLock<Structure>> = getStructure(&mainLink, "b");

  // Один вид: хранение.
  assert!(
    matches!(a.read().unwrap().kind, StructureKind::Storage) &&
    matches!(b.read().unwrap().kind, StructureKind::Storage),
    "`a := 10` and `b {{ 10 }}` must be the same `Storage` kind"
  );

  // Значение читается одинаково.
  checkStructure!(mainLink, "a", value "10");
  checkStructure!(mainLink, "b", value "10");

  // И элемент линии тоже: `a[0]` - то же, что `b[0]`.
  checkStructure!(mainLink, "r", value "10");
  checkStructure!(mainLink, "s", value "10");
}

/// Примитивы - изначально заданные ограничения, это хранение:
/// `U8`, `String` и `argc` живут в `main` с видом `Storage`.
#[test]
fn primitivesAreStorage() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!("");

  for name in ["U8", "String", "argc"]
  {
    let primitive: Arc<RwLock<Structure>> = getStructure(&mainLink, name);
    assert!(
      matches!(primitive.read().unwrap().kind, StructureKind::Storage),
      "primitive `{name}` must be a `Storage` kind"
    );
  }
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

  assert!(matches!(parameter.read().unwrap().kind, StructureKind::Storage));
}

// =================================================================================================
// Клонирование вида.

/// При глубоком клонировании параметры перепривязываются к копии: `Arc` параметра
/// копии - это первый ребёнок копии и не параметр оригинала.
///
/// Иначе вызов копии записал бы значения аргументов в параметры оригинала,
/// и оригинал потерял изоляцию вызова.
#[test]
fn deepCloneRelinksParameters() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    f(n: U8) { }
  "#);
  let f: Arc<RwLock<Structure>> = getStructure(&mainLink, "f");

  let clone: Structure = f.read().unwrap().deepClone();

  let StructureKind::Method { parameters, .. } = &clone.kind else {
    panic!("clone is not a `Method` kind");
  };
  assert_eq!(parameters.len(), 1);

  // Параметр копии - тот же `Arc`, что и первый ребёнок копии.
  let cloneChildren: Vec< Arc<RwLock<Structure>> > =
    clone.structures.read().unwrap().clone().unwrap_or_default();
  assert_eq!(cloneChildren.len(), 1);
  assert!(Arc::ptr_eq(&parameters[0], &cloneChildren[0]));

  // И это не параметр оригинала: у копии свой.
  let original: RwLockReadGuard<Structure> = f.read().unwrap();
  let StructureKind::Method { parameters: originalParameters, .. } = &original.kind else {
    panic!("`f` is not a `Method` kind");
  };
  assert!(!Arc::ptr_eq(&parameters[0], &originalParameters[0]));
}

/// При глубоком клонировании результат метода сбрасывается: копия начинает
/// без значения, `=` внутри тела пишет новый.
///
/// Иначе вызов копии вернул бы результат последнего вызова оригинала,
/// даже если тело в этот раз результата не написало.
#[test]
fn deepCloneResetsResult() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    count~ := 0
    f() {
      count = count + 1
      = count
    }
    f()
  "#);
  let f: Arc<RwLock<Structure>> = getStructure(&mainLink, "f");

  // У оригинала после вызова остаётся значение последнего вызова.
  let original: RwLockReadGuard<Structure> = f.read().unwrap();
  let StructureKind::Method { result, .. } = &original.kind else {
    panic!("`f` is not a `Method` kind");
  };
  assert!(result.is_some(), "original must keep the last call result");
  drop(original);

  // Копия начинается без результата.
  let clone: Structure = f.read().unwrap().deepClone();
  let StructureKind::Method { result, .. } = &clone.kind else {
    panic!("clone is not a `Method` kind");
  };
  assert!(result.is_none(), "clone must start without a result");
}

// =================================================================================================
