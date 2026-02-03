#![windows_subsystem = "windows"]

mod color;
mod overlay;

use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use clipboard_win::{formats, set_clipboard};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::HiDpi::{SetProcessDpiAwareness, PROCESS_PER_MONITOR_DPI_AWARE};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
  CallNextHookEx, DispatchMessageW, GetMessageW, PostQuitMessage, SetWindowsHookExW,
  TranslateMessage, UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT,
  WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
};

use color::Color;
use overlay::Overlay;

static mut MOUSE_HOOK: HHOOK = HHOOK(null_mut());
static mut KEYBOARD_HOOK: HHOOK = HHOOK(null_mut());
static mut OVERLAY: Option<Overlay> = None;
static mut CURRENT_COLOR: Option<Color> = None;
static SHOULD_COPY: AtomicBool = AtomicBool::new(false);
static SHOULD_EXIT: AtomicBool = AtomicBool::new(false);

fn main() {
  // Set DPI awareness before creating any windows
  unsafe {
    let _ = SetProcessDpiAwareness(PROCESS_PER_MONITOR_DPI_AWARE);
  }

  if let Err(e) = run() {
    eprintln!("Error: {}", e);
  }
}

fn run() -> windows::core::Result<()> {
  unsafe {
    // Create overlay window
    let overlay = Overlay::new()?;
    overlay.show();
    OVERLAY = Some(overlay);

    // Install mouse hook
    MOUSE_HOOK = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), None, 0)?;

    // Install keyboard hook
    KEYBOARD_HOOK = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), None, 0)?;

    // Message loop
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
      let _ = TranslateMessage(&msg);
      DispatchMessageW(&msg);
    }

    // Cleanup hooks first
    let _ = UnhookWindowsHookEx(MOUSE_HOOK);
    let _ = UnhookWindowsHookEx(KEYBOARD_HOOK);

    // Copy to clipboard if requested
    if SHOULD_COPY.load(Ordering::SeqCst) {
      if let Some(color) = CURRENT_COLOR {
        let hex = color.hex();
        let _ = set_clipboard(formats::Unicode, &hex);
      }
    }
  }

  Ok(())
}

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  if code >= 0 {
    let mouse_info = *(lparam.0 as *const MSLLHOOKSTRUCT);
    let x = mouse_info.pt.x;
    let y = mouse_info.pt.y;

    match wparam.0 as u32 {
      WM_MOUSEMOVE => {
        // Sample color at cursor position
        if let Some(color) = Color::sample_at(x, y) {
          CURRENT_COLOR = Some(color);

          // Update overlay
          if let Some(ref overlay) = OVERLAY {
            overlay.update(x, y, color);
          }
        }
      }
      WM_LBUTTONDOWN => {
        // Signal to copy and exit
        SHOULD_COPY.store(true, Ordering::SeqCst);
        PostQuitMessage(0);
      }
      _ => {}
    }
  }

  CallNextHookEx(MOUSE_HOOK, code, wparam, lparam)
}

unsafe extern "system" fn keyboard_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  if code >= 0 && wparam.0 as u32 == WM_KEYDOWN {
    let kb_info = *(lparam.0 as *const KBDLLHOOKSTRUCT);

    // Check for ESC key
    if kb_info.vkCode == VK_ESCAPE.0 as u32 {
      SHOULD_EXIT.store(true, Ordering::SeqCst);
      PostQuitMessage(0);
    }
  }

  CallNextHookEx(KEYBOARD_HOOK, code, wparam, lparam)
}
