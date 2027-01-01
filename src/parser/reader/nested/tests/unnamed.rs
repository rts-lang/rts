use crate::parser::structure::structure::{Structure, StructureKind};
use crate::parser::testing::{checkStructure, runCode};
use std::sync::{Arc, RwLock};
// =================================================================================================

/// Пустое объявление `unnamed` структуры как мёртвый код.
#[test]
fn empty() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!("{ }");

  let unnamed: Arc<RwLock<Structure>> =
    mainLink.read().unwrap()
      .structures.read().unwrap()
      .as_ref().unwrap()[0].clone();

  assert!(
    matches!(&unnamed.read().unwrap().kind, StructureKind::Storage { .. }),
    "`unnamed` структура должена быть `StructureKind::Storage`."
  );
}

/// Простое объявление `unnamed` структуры как мёртвый код.
#[test]
fn kind() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!("{ 10 }");
  
  let unnamed: Arc<RwLock<Structure>> =
    mainLink.read().unwrap()
      .structures.read().unwrap()
      .as_ref().unwrap()[0].clone();
  
  assert!(
    matches!(&unnamed.read().unwrap().kind, StructureKind::Storage { .. }),
    "`unnamed` структура должена быть `StructureKind::Storage`."
  );
}

/// Одна `unnamed` структура внутри другой.
#[test]
#[ignore = "Вложенный `unnamed` не создаётся и читается как линия."]
fn two() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!("{ { 10 } }");

  let unnamed: Arc<RwLock<Structure>> =
    mainLink.read().unwrap()
      .structures.read().unwrap()
      .as_ref().unwrap()[0].clone();

  assert!(
    matches!(&unnamed.read().unwrap().kind, StructureKind::Storage { .. }),
    "`unnamed` структура должена быть `StructureKind::Storage`."
  );

  // Вложенный `unnamed` — тоже первый ребёнок: безымянного безымянного.
  let nestedUnname: Arc<RwLock<Structure>> =
    unnamed.read().unwrap()
      .structures.read().unwrap()
      .as_ref().unwrap()[0].clone();

  assert!(
    matches!(&nestedUnname.read().unwrap().kind, StructureKind::Storage { .. }),
    "Вложенная `unnamed` структура должена быть `StructureKind::Storage`."
  );
}

// =================================================================================================

/// `unnamed` структура забирает на себя `=`,
/// а `:=` проходит до именной структуры наверх.
#[test]
fn equal() -> ()
{
  checkStructure!(
    r#"
    f() {
      {
        := 10  # <- Будет пропущено.
      }
    }
    r := f()
    "#,
    "r", stype None
  );

  checkStructure!(
    r#"
    f() {
      {
        = 10  # <- Будет пропущено.
      }
    }
    r := f()
    "#,
    "r", stype None
  );
}

/// Значение внутри `unnamed` структуры не видно снаружи.
#[test]
fn outsideEqual() -> ()
{
  checkStructure!(
    r#"
    {
      x := 10  # <- Структуру не видно снаружи.
    }
    r := x
    "#,
    "r", stype None
  );
}

// =================================================================================================

/// `unnamed` структура читается один раз,
/// потому что оно `StructureKind::Storage`.
#[test]
fn runOnce() -> ()
{
  checkStructure!(
    r#"
    count~ := 0
    bump() { count = count + 1 }
    {
      bump()  # <- Выполнится один раз при чтении структуры.
    }
    r := count
    "#,
    "r", value "1"
  );
}

// =================================================================================================

/// `unnamed` структура пишет куда-то снаружи.
#[test]
fn outside() -> ()
{
  checkStructure!(
    r#"
    a~ := 10  # <- Ожидает перезаписи значения.
    {
      a = 20  # <- Изменяет структуру снаружи.
    }
    r := a
    "#,
    "r", value "20"
  );
}

// =================================================================================================

/// `unnamed` структура становится именной.
#[test]
#[ignore = "Сейчас выдаёт токены и не реализовано."]
fn named() -> ()
{
  // Именная структура забирает хранение.
  checkStructure!(
    r#"
    a := {
      10
    }
    "#,
    "a", value "10"
  );

  // Хранение != удаление через `:=`.
  let mainLink: Arc<RwLock<Structure>> = runCode!(
    r#"
      a := {}
      b := { None }
      
      # А если бы `c := None`, то это явное намерение удалить.
    "#
  );
  checkStructure!(mainLink, "a", stype None);
  checkStructure!(mainLink, "b", stype None);
}

// =================================================================================================
