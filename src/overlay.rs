use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
  CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, GetDC, Rectangle, ReleaseDC,
  SelectObject, SetBkMode, SetTextColor, TextOutW, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
  DEFAULT_PITCH, DEFAULT_QUALITY, FF_DONTCARE, FW_NORMAL, OUT_DEFAULT_PRECIS, PS_NULL, PS_SOLID,
  TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
  CreateWindowExW, DefWindowProcW, GetSystemMetrics, LoadCursorW, PostQuitMessage, RegisterClassW,
  SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, HMENU, HWND_TOPMOST, IDC_ARROW, SM_CXSCREEN,
  SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOSIZE, SW_SHOW, WM_DESTROY, WNDCLASSW, WS_EX_TOOLWINDOW,
  WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

use crate::color::Color;

const OVERLAY_WIDTH: i32 = 180;
const OVERLAY_HEIGHT: i32 = 90;
const SWATCH_SIZE: i32 = 50;
const OFFSET_X: i32 = 20;
const OFFSET_Y: i32 = 20;

static mut CURRENT_COLOR: Color = Color {
  r: 128,
  g: 128,
  b: 128,
};

pub struct Overlay {
  hwnd: HWND,
}

impl Overlay {
  pub fn new() -> windows::core::Result<Self> {
    unsafe {
      let hinstance: HINSTANCE = GetModuleHandleW(None)?.into();
      let class_name = w!("ColorPickerOverlay");

      let wc = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(window_proc),
        hInstance: hinstance,
        lpszClassName: class_name,
        hCursor: LoadCursorW(HINSTANCE::default(), IDC_ARROW)?,
        ..Default::default()
      };

      RegisterClassW(&wc);

      let hwnd = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        class_name,
        w!("Color Picker"),
        WS_POPUP | WS_VISIBLE,
        100,
        100,
        OVERLAY_WIDTH,
        OVERLAY_HEIGHT,
        HWND::default(),
        HMENU::default(),
        hinstance,
        None,
      )?;

      Ok(Self { hwnd })
    }
  }

  pub fn show(&self) {
    unsafe {
      let _ = ShowWindow(self.hwnd, SW_SHOW);
      draw_overlay(self.hwnd);
    }
  }

  pub fn update(&self, x: i32, y: i32, color: Color) {
    unsafe {
      CURRENT_COLOR = color;

      let screen_width = GetSystemMetrics(SM_CXSCREEN);
      let screen_height = GetSystemMetrics(SM_CYSCREEN);

      let mut pos_x = x + OFFSET_X;
      let mut pos_y = y + OFFSET_Y;

      if pos_x + OVERLAY_WIDTH > screen_width {
        pos_x = x - OVERLAY_WIDTH - OFFSET_X;
      }
      if pos_y + OVERLAY_HEIGHT > screen_height {
        pos_y = y - OVERLAY_HEIGHT - OFFSET_Y;
      }

      let _ = SetWindowPos(
        self.hwnd,
        HWND_TOPMOST,
        pos_x,
        pos_y,
        0,
        0,
        SWP_NOSIZE | SWP_NOACTIVATE,
      );

      draw_overlay(self.hwnd);
    }
  }
}

unsafe fn draw_overlay(hwnd: HWND) {
  let hdc = GetDC(hwnd);
  if hdc.is_invalid() {
    return;
  }

  // Draw background using Rectangle with selected brush (no border)
  let bg_brush = CreateSolidBrush(COLORREF(0x00303030)); // Dark gray
  let null_pen = CreatePen(PS_NULL, 0, COLORREF(0));
  let old_brush = SelectObject(hdc, bg_brush);
  let old_pen = SelectObject(hdc, null_pen);
  let _ = Rectangle(hdc, 0, 0, OVERLAY_WIDTH + 1, OVERLAY_HEIGHT + 1);
  let _ = SelectObject(hdc, old_brush);
  let _ = SelectObject(hdc, old_pen);
  let _ = DeleteObject(bg_brush);
  let _ = DeleteObject(null_pen);

  // Color swatch
  let color = CURRENT_COLOR;
  let color_val = COLORREF(color.r as u32 | (color.g as u32) << 8 | (color.b as u32) << 16);
  let brush = CreateSolidBrush(color_val);
  let pen = CreatePen(PS_SOLID, 1, COLORREF(0x00808080));
  let old_brush = SelectObject(hdc, brush);
  let old_pen = SelectObject(hdc, pen);
  let _ = Rectangle(hdc, 10, 10, 10 + SWATCH_SIZE, 10 + SWATCH_SIZE);
  let _ = SelectObject(hdc, old_brush);
  let _ = SelectObject(hdc, old_pen);
  let _ = DeleteObject(brush);
  let _ = DeleteObject(pen);

  // Font
  let font = CreateFontW(
    14,
    0,
    0,
    0,
    FW_NORMAL.0 as i32,
    0,
    0,
    0,
    DEFAULT_CHARSET.0 as u32,
    OUT_DEFAULT_PRECIS.0 as u32,
    CLIP_DEFAULT_PRECIS.0 as u32,
    DEFAULT_QUALITY.0 as u32,
    (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
    w!("Consolas"),
  );
  let old_font = SelectObject(hdc, font);
  let _ = SetBkMode(hdc, TRANSPARENT);
  let _ = SetTextColor(hdc, COLORREF(0x00FFFFFF)); // White text

  // Hex
  let hex = color.hex();
  let wide: Vec<u16> = hex.encode_utf16().collect();
  let _ = TextOutW(hdc, 10 + SWATCH_SIZE + 10, 15, &wide);

  // RGB
  let rgb = color.rgb_string();
  let wide: Vec<u16> = rgb.encode_utf16().collect();
  let _ = TextOutW(hdc, 10 + SWATCH_SIZE + 10, 35, &wide);

  // HSL
  let hsl = color.hsl_string();
  let wide: Vec<u16> = hsl.encode_utf16().collect();
  let _ = TextOutW(hdc, 10 + SWATCH_SIZE + 10, 55, &wide);

  let _ = SelectObject(hdc, old_font);
  let _ = DeleteObject(font);

  // Instructions
  let _ = SetTextColor(hdc, COLORREF(0x00888888)); // Gray
  let instr: Vec<u16> = "Click to copy".encode_utf16().collect();
  let _ = TextOutW(hdc, 10, 10 + SWATCH_SIZE + 8, &instr);

  let _ = ReleaseDC(hwnd, hdc);
}

unsafe extern "system" fn window_proc(
  hwnd: HWND,
  msg: u32,
  wparam: WPARAM,
  lparam: LPARAM,
) -> LRESULT {
  match msg {
    WM_DESTROY => {
      PostQuitMessage(0);
      LRESULT(0)
    }
    _ => DefWindowProcW(hwnd, msg, wparam, lparam),
  }
}
