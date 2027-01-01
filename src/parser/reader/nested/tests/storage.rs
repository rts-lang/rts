use crate::parser::structure::storageType::union::union;
use crate::parser::structure::structure::Structure;
use crate::parser::testing::{checkStructure, runCode};
use std::sync::{Arc, RwLock};
// =================================================================================================

/// `:=` и `=` не работают внутри `StructureKind::Storage`.
///
/// А `None` результаты везде одинаковы.
///
#[test]
fn emptyAndResult() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a { = 10 }
    b { := 20 }
    
    c { = 10; 20 }
    d { := 20; 30 }
    cc := c.1  # todo Временно, пока это линии, а не структуры.
    dd := d.1  # todo Временно, пока это линии, а не структуры.
    
    e { None }  # Это структура для хранения.
    f {}  # Это тоже.
    
    # А вот `g := None` было бы удалением, потому что оно не создаёт хранение
    # через `{}`, и это является явным намерением через `:=` удалить структуру.
    # Например `g := { None }` уже не удаление, а создание структуры для хранения.
  "#);
  
  checkStructure!(mainLink, "a", type None);
  checkStructure!(mainLink, "b", type None);
  
  checkStructure!(mainLink, "c", type None);
  checkStructure!(mainLink, "d", type None);
  
  //checkStructure!(mainLink, "c.1", value "20"); // todo Он не ищет линии, поэтому будет ошибка.
  //checkStructure!(mainLink, "d.1", value "30"); // todo Он не ищет линии, поэтому будет ошибка.
  // todo Потому что там должны быть структуры, но сейчас это не так. Поэтому другая проверка.
  checkStructure!(mainLink, "cc", value "20");
  checkStructure!(mainLink, "dd", value "30");
  
  checkStructure!(mainLink, "e", type None);
  checkStructure!(mainLink, "f", type None);
}

// =================================================================================================

/// `Storage` структура с вложением исполняется один раз при объявлении.
///
/// `bump()` увеличивает `count` и возвращает его - счётчик запусков.
/// 
#[test]
fn runsOnce() -> ()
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
  checkStructure!(
    r#"
    a -> U8 { 10 }
    "#,
    "a", kind Storage
  );
}

// =================================================================================================

/// Проверяет тип у структуры с вложением.
#[test]
#[ignore = "У структуры с вложением нет проверки типа сейчас."]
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
#[ignore = "У структуры с вложением нет проверки `union` типа сейчас."]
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

// todo `.[]` тесты не вынесены из `model.rs`.

// =================================================================================================

/// `unnamed` структура становится именной.
/// 
/// На самом деле `unnamed` структуры здесь не создаётся, а создаётся сразу `named`;
/// потому что `unnamed` не имеет `mut` и многие параметры и `named` всё равно пришлось
/// бы их создавать самому с нуля с приоритетом выше, чем был изначальный `unnamed`.
/// 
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
