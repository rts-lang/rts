// =================================================================================================

/// Считает количество подряд идущих `#`, начиная с buffer[index];
/// 
/// Ограничено 3 — это максимальный уровень метки комментария.
const fn hashRunLength(buffer: &[u8], index: usize, bufferLength: usize) -> usize
{
  let mut length: usize = 0;
  while length < 3 && index+length < bufferLength && buffer[index+length] == b'#'
  {
    length += 1;
  }
  length
}

/// Пропускает комментарий любого уровня, начиная с buffer[*index] == b'#';
/// Определяет уровень по количеству `#` и передаёт чтение дальше
///
/// `#` — до конца строки строго; либо до `##`/`###`, если они встретились раньше
/// 
/// `##` — `\n` игнорируется, идёт до закрывающей `##`; либо до `#` или `###`
/// 
/// `###` — `\n`, `#` и `##` внутри игнорируются, идёт строго до закрывающей `###`;
/// удобно для комментирования больших участков кода с комментами внутри.
pub const fn deleteComment(buffer: &[u8], index: &mut usize, bufferLength: usize) -> ()
{
  let level: usize = hashRunLength(buffer, *index, bufferLength);
  *index += level; // Пропускаем открывающую метку.

  match level
  {
    1 => deleteSingleComment(buffer, index, bufferLength),
    2 => deleteDoubleComment(buffer, index, bufferLength),
    _ => deleteTripleComment(buffer, index, bufferLength)
  }
  //
}

/// `#` — идёт строго до конца строки;
/// 
/// прерывается раньше, если встретил `##` или `###` — они не потребляются.
const fn deleteSingleComment(buffer: &[u8], index: &mut usize, bufferLength: usize) -> ()
{
  while *index < bufferLength && buffer[*index] != b'\n'
  {
    if buffer[*index] == b'#' && hashRunLength(buffer, *index, bufferLength) >= 2
    { // Началась `##` или `###` — строчный комментарий обрываем здесь
      return;
    }
    *index += 1;
  }
  //
}

/// `##` — `\n` игнорируется, читает до закрывающей `##`;
/// 
/// на одиночном `#` или на `###` обрывается раньше — они не потребляются.
const fn deleteDoubleComment(buffer: &[u8], index: &mut usize, bufferLength: usize) -> ()
{
  while *index < bufferLength
  {
    if buffer[*index] == b'#'
    {
      match hashRunLength(buffer, *index, bufferLength)
      {
        2 => { *index += 2; return; } // Нашли закрывающую `##` — потребляем.
        _ => { return; } // Одиночный `#` или `###` — обрыв без потребления.
      }
    }
    *index += 1;
  }
  //
}

/// `###` — `\n`, `#` и `##` внутри игнорируются;
/// 
/// читает строго до закрывающей `###`.
const fn deleteTripleComment(buffer: &[u8], index: &mut usize, bufferLength: usize) -> ()
{
  while *index < bufferLength
  {
    if buffer[*index] == b'#' && hashRunLength(buffer, *index, bufferLength) >= 3
    { // Нашли закрывающую `###` — потребляем.
      *index += 3;
      return;
    }
    *index += 1;
  }
  //
}

// =================================================================================================
