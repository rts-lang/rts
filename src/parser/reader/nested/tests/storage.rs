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
    x1 := x
    x2 := x
  "#);
  checkStructure!(mainLink, "count", value "1");
  checkStructure!(mainLink, "x1", value "1");
  checkStructure!(mainLink, "x2", value "1");
}

/// Элемент хранилища - результат линии, а не сама линия.
/// 
/// Потому что: `всё есть структура`, а не `всё есть линия`.
/// 
#[test]
fn lineResult() -> ()
{
  checkStructure!(
    r#"
    a {
      10
      10 + 20  # <- Вложенная структура вычисляется при чтении линии.
      7
    }
    a1 := a.1
    "#,
    "a1", value "30"
  );
}

/// Методы могут вернуть результат или не вернуть и он останется в хранении.
#[test]
fn methods() -> ()
{
  // Процедура.
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a {
      10
      println(1)  # <- Вывод и процедуры не имеют результат.
      20
    }
    a0 := a.0
    a1 := a.1
    a2 := a.2
  "#);
  checkStructure!(mainLink, "a0", value "10");
  checkStructure!(mainLink, "a1", type None);
  checkStructure!(mainLink, "a2", value "20");
  
  // Функция.
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    ab() -> U8 {
      = 30
    }
    a {
      10
      ab()  # <- Функция вернула результат.
      20
    }
    a0 := a.0
    a1 := a.1
    a2 := a.2
  "#);
  checkStructure!(mainLink, "a0", value "10");
  checkStructure!(mainLink, "a1", value "30");
  checkStructure!(mainLink, "a2", value "20");
}

/// Индекс и имя в `TokenType::Link` на структуру.
#[test]
fn staticLinks() -> ()
{
  let mainLink: Arc<RwLock<Structure>> = runCode!(r#"
    a {
      10
      k := 20
    }
    a1 := a.1  # <- Структура по `.1` это `k`.
    ak := a.k  # <- Прямое обращение к структуре по имени.
  "#);
  checkStructure!(mainLink, "a1", value "20");
  checkStructure!(mainLink, "ak", value "20");
}

/// Элемент за пределами хранилища.
#[test]
fn outOfBounds() -> ()
{
  checkStructure!(
    r#"
    a { 10 }
    a5 := a.5  # <- Такого элемента не было.
    "#,
    "a5", type None
  );
}

/// Пока структура читается, хранилище игнорирует обращения к себе.
#[test]
fn selfReference() -> ()
{
  checkStructure!(
    r#"
    a {
      b := a  # <- Не видит самого себя.
    }
    ab := a.b  # <- Просто пустая.
    "#,
    "ab", type None
  );

  checkStructure!(
    r#"
    a {
      x := 1
      b := a  # <- Не видит самого себя.
    }
    ab := a.b  # <- Просто пустая.
    "#,
    "ab", type None
  );
}

/// Чтение хранилища после объявления: несколько линий - ссылка на себя.
///
/// todo Через ссылку чтение не идёт - это будущая зона `&`/`*`.
///
#[test]
fn linkToStructure() -> ()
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

// =================================================================================================
// Динамическая ссылка.

/// Динамическая ссылка с оператором внутри.
#[test]
fn dynamicLinkOperators() -> ()
{
  checkStructure!(
    r#"
    a { 10; 20 }
    link := a.[0 + 1]  # <- То же самое, что `a.1`.
    "#,
    "link", value "20"
  );

  checkStructure!(
    r#"
    a { 10; 20 }
    link := a.[0+1]  # <- То же самое, что `a.1`.
    "#,
    "link", value "20"
  );
}

/// Динамическая ссылка со строкой внутри.
#[test]
fn dynamicLinkString() -> ()
{
  checkStructure!(
    r#"
    a {
      b := 7
    }
    link := a.["b"]  # <- То же самое, что `a.b`.
    "#,
    "link", value "7"
  );
}

/// Обращение к несуществующей структуре в динамической ссылке.
#[test]
fn dynamicLinkMissing() -> ()
{
  checkStructure!(
    r#"
    a { 10 }
    link := a.["zz"]  # <- `a.zz` не существует.
    "#,
    "link", type None
  );
}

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
