#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]

include!("prelude.rs");

// =================================================================================================

#[cfg(not(feature = "analyzer"))]
use std::sync::{Arc, RwLock, RwLockWriteGuard};
#[cfg(not(feature = "analyzer"))]
use crate::parser::bytes::Bytes;
#[cfg(not(feature = "analyzer"))]
use crate::parser::{createMainStructure, readStructureLines};
#[cfg(not(feature = "analyzer"))]
use crate::parser::structure::structure::{Structure, StructureKind, StructureMut};
#[cfg(not(feature = "analyzer"))]
use crate::parser::structure::storageType::{PrimitiveType, StorageType};
#[cfg(not(feature = "analyzer"))]
use crate::tokenizer::tokenizer::readTokensSimple;
#[cfg(not(feature = "analyzer"))]
use crate::tokenizer::types::line::Line;
#[cfg(not(feature = "analyzer"))]
use crate::tokenizer::types::token::Token;

// todo удалить mods
pub mod tokenizer;
pub mod parser;
#[cfg(all(not(target_family = "wasm"), not(feature = "analyzer")))]
mod logger;
#[cfg(feature = "analyzer")]
mod analyzer;

// =================================================================================================

/// Основная структура-прокладка для создания оболочки
/// между RTS-lib и другим проектом.
#[cfg(not(feature = "analyzer"))]
pub struct RTS 
{
  /// Структура namespace: живёт в RTS, а в основную структуру
  /// вкладывается заново при каждом запуске, потому что основная у запуска своя.
  namespace: Arc<RwLock<Structure>>
}

#[cfg(not(feature = "analyzer"))]
impl RTS 
{
  /// Создаёт namespace структуру и RTS оболочку.
  pub fn new(name: String) -> Self 
  {
    Self {
      namespace: Arc::new(RwLock::new(
        Structure::new(
          Some(name),
          StructureMut::Constant,
          StructureKind::Storage
          {
            dataType: StorageType::Primitive(PrimitiveType::List),
            unionTypes: None
          },
          // В линии структуры
          Some(vec![
            Arc::new(RwLock::new(
              Line
              {
                tokens: None,
                lines: None
              }
            ))
          ]),
          None // Родитель появится при запуске: это основная структура запуска.
        )
      ))
    }
  }
  
  /// Добавляет структуру в namespace структуру.
  pub fn newStructure(
    &self, 
    structureName: String, 
    structureMut: StructureMut, 
    storageType: StorageType, 
    structureTokens: Vec<Token>
  )
  {
    let namespaceStructure: RwLockWriteGuard<Structure> = self.namespace.write().unwrap();
    namespaceStructure.pushStructure(
      Arc::new(RwLock::new(Structure::new(
        Some(structureName),
        structureMut,
        StructureKind::Storage
        {
          dataType: storageType,
          unionTypes: None
        },
        // В линии структуры
        Some(vec![
          Arc::new(RwLock::new(
            Line
            {
              tokens: Some(structureTokens),
              lines: None
            }
          ))
        ]),
        Some( self.namespace.clone() ) // Ссылаемся на родителя.
      )))
    );
  }

  /// Запускает код.
  /// 
  /// Основная структура у каждого запуска своя, namespace вкладывается в неё перед чтением.
  pub fn run(&self, code: &str)
  {
    let mut buffer: Vec<u8> = code.as_bytes().to_vec();
    let main: Arc<RwLock<Structure>> = createMainStructure( readTokensSimple(&mut buffer) );
    {
      self.namespace.write().unwrap().parent = Some( main.clone() );
      main.read().unwrap().pushStructure( self.namespace.clone() );
    }
    readStructureLines(main);
  }
  
  // todo desc
  pub fn getNative(method: extern "C" fn(args: &[Token])) -> Bytes
  {
    let ptr: *const () = method as *const ();
    let rawBytes: Vec<u8> = (ptr as usize).to_le_bytes().to_vec();
    //println!("raw bytes ({}): {:?}", rawBytes.len(), rawBytes);
    Bytes::new(rawBytes)
  }
}

// =================================================================================================
