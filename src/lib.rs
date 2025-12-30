#![deny(clippy::all)]

use napi::bindgen_prelude::{BigInt, Buffer, Result};
use napi_derive::napi;
use process_api as api;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY;
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

#[napi]
pub fn plus_100(input: u32) -> u32 {
  input + 100
}

fn err<E: std::fmt::Display>(e: E) -> napi::Error {
  napi::Error::from_reason(e.to_string())
}

fn bigint_to_u64(value: BigInt) -> Result<u64> {
  if value.sign_bit {
    return Err(napi::Error::from_reason("不支持负数 BigInt".to_string()));
  }
  match value.words.len() {
    0 => Ok(0),
    1 => Ok(value.words[0]),
    _ => Err(napi::Error::from_reason("BigInt 超出 u64 范围".to_string())),
  }
}

fn u64_to_bigint(value: u64) -> BigInt {
  if value == 0 {
    BigInt {
      sign_bit: false,
      words: vec![],
    }
  } else {
    BigInt {
      sign_bit: false,
      words: vec![value],
    }
  }
}

fn bigint_to_i64(value: BigInt) -> Result<i64> {
  match value.words.len() {
    0 => Ok(0),
    1 => {
      let abs = value.words[0];
      if value.sign_bit {
        if abs > (i64::MAX as u64) + 1 {
          return Err(napi::Error::from_reason("BigInt 超出 i64 范围".to_string()));
        }
        if abs == (i64::MAX as u64) + 1 {
          Ok(i64::MIN)
        } else {
          Ok(-(abs as i64))
        }
      } else {
        if abs > i64::MAX as u64 {
          return Err(napi::Error::from_reason("BigInt 超出 i64 范围".to_string()));
        }
        Ok(abs as i64)
      }
    }
    _ => Err(napi::Error::from_reason("BigInt 超出 i64 范围".to_string())),
  }
}

fn i64_to_bigint(value: i64) -> BigInt {
  if value == 0 {
    return BigInt {
      sign_bit: false,
      words: vec![],
    };
  }

  if value > 0 {
    BigInt {
      sign_bit: false,
      words: vec![value as u64],
    }
  } else {
    let abs = (value as i128).abs() as u64;
    BigInt {
      sign_bit: true,
      words: vec![abs],
    }
  }
}

fn offsets_to_usize(offsets: Vec<BigInt>) -> Result<Vec<usize>> {
  if offsets.is_empty() {
    return Err(napi::Error::from_reason("addressOffsets 不能为空".to_string()));
  }
  offsets
    .into_iter()
    .map(|v| {
      let v = bigint_to_u64(v)?;
      usize::try_from(v).map_err(|_| napi::Error::from_reason("addressOffsets 超出当前架构可表示范围".to_string()))
    })
    .collect()
}

fn hwnd_from_bigint(hwnd: BigInt) -> Result<HWND> {
  let hwnd_u64 = bigint_to_u64(hwnd)?;
  let hwnd_usize = usize::try_from(hwnd_u64)
    .map_err(|_| napi::Error::from_reason("hwnd 超出当前架构可表示范围".to_string()))?;
  Ok(HWND(hwnd_usize as *mut core::ffi::c_void))
}

fn hwnd_to_bigint(hwnd: HWND) -> BigInt {
  u64_to_bigint(hwnd.0 as usize as u64)
}

fn vkeys_from_u16(keys: Vec<u16>) -> Vec<VIRTUAL_KEY> {
  keys.into_iter().map(VIRTUAL_KEY).collect()
}

#[napi(object)]
pub struct ProcessInfo {
  pub pid: u32,
  pub exe_name: String,
}

#[napi(object)]
pub struct WindowRect {
  pub left: i32,
  pub top: i32,
  pub right: i32,
  pub bottom: i32,
}

#[napi]
pub fn list_processes() -> Result<Vec<ProcessInfo>> {
  let processes = api::list_processes().map_err(err)?;
  Ok(
    processes
      .into_iter()
      .map(|p| ProcessInfo {
        pid: p.pid,
        exe_name: p.exe_name,
      })
      .collect(),
  )
}

#[napi]
pub fn find_processes_by_name(name: String) -> Result<Vec<ProcessInfo>> {
  let processes = api::find_processes_by_name(&name).map_err(err)?;
  Ok(
    processes
      .into_iter()
      .map(|p| ProcessInfo {
        pid: p.pid,
        exe_name: p.exe_name,
      })
      .collect(),
  )
}

#[napi]
pub struct ProcessHandle {
  pid: u32,
  process: api::ProcessBlock,
}

#[napi]
impl ProcessHandle {
  #[napi(getter)]
  pub fn pid(&self) -> u32 {
    self.pid
  }

  #[napi(getter)]
  pub fn pointer_width(&self) -> u32 {
    match self.process.pointer_width() {
      api::PointerWidth::X32 => 32,
      api::PointerWidth::X64 => 64,
    }
  }

  #[napi]
  pub fn read_bool(&self, address_offsets: Vec<BigInt>) -> Result<bool> {
    let block = self
      .process
      .memory_block::<bool>(offsets_to_usize(address_offsets)?);
    block.read().map_err(err)
  }

  #[napi]
  pub fn write_bool(&self, address_offsets: Vec<BigInt>, value: bool) -> Result<()> {
    let block = self
      .process
      .memory_block::<bool>(offsets_to_usize(address_offsets)?);
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_u8(&self, address_offsets: Vec<BigInt>) -> Result<u8> {
    let block = self.process.memory_block::<u8>(offsets_to_usize(address_offsets)?);
    block.read().map_err(err)
  }

  #[napi]
  pub fn write_u8(&self, address_offsets: Vec<BigInt>, value: u8) -> Result<()> {
    let block = self.process.memory_block::<u8>(offsets_to_usize(address_offsets)?);
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_i8(&self, address_offsets: Vec<BigInt>) -> Result<i8> {
    let block = self.process.memory_block::<i8>(offsets_to_usize(address_offsets)?);
    block.read().map_err(err)
  }

  #[napi]
  pub fn write_i8(&self, address_offsets: Vec<BigInt>, value: i8) -> Result<()> {
    let block = self.process.memory_block::<i8>(offsets_to_usize(address_offsets)?);
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_u16(&self, address_offsets: Vec<BigInt>) -> Result<u16> {
    let block = self
      .process
      .memory_block::<u16>(offsets_to_usize(address_offsets)?);
    block.read().map_err(err)
  }

  #[napi]
  pub fn write_u16(&self, address_offsets: Vec<BigInt>, value: u16) -> Result<()> {
    let block = self
      .process
      .memory_block::<u16>(offsets_to_usize(address_offsets)?);
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_i16(&self, address_offsets: Vec<BigInt>) -> Result<i16> {
    let block = self
      .process
      .memory_block::<i16>(offsets_to_usize(address_offsets)?);
    block.read().map_err(err)
  }

  #[napi]
  pub fn write_i16(&self, address_offsets: Vec<BigInt>, value: i16) -> Result<()> {
    let block = self
      .process
      .memory_block::<i16>(offsets_to_usize(address_offsets)?);
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_u32(&self, address_offsets: Vec<BigInt>) -> Result<u32> {
    let block = self
      .process
      .memory_block::<u32>(offsets_to_usize(address_offsets)?);
    block.read().map_err(err)
  }

  #[napi]
  pub fn write_u32(&self, address_offsets: Vec<BigInt>, value: u32) -> Result<()> {
    let block = self
      .process
      .memory_block::<u32>(offsets_to_usize(address_offsets)?);
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_i32(&self, address_offsets: Vec<BigInt>) -> Result<i32> {
    let block = self
      .process
      .memory_block::<i32>(offsets_to_usize(address_offsets)?);
    block.read().map_err(err)
  }

  #[napi]
  pub fn write_i32(&self, address_offsets: Vec<BigInt>, value: i32) -> Result<()> {
    let block = self
      .process
      .memory_block::<i32>(offsets_to_usize(address_offsets)?);
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_u64(&self, address_offsets: Vec<BigInt>) -> Result<BigInt> {
    let block = self
      .process
      .memory_block::<u64>(offsets_to_usize(address_offsets)?);
    let value = block.read().map_err(err)?;
    Ok(u64_to_bigint(value))
  }

  #[napi]
  pub fn write_u64(&self, address_offsets: Vec<BigInt>, value: BigInt) -> Result<()> {
    let block = self
      .process
      .memory_block::<u64>(offsets_to_usize(address_offsets)?);
    let value = bigint_to_u64(value)?;
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_i64(&self, address_offsets: Vec<BigInt>) -> Result<BigInt> {
    let block = self
      .process
      .memory_block::<i64>(offsets_to_usize(address_offsets)?);
    let value = block.read().map_err(err)?;
    Ok(i64_to_bigint(value))
  }

  #[napi]
  pub fn write_i64(&self, address_offsets: Vec<BigInt>, value: BigInt) -> Result<()> {
    let block = self
      .process
      .memory_block::<i64>(offsets_to_usize(address_offsets)?);
    let value = bigint_to_i64(value)?;
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_f32(&self, address_offsets: Vec<BigInt>) -> Result<f64> {
    let block = self
      .process
      .memory_block::<f32>(offsets_to_usize(address_offsets)?);
    let value = block.read().map_err(err)?;
    Ok(value as f64)
  }

  #[napi]
  pub fn write_f32(&self, address_offsets: Vec<BigInt>, value: f64) -> Result<()> {
    let block = self
      .process
      .memory_block::<f32>(offsets_to_usize(address_offsets)?);
    block.write(value as f32).map_err(err)
  }

  #[napi]
  pub fn read_f64(&self, address_offsets: Vec<BigInt>) -> Result<f64> {
    let block = self
      .process
      .memory_block::<f64>(offsets_to_usize(address_offsets)?);
    block.read().map_err(err)
  }

  #[napi]
  pub fn write_f64(&self, address_offsets: Vec<BigInt>, value: f64) -> Result<()> {
    let block = self
      .process
      .memory_block::<f64>(offsets_to_usize(address_offsets)?);
    block.write(value).map_err(err)
  }

  #[napi]
  pub fn read_bytes(&self, address_offsets: Vec<BigInt>, length: u32) -> Result<Buffer> {
    let block = self
      .process
      .memory_block::<u8>(offsets_to_usize(address_offsets)?);

    let mut out: Vec<u8> = Vec::with_capacity(length as usize);
    for i in 0..(length as usize) {
      out.push(block.read_with_offset(i).map_err(err)?);
    }
    Ok(out.into())
  }

  #[napi]
  pub fn write_bytes(&self, address_offsets: Vec<BigInt>, data: Buffer) -> Result<()> {
    let block = self
      .process
      .memory_block::<u8>(offsets_to_usize(address_offsets)?);
    for (i, b) in data.into_iter().enumerate() {
      block.write_with_offset(i, *b).map_err(err)?;
    }
    Ok(())
  }
}

#[napi]
pub fn open_process(pid: u32) -> Result<ProcessHandle> {
  let process = api::open_process(pid).map_err(err)?;
  Ok(ProcessHandle { pid, process })
}

#[napi]
pub fn get_foreground_window() -> Option<BigInt> {
  api::get_foreground_window().map(hwnd_to_bigint)
}

#[napi]
pub fn is_window(hwnd: BigInt) -> bool {
  let hwnd = hwnd_from_bigint(hwnd);
  let Ok(hwnd) = hwnd else {
    return false;
  };
  api::is_window(hwnd)
}

#[napi]
pub fn is_window_visible(hwnd: BigInt) -> bool {
  let hwnd = hwnd_from_bigint(hwnd);
  let Ok(hwnd) = hwnd else {
    return false;
  };
  api::is_window_visible(hwnd)
}

#[napi]
pub fn find_window(class_name: Option<String>, title: Option<String>) -> Option<BigInt> {
  api::find_window(class_name.as_deref(), title.as_deref()).map(hwnd_to_bigint)
}

#[napi]
pub fn window_text(hwnd: BigInt) -> Result<String> {
  api::window_text(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn window_class_name(hwnd: BigInt) -> Result<String> {
  api::class_name(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn window_rect(hwnd: BigInt) -> Result<WindowRect> {
  let rect = api::window_rect(hwnd_from_bigint(hwnd)?).map_err(err)?;
  Ok(WindowRect {
    left: rect.left,
    top: rect.top,
    right: rect.right,
    bottom: rect.bottom,
  })
}

#[napi]
pub fn windows_by_pid(pid: u32) -> Result<Vec<BigInt>> {
  let hwnds = api::windows_by_pid(pid).map_err(err)?;
  Ok(hwnds.into_iter().map(hwnd_to_bigint).collect())
}

#[napi]
pub fn windows_by_process_name(name: String) -> Result<Vec<BigInt>> {
  let hwnds = api::windows_by_process_name(&name).map_err(err)?;
  Ok(hwnds.into_iter().map(hwnd_to_bigint).collect())
}

#[napi]
pub fn first_visible_window_by_pid(pid: u32) -> Result<Option<BigInt>> {
  api::first_visible_window_by_pid(pid)
    .map(|v| v.map(hwnd_to_bigint))
    .map_err(err)
}

#[napi]
pub fn first_visible_window_by_process_name(name: String) -> Result<Option<BigInt>> {
  api::first_visible_window_by_process_name(&name)
    .map(|v| v.map(hwnd_to_bigint))
    .map_err(err)
}

#[napi]
pub fn window_pid(hwnd: BigInt) -> Result<u32> {
  let mut pid = 0u32;
  unsafe {
    GetWindowThreadProcessId(hwnd_from_bigint(hwnd)?, Some(&mut pid));
  }
  Ok(pid)
}

#[napi]
pub fn find_window_pid(class_name: Option<String>, title: Option<String>) -> Result<Option<u32>> {
  let hwnd = api::find_window(class_name.as_deref(), title.as_deref());
  let Some(hwnd) = hwnd else {
    return Ok(None);
  };
  let mut pid = 0u32;
  unsafe {
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
  }
  Ok(Some(pid))
}

#[napi]
pub fn bring_to_foreground(hwnd: BigInt) -> Result<()> {
  api::bring_to_foreground(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn set_window_topmost(hwnd: BigInt, topmost: bool) -> Result<()> {
  api::set_window_topmost(hwnd_from_bigint(hwnd)?, topmost).map_err(err)
}

#[napi]
pub fn show_window(hwnd: BigInt) -> Result<()> {
  api::show_window(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn hide_window(hwnd: BigInt) -> Result<()> {
  api::hide_window(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn minimize_window(hwnd: BigInt) -> Result<()> {
  api::minimize_window(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn maximize_window(hwnd: BigInt) -> Result<()> {
  api::maximize_window(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn restore_window(hwnd: BigInt) -> Result<()> {
  api::restore_window(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn move_window(hwnd: BigInt, x: i32, y: i32, width: i32, height: i32, repaint: bool) -> Result<()> { 
  api::move_window(hwnd_from_bigint(hwnd)?, x, y, width, height, repaint).map_err(err)
}

#[napi]
pub fn close_window(hwnd: BigInt) -> Result<()> {
  api::close_window(hwnd_from_bigint(hwnd)?).map_err(err)
}

#[napi]
pub fn send_hotkey(keys: Vec<u16>) -> Result<()> {
  let vkeys = vkeys_from_u16(keys);
  api::send_hotkey(&vkeys).map_err(err)
}

#[napi]
pub fn send_hotkey_to_window(hwnd: BigInt, keys: Vec<u16>) -> Result<()> {
  let vkeys = vkeys_from_u16(keys);
  api::send_hotkey_to_window(hwnd_from_bigint(hwnd)?, &vkeys).map_err(err)
}
