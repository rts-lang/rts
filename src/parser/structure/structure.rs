use crate::_sourcePath;
use crate::parser::structure::ffi::bridge::{callExternal, callExternalWithScope, FfiExpect};
use crate::parser::structure::ffi::scopeStack;
use crate::parser::structure::methods::parameters::Parameters;
use crate::parser::structure::primitives::{isCapitalizedName, isPrimitiveName};
use crate::parser::structure::storageType::{PrimitiveType, StorageType};
use crate::tokenizer::tokenizer::readTokensSimple;
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
use std::cell::Cell;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};
// =================================================================================================

/* 
  Структура, которая представляет свободную ячейку данных в памяти;
  имеет свои настройки, место хранения.
*/

// =================================================================================================

/// Обозначает уровень возможного изменения структуры.
#[derive(Clone, PartialEq, Eq)]
pub enum StructureMut
{
  /// Ожидает первое значение и становится `Constant`.
  /// 
  /// ```text
  /// a: U8 # Ожидает пепрвое значение
  /// a = 10 # Здесь станет константой
  /// ```
  Final,
  
  /// Не может быть изменена, присваивается в момент создания.
  /// 
  /// ```text
  /// a: U8 = 10
  /// a = 20 # Не сможет изменить константу
  /// ```
  Constant,
  
  /// Может изменять только значение.
  /// 
  /// ```text
  /// a~: U8 = 10
  /// a = 300 # Здесь будет 255 U8
  /// ```
  Variable,
  
  /// Может изменять и значение и тип данных.
  /// 
  /// ```text
  /// a~~: U8 = 10
  /// a = 300 # Здесь будет 300 U16
  /// ```
  Dynamic
}

impl ToString for StructureMut
{ 
  // todo convert -> fmt::Display ?
  fn to_string(&self) -> String
  {
    match self
    {
      Self::Final => String::from("Final"),
      Self::Constant => String::from("Constant"),
      Self::Variable => String::from("Variable"),
      Self::Dynamic => String::from("Dynamic")
    }
  }
}

// =================================================================================================

/// Основополагающие виды [`Structure`].
/// 
/// Имеют внутренние дополнительные поля в зависимости от вида.
/// 
#[derive(Clone)]
pub enum StructureKind
{
  /// `main` - это основная структура для входа в программу.
  /// 
  /// Она имеет `входные параметры` и `код выхода`.
  /// 
  /// `Параметры` и `Примитивные типы` попадают в `main` вручную по многим причинам;
  /// поэтому `main` не [`StructureKind::Method`], хотя в целом он метод.
  /// 
  Main,
  
  /// `Method` - это структура, которая имеет параметры `()`.
  /// 
  /// Ему не обязательно иметь выход `->`, он может быть `функцией` или `процедурой`.
  ///
  /// Первая буква имени не должна быть заглавной.
  /// 
  /// Полная запись выгляти как: `name(<параметры>) -> <тип> { }`.
  /// 
  /// Тело метода не запускается при чтении и ожидает явной активации;
  /// поэтому когда мы пишем `()` мы обращаемся к тем самым параметрам и методу.
  /// 
  /// Поэтому обращение к методу ничего не даёт - внутри ничего нет; а при запуске
  /// метод клонируется. Поэтому для передачи данных используются `параетры` и `результат`.
  /// 
  Method
  {
    /// `Входные параметры` - это передача внешних значений во внутрь метода.
    /// 
    /// Здесь находятся ссылки на первые структуры внутри метода под параметры.
    /// 
    /// При запуске например:
    /// ```text
    /// ab(a: U8, b: U8) {
    ///   = a+b
    /// }
    /// ab(10, 20)
    /// ```
    /// Из скобок вызова параметры передадутся в клон метода `ab` и будут
    /// созданы две [`StructureKind::Storage`] структуры под параметры в
    /// самом начале метода.
    /// 
    // todo По сути здесь `StructureKind::Storage` это ограничение, но
    //  возможно его следует расширить в будущем.
    //
    // todo Кстати если рекурсия наверх будет, то если параметр `a` и метод `a`,
    //  то это выглядит как проблема рекурсии. Потому что имя будет занято.
    //  Тогда указать на `self` нельзя, выглядит как дыра.
    //
    parameters: Vec< Arc<RwLock<Structure>> >,

    /// `Результат тела` - это возврат значения из метода наружу.
    ///
    /// Результат может быть получен через `:=` или `=` внутри тела структуры.
    ///
    /// Если `None` - то это процедура. Если `Some` - то это функция.
    /// 
    result: Option<Token>
  },

  /// `Class` - это структура для создания `экземпляров` и хранения структур
  /// [`StructureKind::Method`] И [`StructureKind::Storage`] внутри себя.
  /// 
  /// Тело исполняется одни раз при объявлении.
  /// 
  /// Первая буква имени должна быть заглавной.
  /// 
  /// Полная запись выгляти как: `Name {...`.
  /// 
  /// Если написать: `Name() {...`, то `()` будет проигнорировано,
  /// потому что у класса не может быть параметров.
  /// 
  /// Экземпляр можно создать так:
  /// ```text
  /// X {
  ///   n := 4
  ///   twice() { = n + n }
  /// }
  /// c: X
  /// r := c.twice()
  /// ```
  /// 
  Class,

  /// `Storage` - это структура для хранения данных.
  ///
  /// Тело исполняется одни раз при объявлении.
  /// 
  /// Первая буква имени не должна быть заглавной.
  /// 
  /// Есть два вида записи:
  /// 
  /// - Линейная: `name: <тип> := ...`;
  /// 
  /// - Вложенная: `name: <тип> {...`.
  /// 
  /// Может также быть использовано как ограничения при типизации:
  /// ```text
  /// a {
  ///   True
  ///   False
  /// }
  /// b: a = a.0
  /// ```
  /// 
  /// Не создаёт экземпляры в отличии от [`StructureKind::Class`].
  /// 
  /// Также только этот вид структур может делать числовые ссылки: `.0`;
  /// потому что только они имеют имя структуры и поведение на подобие
  /// `list`/`array`/`enum`.
  /// 
  Storage
  {
    // todo Кстати почему они отдельные? почему их не слить в 1 `dataType`?
    //  + надо проверить описание.
    
    /// Тип данных хранения: ограничение значений (`a: U8`);
    /// после присваивания - тип записанного значения.
    dataType: StorageType,

    /// Набор вариантов, если хранение объявлено как объединение типов
    /// `a: U8 | String = ...`.
    ///
    /// Само значение лежит в `dataType` — это ровно один из вариантов,
    /// а `unionTypes` продолжает ограничивать все следующие присваивания.
    /// 
    /// `None` — обычное хранение без объединения.
    /// 
    unionTypes: Option< Vec<StorageType> >
  },

  /// `Condition` - это структура с условием перед собой.
  /// 
  /// Полная запись выглядит как: `? <условие> {}`.
  /// 
  /// Условия могут идти цепочками друг за другом.
  /// 
  /// Также может быть структура `else` без условия:
  /// ```text
  /// a = ? { ... }
  /// ```
  /// Это `unnamed` структура, которая удобна для запуска кода
  /// внутри и возврата значений оттуда через.
  /// 
  /// Хоть это и похоже на поведение [`StructureKind::Method`],
  /// но на самом деле структура не клонируется перед созданием
  /// и не нужнается в параметрах, поскольку значения могут
  /// быть переданы извне напрямую.
  /// 
  Condition
  {
    /// `Результат тела` - это возврат значения из структуры наружу.
    ///
    /// Результат может быть получен через `=` внутри тела структуры.
    /// на `unnamed` структуры не сработает `:=` и будет искать именную.
    ///
    /// Если `None` - то это процедура. Если `Some` - то это функция.
    ///
    result: Option<Token>
  },

  /// `Module` - это структура из другого файла/модуля.
  /// 
  /// Поскольку другие файлы имеют свой `main`, а он нам не нужен, нам нужен только
  /// проброс верхних структур наверх - то существует этот вид структур.
  /// 
  /// Полная запись выглядит как: `Lib := `import(...)`.
  ///
  /// Первая буква имени должна быть заглавной.
  /// 
  /// При этом созданная структура не имеет типизацию, поскольку это нечем описать.
  /// 
  /// Это можно назвать `namespace`, но отличит в том, что `namespace` это любое
  /// разграничение на уровне одного файла, а здесь смысл взять только из другого
  /// файла/модуля и выделить его в отдельную структуру. Поэтому это не `namespace`.
  /// 
  /// Это также не [`StructureKind::Class`], поскольку не может создавать экземпляры
  /// или участвовать в типизации для чего-то.
  ///
  // todo Кстати может имеет смысл объекдинить его с `Main`? Но вопрос `id` тогда.
  //  А если его сделать `option`, это решается, но будут лищние проверки.
  //  Хотя технически это вполне нормально, но возможно будет смешивать зоны работы.
  //
  Module
  {
    /// Ключ `lookup` без имени структуры.
    id: usize
  }
}

impl StructureKind
{
  /// Имя вида: `Main`, `Class`, `Method`, `Storage`, `Condition`, `Module`.
  ///
  /// Имя нужно для проверок вида (тесты) и для сообщений: у вида нет `ToString`,
  /// потому что у вариантов с полями (`Method`, `Storage`) эти поля не печатаются.
  ///
  pub const fn name(&self) -> &str
  {
    match self
    {
      Self::Main => "Main",
      Self::Class => "Class",
      Self::Method { .. } => "Method",
      Self::Storage { .. } => "Storage",
      Self::Condition { .. } => "Condition",
      Self::Module { .. } => "Module"
    }
  }
}

// =================================================================================================

/// Свободная структура данных
#[derive(Clone)]
pub struct Structure 
{
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  /// Уникальное имя;
  /// 
  /// Если не будет указано, значит это временная структура.
  pub name: Option<String>,

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  /// Уровень изменения.
  pub mutable: StructureMut,

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
  
  /// Видовые поля: общие - здесь, свои - в [`StructureKind`].
  ///
  /// Параметры и результат видны только у [`StructureKind::Method`], тип
  /// ([`StorageType`]) - только у [`StructureKind::Storage`]: вид отсеивается
  /// по нужным полям, а не сравнением полей в каждом месте.
  pub kind: StructureKind,

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  /// Ссылки на вложенные структуры.
  pub structures: Arc<RwLock< // Нужно, чтобы не мутировать методы и иметь доступ.
    Option< // Может не быть.
      Vec< Arc<RwLock<Self>> > // Гибкий список вложенных структур.
    >
  >>,

  /// Ссылка на родителя.
  pub parent: Option< Arc<RwLock<Self>> >,
  
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  /// Ссылки на вложенные линии.
  pub lines: Option< Vec< Arc<RwLock<Line>> > >,

  /// Курсор чтения линий для `readStructureLines` и `go`.
  /// 
  /// Это возникает потому, что `Structure` — это набор линий.
  /// 
  /// Раньше `lineIndex` был отдельным и поэтому `unsafe` pointer; Он мог бы быть
  /// локальным для `readStructureLines`, но тогда у `go` возникнут проблемы;
  /// Поэтому по сути `lineIndex` общий для разных механизмов.
  /// 
  /// `go` хочет знать строку начала чтения `Structure`.
  //
  // todo Это находится здесь только из-за схожих задач. Нет контекста чтения линий,
  //  потому что это и есть задача `Structure`. Но проблема именно в том, что
  //  `lineIndex` может никогда не использоваться и занимать место, что следует
  //  исправить. А еще он `Cell` из-за однопоточности чтения пока что.
  pub lineIndex: Cell<usize>,
  
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  /// Файл, в котором написан код структуры (`None` — запущенный файл);
  ///
  /// Запоминается при создании из `_sourcePath`.
  pub sourcePath: Option< Arc<String> >,

  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

  /// Имеется ли пометка `[ffi]` тегом.
  pub isFfiBlock: bool
  
  // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
}

impl Structure 
{
  pub fn new
  (
    name: Option<String>,
    mutable: StructureMut,
    kind: StructureKind,
    lines: Option< Vec< Arc<RwLock<Line>> > >,
    parent: Option< Arc<RwLock<Self>> >
  ) -> Self 
  {
    Self 
    {
      name,
      mutable,
      lines,
      kind,
      structures: Arc::new(RwLock::new(None)),
      parent,
      isFfiBlock: false,
      sourcePath: _sourcePath.with(|sourcePath| sourcePath.borrow().clone()),
      lineIndex: Cell::new(0)
    }
  }

  /// Глубокое клонирование для изоляции вызова метода.
  /// 
  ///
  /// Клонирует: name, mutable, kind (тип - внутри вида `Storage`), isFfiBlock, sourcePath.
  /// 
  /// Глубоко: lines (через Line::deepClone) и structures (рекурсивно deepClone).
  /// 
  /// Не клонирует: parent (Arc::clone — ссылка на оригинал, для scope поиска вверх).
  /// 
  /// Сбрасывает: lineIndex = 0 (копия начинает с первой строки) и result метода.
  /// 
  // todo Должен быть явный запрет на `StructureKind::Condition` в самом начале по сути?
  //
  pub fn deepClone(&self) -> Self
  {
    // Дети клонируются в новые `Arc`, поэтому вид пересобирается после них:
    // параметры метода должны указывать на копии, а не на оригинал, иначе
    // вызов копии запишет значения в параметры оригинала.
    let clonedChildren: Option< Vec< Arc<RwLock<Self>> > > =
      self.structures.read().unwrap().as_ref().map(|children|
        children.iter()
          .map(|childLink| Arc::new(RwLock::new(childLink.read().unwrap().deepClone())))
          .collect()
      );

    let kind: StructureKind = match &self.kind
    {
      StructureKind::Method { parameters, .. } =>
      {
        // Первые `parameters.len()` детей - это параметры (см. `nested.rs`);
        // результат сбрасывается: копия начинает без значения,
        // `=` внутри тела напишет новый (см. `result.rs`).
        StructureKind::Method
        {
          parameters: clonedChildren.as_ref()
            .map(|children| children.iter().take(parameters.len()).cloned().collect())
            .unwrap_or_default(),
          result: None
        }
      }
      other => other.clone()
    };

    Self
    {
      name: self.name.clone(),
      mutable: self.mutable.clone(),
      lines: self.lines.as_ref().map(|lines|
        lines.iter()
          .map(|lineLink| Arc::new(RwLock::new(lineLink.read().unwrap().deepClone())))
          .collect()
      ),
      kind,
      structures: Arc::new(RwLock::new(clonedChildren)),
      parent: self.parent.clone(),
      isFfiBlock: self.isFfiBlock,
      sourcePath: self.sourcePath.clone(),
      lineIndex: Cell::new(0)
    }
  }

  // ===============================================================================================

  /// Тип данных хранения: есть только у вида `Storage` — [`StorageType`]
  /// заведён только для него.
  ///
  /// У метода, класса и модуля типа нет: тип задаёт значение, а они значением
  /// не являются — поэтому здесь `None`. Для полного объявленного типа
  /// (с вариантом объединения) есть [`Structure::utype`].
  pub fn stype(&self) -> StorageType
  {
    match &self.kind
    {
      StructureKind::Storage { dataType, .. } => dataType.clone(),
      _ => StorageType::Primitive(PrimitiveType::None)
    }
  }

  /// Полный объявленный тип: набор вариантов объединения (`a: U8 | 10` ⟶ `U8 | 10`),
  /// а без объединения — `dataType` хранения.
  ///
  /// `dataType` хранит выбранный вариант, `unionTypes` — исходный набор, 
  /// он не сужается при присваивании. У не-`Storage` видов типа нет — `None`.
  //
  // todo rewrite desc + я не уверен что ей место здесь. Но она вроде объединяет 2 места.
  pub fn utype(&self) -> StorageType
  {
    match &self.kind
    {
      StructureKind::Storage { dataType, unionTypes } =>
        match unionTypes
        {
          Some(variants) if !variants.is_empty() => StorageType::Union(variants.clone()),
          _ => dataType.clone()
        },
      _ => StorageType::Primitive(PrimitiveType::None)
    }
  }

  // ===============================================================================================
  
  /// Разбирает ссылку на сегменты по точкам: `a.b.[i]` -> `a`, `b`, `[i]`.
  ///
  /// Точки внутри динамического сегмента `[...]` сегменты не разделяют: `a.[b.c]` - это `a` и `[b.c]`.
  pub fn parseLink(linkName: &str) -> Vec<String> 
  {
    let mut segments: Vec<String> = Vec::new();
    let mut segment: String = String::new();
    let mut depth: usize = 0;
    for character in linkName.chars()
    {
      match character
      {
        '[' => { depth += 1; segment.push(character); }
        ']' => { depth = depth.saturating_sub(1); segment.push(character); }
        '.' if depth == 0 => { segments.push(std::mem::take(&mut segment)); }
        _ => segment.push(character)
      }
    }
    segments.push(segment);
    segments
  }

  /// Ищет структуру по пути `a.b.c` [`TokenType::Link`] — строго вниз.
  ///
  /// Пример: "parent.child.grandchild" будет искать:
  ///   1. "parent" в корневых структурах
  ///   2. "child" в дочерних структурах "parent"
  ///   3. "grandchild" в дочерних структурах "child"
  ///
  /// Ссылка `a.b` — это путь внутрь структуры, поэтому она идёт только вниз.
  /// 
  /// Отличие от [`Self::getStructureByScope`]: этот метод опускается строго по пути вниз.
  ///
  /// Но откуда взять саму голову ссылки `a` — решает не он: первый сегмент
  /// [`Self::linkExpression`] ищет через [`Self::getStructureByScope`], то есть вверх.
  /// И только потом от найденной `a` идёт вниз.
  pub fn getStructureByLink(&self, name: &str) -> Option< Arc<RwLock<Self>> > 
  {
    // "a.b.c" ⟶ ["a", "b", "c"]
    let segments: Vec<String> = Self::parseLink(name);
    
    // Если имя пустое — нечего искать.
    if segments.is_empty() {
      return None
    }

    // Начинаем с корневого уровня (None).
    let mut currentStructure: Option< Arc<RwLock<Self>> > = None;

    // Пошагово проходим по каждому сегменту имени.
    for segment in segments.iter() 
    {
      // Определяем список структур для поиска на текущем уровне:
      // если currentStructure = None, это означает корневой уровень self.structures;
      // иначе — получаем дочерние структуры текущей найденной структуры.
      let childrenLink: Arc<RwLock< Option<Vec< Arc<RwLock<Self>> >> >> = match &currentStructure 
      {
        None => self.structures.clone(), // Корневые структуры.
        Some(structureRef) => {
          let structureGuard: RwLockReadGuard<Self> = structureRef.read().unwrap();
          structureGuard.structures.clone() // Дочерние структуры текущей.
        }
      };
      let childrenOption: RwLockReadGuard< Option<Vec< Arc<RwLock<Self>> >> > = childrenLink.read().unwrap();

      // Флаг найденной структуры.
      let mut found: bool = false;
      // Следующая структура, если сегмент найден.
      let mut nextStructure: Option< Arc<RwLock<Self>> > = None;

      // Обрабатываем наличие дочерних структур.
      if let Some(children) = childrenOption.as_deref()
      {
        for child in children 
        {
          let childGuard: RwLockReadGuard<Self> = child.read().unwrap();
          if let Some(childName) = &childGuard.name 
          {
            if childName == segment
            {
              found = true;
              nextStructure = Some(child.clone());
              break;
            }
          }
          //
        }
      }
      drop(childrenOption);

      // Если не найдено соответствие текущему сегменту — путь невалиден.
      if !found {
        return None
      }

      // Переходим на следующий уровень структуры.
      currentStructure = nextStructure;
    }

    // После успешного прохождения всех сегментов возвращаем найденную структуру.
    currentStructure
  }

  /// Ищет структуру по области видимости: сначала свои дети, потом вверх по родителям.
  ///
  /// Возвращает первое найденное совпадение — ближайшее к текущей структуре.
  ///
  /// Отличие от [`Self::getStructureByLink`]: этот метод поднимается к корню и ищет первый.
  pub fn getStructureByScope(&self, name: &str) -> Option< Arc<RwLock<Self>> >
  {
    // Сначала ищем среди своих дочерних структур — они ближе всего.
    let ownChildren: Arc<RwLock< Option<Vec< Arc<RwLock<Self>> >> >> =
      self.structures.clone();

    if let Some(children) = ownChildren.read().unwrap().as_deref()
    {
      for childStructureLink in children
      {
        let isMatch: bool = {
          let child: RwLockReadGuard<Self> = childStructureLink.read().unwrap();
          child.name.as_deref() == Some(name)
        };
        if isMatch {
          return Some(childStructureLink.clone());
        }
        //
      }
    }

    // Не нашли у себя — поднимаемся в родительскую структуру и пробуем там;
    //
    // Это рекурсивный поиск до самого верха.
    if let Some(parentLink) = &self.parent {
      parentLink.read().unwrap().getStructureByScope(name)
    } else {
      None
    }
  }

  /// Ищет модуль по `id` из `StructureKind::Module { id }`.
  ///
  /// Для этого нужен `import()`: временная структура без имени, где `TokenType::Link` несёт `id`.
  /// 
  /// Это правильнее т.к. ищет только внутри `self` структуры.
  pub fn getModuleById(&self, id: usize) -> Option< Arc<RwLock<Self>> >
  {
    let ownChildren: Arc<RwLock< Option<Vec< Arc<RwLock<Self>> >> >> =
      self.structures.clone();

    if let Some(children) = ownChildren.read().unwrap().as_deref()
    {
      for childStructureLink in children
      {
        let isMatch: bool = {
          let child: RwLockReadGuard<Self> = childStructureLink.read().unwrap();
          matches!(&child.kind, StructureKind::Module { id: moduleId } if *moduleId == id)
        };
        if isMatch {
          return Some(childStructureLink.clone());
        }
      }
    }
    None
  }

  // ===============================================================================================
  
  /// Добавляет новую вложенную структуру в текущую структуру;
  /// 
  /// Нет `&mut self` — что хорошо.
  pub fn pushStructure(&self, structureLink: Arc<RwLock<Self>>) -> ()
  {
    let mut children: RwLockWriteGuard<Option< Vec< Arc<RwLock<Self>> > >> =
      self.structures.write().unwrap();
    
    if let Some(childrenVec) = children.as_mut() 
    { // Если уже есть структуры, то просто push делаем.
      childrenVec.push(structureLink);
    } else 
    { // Если не было ещё структур, то создаём новый вектор.
      *children = Some(vec![structureLink]);
    }
  }

  /// Копирует члены класса `typeName` в экземпляр: `d: Name`.
  ///
  /// Копия берётся на момент назначения типа и дальше от класса не зависит: изменение `Name`
  /// уже созданные экземпляры не затрагивает. Родитель каждой копии - экземпляр (а у вложенных -
  /// их копия), поэтому методы и поиск вверх видят члены экземпляра, а не класса.
  ///
  /// Возвращает `false`, если `typeName` не класс: тогда ничего не копируется.
  pub fn copyClassMembers(&self, typeName: &str, instanceLink: &Arc<RwLock<Self>>) -> bool
  {
    let classLink: Arc<RwLock<Self>> =
      match self.getStructureByScope(typeName)
      {
        Some(classLink) => classLink,
        None => return false
      };

    let members: Vec< Arc<RwLock<Self>> > =
    {
      let class: RwLockReadGuard<Self> = classLink.read().unwrap();
      if !matches!(class.kind, StructureKind::Class) { return false; }
      let members: Vec< Arc<RwLock<Self>> > =
        class.structures.read().unwrap().clone().unwrap_or_default();
      members
    };

    for member in members
    {
      let copyLink: Arc<RwLock<Self>> =
        Arc::new(RwLock::new(member.read().unwrap().deepClone()));
      copyLink.write().unwrap().parent = Some(instanceLink.clone());
      Self::reparentChildren(&copyLink);
      instanceLink.read().unwrap().pushStructure(copyLink);
    }
    true
  }

  /// Элемент линии хранения: результат линии, замороженный при объявлении тела.
  ///
  /// Линия-выражение после исполнения заменяется своим результатом - ровно один
  /// токен в линии, читается как есть: пересчёт замороженной линии повторил бы
  /// исполнение тела. Линия-определение (`k := 20`, `k { }`, голое имя)
  /// остаётся исходной: её элемент - значение структуры, которую она определила.
  ///
  /// `None` - элемента нет: линия ещё не заморожена и читать её как элемент нельзя.
  pub fn storageLineElement(&self, lineLink: &Arc<RwLock<Line>>) -> Option<Token>
  {
    let line: RwLockReadGuard<Line> = lineLink.read().unwrap();
    let tokens: &Vec<Token> = line.tokens.as_ref()?;
    let first: &Token = tokens.first()?;

    // Любой `StructureKind::Storage` пропускает `:=` и `=`.
    if matches!(self.kind, StructureKind::Storage { .. }) &&
       matches!(*first.getDataType(), TokenType::Equals | TokenType::Creation)
    {
      return Some( Token::newEmpty(TokenType::None) );
    }

    //
    if *first.getDataType() == TokenType::Word
    {
      let definitionName: String = first.getData().toString().unwrap_or_default();
      drop(line);
      return Some(self.definitionToken(&definitionName));
    }

    //
    if tokens.len() == 1 {
      return Some(first.clone());
    }

    //
    None
  }

  /// Допустимые значения типа-хранения: `c: a` при `a { True; False }` принимает только элементы `a`.
  ///
  /// Значение вне набора - `None`. Если тип не хранение, значение не меняется.
  pub fn normalizeDomain(&self, value: &mut Token, storageType: &StorageType) -> ()
  {
    // todo desc
    let typeName: &String =
      match storageType
      {
        StorageType::Primitive(PrimitiveType::Custom(typeName)) => typeName,
        _ => return
      };

    // todo desc
    let typeLink: Arc<RwLock<Self>> =
      match self.getStructureByScope(typeName)
      {
        Some(typeLink) => typeLink,
        None => return
      };
    
    // todo desc
    let typeGuard: RwLockReadGuard<Self> = typeLink.read().unwrap();
    if !matches!(typeGuard.kind, StructureKind::Storage { .. }) {
      return;
    }
    let lines: Vec< Arc<RwLock<Line>> > =
      match &typeGuard.lines
      {
        Some(lines) => lines.clone(),
        None => return
      };

    // todo desc
    let isValid: bool = lines.iter().any(|lineLink|
    {
      let element: Token = match typeGuard.storageLineElement(lineLink)
      {
        Some(element) => element,
        None => return false
      };
      element.getDataType() == value.getDataType() &&
        element.getData().toString() == value.getData().toString()
    });

    // todo desc
    if !isValid {
      *value = Token::newEmpty(TokenType::None);
    }
  }

  /// После глубокого клонирования родители вложенных структур указывают на оригиналы;
  /// ставит им в родители копии.
  fn reparentChildren(link: &Arc<RwLock<Self>>) -> ()
  {
    let children: Vec< Arc<RwLock<Self>> > =
      link.read().unwrap().structures.read().unwrap().clone().unwrap_or_default();
    for child in children
    {
      child.write().unwrap().parent = Some(link.clone());
      Self::reparentChildren(&child);
    }
  }

  /// Удаляет вложенную структуру из текущей структуры (по ссылке `Arc`).
  /// 
  /// Если справа стоит примитив `None`, мы не вычисляем выражение и 
  /// не записываем значение, а просто убираем структуру из `parent.structures`. 
  /// 
  /// Rust сам дропнет память, когда внешних `Arc`-ссылок не останется — 
  /// а если кто-то ещё держит `Arc` (например, FFI-scope), 
  /// структура проживёт до конца держателя.
  ///
  /// Структура-примитив никогда не удаляется — её имя проверяется через
  /// `isPrimitiveName`. Это safety-net: даже если кто-то вызовет
  /// `removeStructure` напрямую, базовая часть языка останется на месте.
  ///
  /// Возвращает `true`, если структура была найдена и удалена.
  pub fn removeStructure(&self, target: Arc<RwLock<Self>>) -> bool
  {
    // Защита примитивов: даже прямой вызов `removeStructure` не должен
    // иметь возможности удалить базовую структуру языка.
    let isPrimitive: bool =
    {
      let targetGuard: RwLockReadGuard<Self> = target.read().unwrap();
      targetGuard.name.as_deref().map(isPrimitiveName).unwrap_or(false)
    };
    if isPrimitive {
      return false;
    }

    //
    let mut children: RwLockWriteGuard<Option< Vec< Arc<RwLock<Self>> > >> =
      self.structures.write().unwrap();

    if let Some(childrenVec) = children.as_mut()
    {
      let before: usize = childrenVec.len();
      childrenVec.retain(|s| !Arc::ptr_eq(s, &target));
      childrenVec.len() < before
    } else {
      false
    }
  }

  // ===============================================================================================

  /// Выполняет операцию со структурой.
  /// 
  /// Требует левую и правую часть структуры.
  /// 
  /// Требует передачи родительской структуры,
  /// чтобы было видно возможные объявления в ней.
  /// 
  /// Это работает только для существующих структур.
  /// 
  /// Например обычная `a = 10` первый раз — это линейная запись, а не Op.
  /// 
  /// op это когда `a += 10` например или `a = 20; a = 10`, когда была структура.
  pub fn structureOp(
    &self, 
    structureLink: Arc<RwLock<Self>>, 
    op: TokenType, 
    leftPartMutable: StructureMut, 
    rightPart: Vec<Token>
  ) -> ()
  {
    match op
    { // Принимаем только математические операции.
      TokenType::Equals |
      TokenType::PlusEquals |
      TokenType::MinusEquals |
      TokenType::MultiplyEquals |
      TokenType::DivideEquals => {},
      _ => return
    }

    if op == TokenType::Equals
    {
      // Приравнивание правой части к левой части.

      // todo Должен быть вариант с вложением?
      // Если нет вложений

      // Что ждём от FFI-вызова справа: у хранения уже есть тип — результат кастуется к нему;
      // если типа нет (или Dynamic может его менять) — левая часть получит тип от правой.
      //
      // Тип есть только у вида `Storage` (см. `StorageType`): метод, класс и модуль
      // читаются как `None` — для них всегда `Infer`.
      let expect: FfiExpect =
      {
        let structure: RwLockReadGuard<Self> = structureLink.read().unwrap();
        match &structure.kind
        {
          StructureKind::Storage { dataType, unionTypes } =>
            if *dataType == StorageType::Primitive(PrimitiveType::None) ||
               unionTypes.is_some() || // У объединения нет одного ABI-типа.
               leftPartMutable == StructureMut::Dynamic
            {
              FfiExpect::Infer
            } else {
              FfiExpect::Typed(dataType.clone())
            },
          _ => FfiExpect::Infer
        }
      };
      let mut rightPartValue: Token = self.expressionWith(&mut rightPart.clone(), &expect);

      // Динамический import(): правая часть — не скаляр,
      // а целая под-структура (модуль со своими подструктурами).
      // 
      // Обычный скалярный путь ниже для этого не подходит — переносим
      // (kind, lines, structures) временной структуры-модуля
      // напрямую в левую часть присваивания.
      if *rightPartValue.getDataType() == TokenType::Link
      {
        if let Some(value) = rightPartValue.getData().toString()
        {
          if let Ok(moduleId) = value.parse::<usize>()
          {
            if let Some(moduleLink) = self.getModuleById(moduleId)
            { // Если это модуль.
              
              // Модуль - только под заглавным именем: `m = import(...)` - ошибка.
              // Имя модуля - как у класса (`Lib`), даже если структура уже создана.
              let isCapitalized: bool = structureLink.read().unwrap().name
                .as_ref()
                .map_or(false, |name: &String| isCapitalizedName(name));
              if !isCapitalized
              { // Имя не модульное - вид левой части не трогаем.
                return;
              }
              
              let moduleGuard: RwLockReadGuard<Self> = moduleLink.read().unwrap();
              let mut structure: RwLockWriteGuard<Self> = structureLink.write().unwrap();

              // Модуль не может иметь типа и не задаёт рамок: вид левой части
              // становится `Module`, даже если имя заглавное (`Lib = import(...)`) -
              // будь он классом, `d: Lib` делал бы прототипы.
              structure.kind = StructureKind::Module { id: moduleId };
              structure.lines = moduleGuard.lines.clone();
              *structure.structures.write().unwrap() = moduleGuard.structures.read().unwrap().clone();

              if leftPartMutable == StructureMut::Final {
                structure.mutable = StructureMut::Constant;
              }
              
              drop(moduleGuard);
              drop(structure);
              return;
              //
            }
          }
          //
        }
      }

      let mut structure: RwLockWriteGuard<Self> = structureLink.write().unwrap();

      // Объединение типов: если хранение объявлено как `U8 | String`,
      // то каждое присваивание подбирает свой вариант, а не приводится в один
      // зафиксированный тип.
      //
      // Тип есть только у вида `Storage`: у метода, класса и модуля его нет,
      // поэтому их присваивание тип не трогает - пишется только значение.
      //
      if let StructureKind::Storage { dataType, unionTypes } = &mut structure.kind
      {
        match unionTypes.clone()
        {
          Some(variants) => 
            if leftPartMutable == StructureMut::Dynamic
            { // `~~` — тип и так меняется, объединение не ограничивает.
              *dataType = rightPartValue.getStorageType();
            } else
            {
              *dataType =
                StorageType::Union(variants).normalizeUnion(&mut rightPartValue);
            }
          None => 
            if *dataType == StorageType::Primitive(PrimitiveType::None) ||
               leftPartMutable == StructureMut::Dynamic // `Dynamic` может изменить dataType просто так.
            {
              if leftPartMutable != StructureMut::Variable
              { // Будет присвоено только `Final` | `Dynamic`.
                *dataType = rightPartValue.getStorageType();
              }
            } else
            { // Требуется выполнить преобразование в указанный тип данных.
              //
              // `Primitive` ⟶ natural ABI-форма (`StorageType.castToken` не знает примитивов-значений).
              // todo Мб теперь знает? Нужно проверить.
              dataType.abiType().castToken(&mut rightPartValue);
              // Тип-хранение: допустимы только его элементы (`c: a = a.0`), иначе `None`.
              self.normalizeDomain(&mut rightPartValue, dataType);
            }
        }
      }

      if leftPartMutable == StructureMut::Final
      { // Изменяем mutable если это был Final.
        structure.mutable = StructureMut::Constant;
      }

      // Приравниваем новое значение структуре.
      structure.lines =
        Some(vec![
          Arc::new(RwLock::new(Line
          {
            tokens: Some(vec![ rightPartValue ]),
            lines: None
          }))
        ]);
    } else
    { // Иные операторы, например += -= *= /=
      // получаем левую и правую часть.
      let leftValue: Token = 
      {
        let structure: RwLockReadGuard<Self> = structureLink.read().unwrap();
        if let Some(lines) = &structure.lines
        {
          if !lines.is_empty()
          {
            self.expression(
              &mut lines[0].read().unwrap()
                .tokens.clone()
                .unwrap_or_default() // todo плохо
            )
          } else {
            Token::newEmpty(TokenType::None)
          }
        } else {
          Token::newEmpty(TokenType::None)
        }
      };
      let rightValue: Token = self.expression(&mut rightPart.clone()); // todo: возможно не надо клонировать токены, но скорее надо.

      // Далее обрабатываем саму операцию.
      let mut structure: RwLockWriteGuard<Self> = structureLink.write().unwrap();
      let resultToken: Token = match op 
      { // Определяем тип операции
        TokenType::PlusEquals     => TokenType::Plus.calculate(&leftValue, &rightValue),
        TokenType::MinusEquals    => TokenType::Minus.calculate(&leftValue, &rightValue),
        TokenType::MultiplyEquals => TokenType::Multiply.calculate(&leftValue, &rightValue),
        TokenType::DivideEquals   => TokenType::Divide.calculate(&leftValue, &rightValue),
        _ => Token::newEmpty(TokenType::None)
      };
      // todo Здесь должны быть преобразования типа у структуры.
      //  Сейчас если станет `Int`, то у структуры не поменяется `U8` на `I8`.
      //  + Здесь должна быть `castToken` когда не `Dynamic`.
      structure.lines =
        Some(vec![
          Arc::new(RwLock::new( 
            Line {
              tokens: Some(vec![ resultToken ]),
              lines:  None
            }
          ))
        ]);
    }
  }

  // ===============================================================================================

  /// Вычисляем значение для struct имени типа `TokenType::Word`.
  fn replaceStructureByName(&self, value: &mut [Token], index: usize) -> ()
  {
    fn setNone(value: &mut [Token], index: usize)
    { // Возвращаем пустое значение.
      value[index].setDataType(TokenType::None);
      value[index].setData(None);
    }

    if let Some(structureName) = value[index].getData().toString() 
    {
      if let Some(structureLink) = self.getStructureByScope(&structureName) 
      {
        let structure: RwLockReadGuard<Self> = structureLink.read().unwrap();
        // Если это просто обращение к имени структуры.
        if let Some(lines) = &structure.lines
        {
          let structureLinesLen: usize = lines.len();
          match structureLinesLen
          {
            1 =>
            { // Структура с одним вложением.
              let tokens: &mut Vec<Token> =
                &mut lines[0]
                  .read().unwrap()
                  .tokens.clone().unwrap_or_default(); // todo плохо.
              drop(structure);
              let result: Token = self.expression(tokens);
              value[index].setData    ( result.getData() );
              value[index].setDataType( *result.getDataType() );
            }
            structureLinesLen if structureLinesLen > 1 =>
            { // Это вложенная структура.
              let mut linesResult: Vec<Token> = Vec::new();
              for line in lines
              {
                let tokens: &mut Vec<Token> =
                  &mut line.read().unwrap()
                    .tokens.clone().unwrap_or_default(); // todo плохо.
                linesResult.push( self.expression(tokens) );
              }
              value[index] = Token::newNesting(
                vec![
                  Arc::new(RwLock::new(Line {
                    tokens: Some(linesResult),
                    lines: None
                  }))
                ]
              );
              value[index].setDataType( TokenType::Link ); // todo: Речь не о Link, а об Array?
            }
            _ =>
            { // В структуре не было вложений.
              setNone(value, index);
            }
          }
        }
        //
      } else
      { // Не нашли структуру.
        setNone(value, index);
      }
    } else
    { // Ошибка имени структуры.
      setNone(value, index); 
    }
    //
  }

  // ===============================================================================================

  /// Принимает `formatQuote` типы и получает возможное значение обычной строки;
  /// 
  /// В основном всё сводится к получению токенов в `{}` через `Token::readTokens()`,
  /// после чего результат проходит через `expression` и мы получаем обычную строку на выходе.
  pub(super) fn formatQuote(&self, tokenData: String) -> String 
  {
    let mut result: String = String::new(); // Cтрока которая будет получена в конце.
    let mut expressionBuffer: String = String::new(); // Буфер для выражения между `{}`.
    let mut expressionRead: bool = false; // Флаг чтения в буфер выражения.

    let chars: Vec<char> = tokenData.chars().collect(); // Всех символы в строке.
    let charsLength: usize = chars.len(); // Количество всех символов в строке.

    let mut i: usize = 0; // Указатель на текущий символ.
    let mut c: char; // Текущий символ.

    while i < charsLength 
    { // Читаем символы.
      c = chars[i];
      match c 
      {
        '{' =>
        { // Начинаем чтение выражения.
          expressionRead = true;
        }
        '}' =>
        { // Заканчиваем чтение выражения.
          expressionRead = false;
          expressionBuffer += "\n"; // Это нужно чтобы успешно завершить чтение линии `Tokenizer::readTokens()`.

          let mut expressionBufferTokens: Vec<Token> = 
          {
            let bufferLines: Vec< Arc<RwLock<Line>> > =
              readTokensSimple(&mut expressionBuffer.as_bytes().to_vec());
            match bufferLines.first()
            { // Пустое выражение `{}` линий не даёт - читать нечего.
              Some(bufferLine) =>
                // Получаем результат выражения в виде ссылки на буферную линию.
                bufferLine
                  .read().unwrap() // Читаем ссылку и
                  .tokens.clone()  // получаем все токены линии
                  .unwrap_or_default(), // todo плохо
              None => Vec::new()
            }
          };
          // Отправляем все токены линии как выражение.
          if let Some(expressionData) = 
            self.expression(&mut expressionBufferTokens).getData().toString()
          { // Записываем результат посчитанный между `{}`.
            result += &expressionData;
          }
          // Обнуляем буфер, вдруг далее ещё есть выражения между `{}`.
          expressionBuffer = String::new();
        }
        _ => 
        { // Запись символов кроме `{}`.
          if expressionRead
          { // Если флаг чтения активен, то записываем символы выражения.
            expressionBuffer.push(c);
          } else 
          { // Если флаг чтения не активен, то это просто символы.
            result.push(c);
          }
        }
      }
      
      // Продолжаем чтение символов строки.
      i += 1;
    }
    
    // Отдаём новую строку.
    result
  }
  
  // ===============================================================================================

  /// Основная функция, которая получает результат выражения состоящего из токенов;
  /// Сначала она проверяет что это single токен, но если нет,
  /// то в цикле перебирает возможные варианты
  ///
  /// Значение выражения нужно вызывающему коду, поэтому FFI-вызов внутри
  /// вернёт результат ([`FfiExpect::Infer`]). Для вызовов-операторов и для
  /// присваивания с типом слева используйте [`Structure::expressionWith`].
  pub fn expression(&self, value: &mut Vec<Token>) -> Token 
  {
    self.expressionWith(value, &FfiExpect::Infer)
  }

  /// То же, что [`Structure::expression`], но с явным ожиданием результата FFI-вызова:
  /// 
  /// - `Discard`: Вызов-оператор (`lib.print(x)`), результат не нужен;
  /// 
  /// - `Infer`: Тип слева не указан (`a = lib.f(x)`), тип берётся от правой части;
  /// 
  /// - `Typed`: Тип слева указан (`a: I32 = lib.f(x)`), правая часть кастуется к левой.
  ///
  /// Ожидание относится только к вызовам верхнего уровня этого выражения;
  /// вложенные выражения (параметры вызова, скобки) считаются через `expression`.
  //
  // todo Ожидание общее для всех FFI-вызовов верхнего уровня: в `a: I32 = f() + g()` оба читаются как I32
  pub fn expressionWith(&self, value: &mut Vec<Token>, expect: &FfiExpect) -> Token 
  {
    let mut valueLength: usize = value.len(); // Получаем количество токенов в выражении.
    // todo: Возможно следует объединить с нижним циклом, всё равно проверять токены по очереди
    // 1 токен
    // todo: возможно стоит сразу проверять что тут не Figure, Square, Circle скобки
    if valueLength == 1
    { // Если это выражение с 1 токеном, то
      match *value[0].getDataType()
      { // Проверяем возможные варианты.
        TokenType::None => value[0].setDataType(TokenType::None),
        TokenType::Link =>
        { // Если это `TokenType::Link`, то
          let data: String = value[0].getData().toString().unwrap_or_default(); // Token `data`.
          let mut link: Vec<String> = Self::parseLink(&data);
          let linkResult: Token = self.linkExpression(None, &mut link, None); // Получаем результат от `data`.
          match *linkResult.getDataType() // Предполагаем изменение `dataType`.
          {
            TokenType::Word =>
            { // Если это `TokenType::Word`, то теперь это будет `TokenType::Link`.
              value[0].setDataType( TokenType::Link );
            }
            _ =>
            { // Если это другие типы, то просто ставим новый `dataType`.
              value[0].setDataType( *linkResult.getDataType() );
            }
          }
          value[0].setData( linkResult.getData() ); // Ставим новый `data`.
        }
        TokenType::Word =>
        { // Если это TokenType::Word, то
          let data: String = value[0].getData().toString().unwrap_or_default(); // Token `data`.
          let linkResult: Token = self.linkExpression(None, &mut vec![data], None); // Получаем результат от `data`.
          value[0].setDataType( *linkResult.getDataType() ); // Ставим новый `dataType`.
          value[0].setData( linkResult.getData() );  // Ставим новый `data`.
        }
        TokenType::FormattedRawString | TokenType::FormattedString | TokenType::FormattedChar =>
        { // Если это форматные варианты `Char`, `String`, `RawString`.
          if let Some(valueData) = value[0].getData().toString()
          { // Получаем data этого токена и сразу вычисляем его значение.
            value[0].setData( self.formatQuote(valueData) );
            // Получаем новый тип без `formatted`.
            match *value[0].getDataType()
            {
              TokenType::FormattedRawString => value[0].setDataType(TokenType::RawString),
              TokenType::FormattedString => value[0].setDataType(TokenType::String),
              TokenType::FormattedChar => value[0].setDataType(TokenType::Char),
              _ => value[0].setDataType(TokenType::None)
            }
            //
          }
        }
        _ => {} // Идём дальше.
      }
      return value[0].clone(); // Возвращаем результат в виде одного токена.
    }

    // Если это выражение не из одного токена,
    // то следует проверять каждый токен в цикле и
    // производить соответствующие операции.
    let mut i: usize = 0; // Указатель на текущий токен.

    while i < valueLength
    { // Проверяем на использование методов,
      // на использование ссылок на структуру,
      // на использование простого выражения в скобках.
      match *value[i].getDataType()
      {
        TokenType::None => value[i].setDataType(TokenType::None),
        TokenType::FormattedRawString | TokenType::FormattedString | TokenType::FormattedChar =>
        { // Если это форматные варианты Char, String, RawString.
          if let Some(valueData) = value[0].getData().toString()
          { // Получаем data этого токена и сразу вычисляем его значение.
            value[0].setData( self.formatQuote(valueData) );
            // Получаем новый тип без formatted.
            match *value[0].getDataType()
            {
              TokenType::FormattedRawString => value[0].setDataType(TokenType::RawString),
              TokenType::FormattedString => value[0].setDataType(TokenType::String),
              TokenType::FormattedChar => value[0].setDataType(TokenType::Char),
              _ => value[0].setDataType(TokenType::None)
            }
            //
          }
        }
        TokenType::Link =>
        { // Это ссылка на структуру, может выдать значение, запустить метод и т.д.
          // todo ? хз что это, имелось ввиду не для FFI.
          //let parameters: Parameters = self.getCallParameters(value, i, &mut valueLength);

          let data: String = value[i].getData().toString().unwrap_or_default();
          let mut link: Vec<String> = Self::parseLink(&data);

          // Если следом реальные скобки вызова — вычисляем настоящие аргументы 
          // (а не пустой список), чтобы их можно было прокинуть как в FFI-путь ниже, 
          // так и в обычный nested-вызов через structure.parent (см. import()).
          //
          // Без скобок это чтение, а не вызов: `parameters` = `None`.
          // `linkExpression` по этому различает чтение значения и запуск метода:
          // если отдать `Some(vec![])` и для чтения (`a.c + 1`), конец ссылки
          // примет чтение за вызов.
          let hasCallParens: bool =
            i+1 < valueLength && *value[i+1].getDataType() == TokenType::CircleBracketBegin;
          let callParameters: Option< Vec<Token> > = if hasCallParens
          {
            let bracketLines: Vec< Arc<RwLock<Line>> > = value[i+1].lines.clone().unwrap_or_default();
            Some(
              Parameters::new(Some(bracketLines))
                .getAllExpressions(self)
                .unwrap_or_default()
            )
          } else { None };

          let linkResult: Token = self.linkExpression(None, &mut link, callParameters);
            //parameters.getAll()); todo? хз что это, имелось ввиду не для ffi.
          
          // Проверяем, не является ли результат вызовом динамической библиотеки.
          //
          // todo Правда это выглядит криво, вдруг другие nested будут. Мб тип ему сделать? Типо nativeCall.
          'none: 
          {
            if let Some(lines) = &linkResult.lines
            {
              if let Some(firstLineLink) = lines.first()
              {
                let firstLine: RwLockReadGuard<Line> = firstLineLink.read().unwrap();
                if let Some(tokens) = &firstLine.tokens 
                {
                  if tokens.len() == 2
                    && tokens[0].getDataType() == &TokenType::String
                    && tokens[1].getDataType() == &TokenType::String
                  {
                    let libraryPath: String = tokens[0].getData().toString().unwrap();
                    let methodName: String = tokens[1].getData().toString().unwrap();

                    // Получаем аргументы из `value[i+1]` — скобка;
                    // Без скобок это не вызов, а просто ссылка на метод.
                    if !(i+1 < valueLength && *value[i+1].getDataType() == TokenType::CircleBracketBegin) {
                      break 'none;
                    }
                    let bracketLines: Vec< Arc<RwLock<Line>> > =
                      value[i+1].lines.clone().unwrap_or_default();
                    let parameters: Parameters = Parameters::new(Some(bracketLines));
                    let mut parametersTokens: Vec<Token> = parameters.getAllExpressions(self).unwrap_or_default();

                    // Вызов через FFI.
                    // Если мы внутри FFI структуры — используем `scope retention`. 
                    // Иначе —  временный scope через макрос.
                    // Тип результата задаёт expect: `Discard` / `Infer` / `Typed` (см. `bridge::FfiExpect`).
                    // todo Заменить string на abi-ffi
                    let ffiResult: Result<Token, String> = if let Some(result) = 
                      scopeStack::withCurrentFfiScope(|scope| {
                        callExternalWithScope(scope, &libraryPath, &methodName, &mut parametersTokens, expect)
                      }) 
                    { result } // Мы внутри FFI структуры — `scope` уже удержан.
                    // Временный `scope`.
                    else { callExternal(&libraryPath, &methodName, &mut parametersTokens, expect) };
                    
                    //
                    match ffiResult
                    {
                      Ok(resultToken) =>
                      { // Токен результата занимает место ссылки на метод.
                        value[i] = resultToken;
                      }
                      Err(_) =>
                      {
                        value[i].setDataType(TokenType::None);
                        value[i].setData(None);
                      }
                      /* todo Вообще мог быть отдельный флаг для работы — чтобы выводить ошибки.
                           Или можно сделать это частью скрытых полей вывода по типу .error и т.д.    
                      Err(e) => {
                        eprintln!("[rts FFI] lib='{}' method='{}' err='{}'", libraryPath, methodName, e);
                        value[i].setDataType(TokenType::None);
                        value[i].setData(None);
                      }
                      */
                      //
                    }
                    // Скобки с аргументами уже использованы вызовом — убираем их из выражения,
                    // чтобы результат остался единственным значением (`libc.f(1) + 1`).
                    value.remove(i+1);
                    valueLength -= 1;
                  }
                  //
                }
              }
            } else 
            { // Стандартный вариант результата: обычный (не-FFI) nested-вызов
              // через structure.parent внутри linkExpression (см. import()),
              // либо просто значение по ссылке.
              value[i].setDataType( *linkResult.getDataType() );
              value[i].setData( linkResult.getData() );

              // Скобки вызова уже использованы (реальные аргументы вычислены
              // и переданы выше через realParameters) — убираем их из
              // выражения, аналогично FFI-ветке.
              if hasCallParens
              {
                value.remove(i+1);
                valueLength -= 1;
              }
            }
            //
          }
        } 
        TokenType::Minus =>
        { // Это выражение в круглых скобках, но перед ними отрицание `-`.
          if i+1 < valueLength &&
             *value[i+1].getDataType() == TokenType::CircleBracketBegin
          { // Считаем выражение внутри скобок.
            value[i+1] =
            {
              if let Some(lines) = &value[i+1].lines
              {
                let line: RwLockReadGuard<Line> = lines[0].read().unwrap();
                if let Some(mut tokenTokens) = line.tokens.clone() // todo Может быть не 0.
                { // Если получилось то оставляем его.
                  self.expression(&mut tokenTokens)
                } else
                { // Если не получилось, то просто None.
                  Token::newEmpty(TokenType::None)
                }
                //
              } else {
                Token::newEmpty(TokenType::None)
              }
            };
            // Меняем отрицание.
            let tokenData: String = value[i+1].getData().toString().unwrap_or_default();
            if tokenData.starts_with('-')
            { // Если это было отрицательное выражение, то делаем его положительным.
              value[i+1].setData(
                tokenData.chars().skip(1).collect::<String>()
              );
              value[i].setDataType(TokenType::Plus);
            } else
            { // Если это не было отрицательным выражением, то делаем его отрицательным.
              // todo Что тут?
              //value[i+1].setData(
              //  format!("-{}", tokenData)
              //);
              value[i+1].setData(tokenData);
            }

            i += 1; // Мы уже посчитали скобку.
          }
        }
        TokenType::CircleBracketBegin =>
        { // Это просто выражение в круглых скобках.
          value[i] =
            if let Some(linesLinks) = &value[i].lines
            {
              if !linesLinks.is_empty()
              {
                let line: RwLockReadGuard<Line> = linesLinks[0].read().unwrap();
                if let Some(mut tokenTokens) = line.tokens.clone() // todo Может быть не 0.
                { // Если получилось, то оставляем его.
                  self.expression(&mut tokenTokens)
                } else
                { // Если не получилось, то просто None.
                  Token::newEmpty(TokenType::None)
                }
                //
              } else
              { // Линий не было.
                Token::newEmpty(TokenType::None)
              }
              //
            } else {
              Token::newEmpty(TokenType::None)
            }
        }
        _ =>
        { // Это либо метод, либо просто слово-структура.
          if i+1 < valueLength && *value[i+1].getDataType() == TokenType::CircleBracketBegin
          {
            // Запускает метод; но он может быть либо обычный, либо из ссылки.
            let structureName:String = value[i].getData().toString().unwrap_or_default();
            let mut runBasicMethod: bool = true;
            if let Some(structureLink) = self.getStructureByScope(&structureName)
            { // Мы должны проверить, что структура имеет только одно вложение.
              let structure: RwLockReadGuard<Self> = structureLink.read().unwrap();
              if let Some(lines) = &structure.lines
              {
                
                if lines.len() == 1
                {
                  let line: RwLockReadGuard<Line> = lines[0].read().unwrap();
                  if let Some(tokens) = &line.tokens
                  {
                    
                    if tokens.len() == 1
                    {
                      // todo: Вообще должна быть проверка на TokenType::Link.
                      if *tokens[0].getDataType() == TokenType::Word
                      {
                        self.linkExpression(
                          None,
                          &mut [
                            tokens[0].getData().toString().unwrap_or_default()
                          ].to_vec(),
                          Some(vec![]) // todo: Передать параметры функции.
                        );
                        runBasicMethod = false; // Запуск метода по ссылке.
                      } // Если этот один токен не был ссылкой, то пропускаем.
                    } // Если больше одного токена, то пропускаем.
                    
                  }
                } // Если вложений больше 1, то пропускаем;.
                
                //
              } // Если линий нет, то пропускаем.
            } // Если структуры не было, то пропускаем.
            if runBasicMethod
            { // Запуск обычного метода.
              self.functionCall(value, &mut valueLength, i);
            }
          } else 
          {
            if *value[i].getDataType() == TokenType::Word
            { // Вычисляем значение для struct имени только при типе TokenType::Word.
              self.replaceStructureByName(value, i);
            }
          }
          //
        }
      }
      i += 1;
    }

    // Далее идут варианты математических и логических операций.
    // Проверка `/`
    // todo * пока отключен: его нужно включать вместе с проверкой Value::Mul
    self.expressionOp(value, &mut valueLength, &[TokenType::Divide]);

    // Проверка `+` и `-`
    self.expressionOp(value, &mut valueLength, &[TokenType::Plus, TokenType::Minus]);

    // Проверка сравнений: результат `True`/`False` (#39).
    // Идут после арифметики, поэтому `a + 1 = b` читается как `(a + 1) = b`.
    self.expressionOp(value, &mut valueLength,
      &[TokenType::Equals, TokenType::NotEquals,
        TokenType::GreaterThan, TokenType::LessThan,
        TokenType::GreaterThanOrEquals, TokenType::LessThanOrEquals]
    );

    // Проверка на логические операции `&` и `|`.
    //
    // todo #39: не подключены, добавятся вместе с таблицами троичной логики.
    //self.expressionOp(value, &mut valueLength,
    //  &[TokenType::Inclusion, TokenType::Joint]
    //);

    // Конец чтения выражения
    match valueLength != 0
    {
      // В том случае, если мы имеем всё ещё значение,
      // значит просто вернём 0 элемент, чтобы избавиться от него.
      true => value[0].clone(),
      
      // Если всё пусто, значит пусто.
      false => Token::newEmpty(TokenType::None)
    }
  }

  /// Получает значение операции по левому и правому выражению; Это зависимость для expression;
  /// 
  /// Кроме того, может обрабатывать отрицание при использовании TokenType::Minus.
  fn expressionOp(
    &self, 
    value: &mut Vec<Token>, 
    valueLength: &mut usize, 
    operations: &[TokenType]
  ) -> ()
  {
    let mut i: usize = 0;
    let mut token: Token;
    let mut tokenType: &TokenType;

    while i < *valueLength
    { 
      if *valueLength == 1 
      { // Если остался только 1 токен — дальше нечего делать.
        break;
      }
      if i == 0
      { // Если `i == 0`, не можем начать, потому что нужен оператор.
        i += 1; 
        continue;
      }

      // `true` — если будет входящий в operations операция.
      token = value[i].clone();
      tokenType = token.getDataType();
      if i+1 < *valueLength && operations.contains(tokenType)
      { // Вычисление заданной операции между двумя операндами.
        value[i-1] = tokenType.calculate(&value[i-1], &value[i+1]);

        value.remove(i); // remove op
        value.remove(i); // remove right value
        *valueLength -= 2;
        continue;
      } else
      // Подразумевается, что нет оператора — поэтому два операнда,
      // поэтому мы можем проверить: `value -value2`;
      // потому что минус входит в число и мы можем просто проверить 2 токена.
      // Это то же самое, что: `10-20` = `10+(-20)`.
      //
      // Это только для + и -; в остальных проходах слитый минус (`-6`)
      // обычный операнд и его нужно пропустить: `10 -6 / 2` = `10 + (-6 / 2)`.
      if operations.contains(&TokenType::Plus) &&
         matches!(*tokenType, TokenType::Int | TokenType::Float)
      {
        value[i-1] = TokenType::Plus.calculate(&value[i-1], &value[i]);

        value.remove(i); // Remove `UInt`.
        *valueLength -= 1;
        continue;
      }

      i += 1;
    }
  }
  
  // ===============================================================================================
}

// =================================================================================================
