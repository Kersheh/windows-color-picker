use windows::Win32::Graphics::Gdi::{
  BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetPixel,
  ReleaseDC, SelectObject, SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;

/// Represents a color with RGB components
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
  pub r: u8,
  pub g: u8,
  pub b: u8,
}

impl Color {
  pub fn new(r: u8, g: u8, b: u8) -> Self {
    Self { r, g, b }
  }

  /// Sample the color at a screen position using BitBlt capture
  pub fn sample_at(x: i32, y: i32) -> Option<Self> {
    unsafe {
      let desktop = GetDesktopWindow();
      let screen_dc = GetDC(desktop);
      if screen_dc.is_invalid() {
        return None;
      }

      let mem_dc = CreateCompatibleDC(screen_dc);
      if mem_dc.is_invalid() {
        ReleaseDC(desktop, screen_dc);
        return None;
      }

      let bitmap = CreateCompatibleBitmap(screen_dc, 1, 1);
      if bitmap.is_invalid() {
        let _ = DeleteDC(mem_dc);
        ReleaseDC(desktop, screen_dc);
        return None;
      }

      let old_bitmap = SelectObject(mem_dc, bitmap);
      let success = BitBlt(mem_dc, 0, 0, 1, 1, screen_dc, x, y, SRCCOPY);

      let color = if success.is_ok() {
        let colorref = GetPixel(mem_dc, 0, 0);
        let r = (colorref.0 & 0xFF) as u8;
        let g = ((colorref.0 >> 8) & 0xFF) as u8;
        let b = ((colorref.0 >> 16) & 0xFF) as u8;
        Some(Color::new(r, g, b))
      } else {
        None
      };

      SelectObject(mem_dc, old_bitmap);
      let _ = DeleteObject(bitmap);
      let _ = DeleteDC(mem_dc);
      ReleaseDC(desktop, screen_dc);

      color
    }
  }

  /// Returns hex string like "#FF5733"
  pub fn hex(self) -> String {
    format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
  }

  /// Returns RGB string like "rgb(255, 87, 51)"
  pub fn rgb_string(self) -> String {
    format!("rgb({}, {}, {})", self.r, self.g, self.b)
  }

  /// Returns HSL string like "hsl(11, 100%, 60%)"
  pub fn hsl_string(self) -> String {
    let (h, s, l) = self.hsl();
    format!("hsl({}, {}%, {}%)", h, s, l)
  }

  /// Convert to HSL, returns (hue 0-360, saturation 0-100, lightness 0-100)
  pub fn hsl(self) -> (u16, u8, u8) {
    let r = self.r as f32 / 255.0;
    let g = self.g as f32 / 255.0;
    let b = self.b as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let l = (max + min) / 2.0;

    if delta == 0.0 {
      return (0, 0, (l * 100.0).round() as u8);
    }

    let s = if l < 0.5 {
      delta / (max + min)
    } else {
      delta / (2.0 - max - min)
    };

    let h = if max == r {
      let mut h = (g - b) / delta;
      if g < b {
        h += 6.0;
      }
      h
    } else if max == g {
      (b - r) / delta + 2.0
    } else {
      (r - g) / delta + 4.0
    };

    (
      (h * 60.0).round() as u16,
      (s * 100.0).round() as u8,
      (l * 100.0).round() as u8,
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_hex_format() {
    assert_eq!(Color::new(255, 87, 51).hex(), "#FF5733");
    assert_eq!(Color::new(0, 0, 0).hex(), "#000000");
    assert_eq!(Color::new(255, 255, 255).hex(), "#FFFFFF");
  }

  #[test]
  fn test_rgb_string() {
    assert_eq!(Color::new(255, 87, 51).rgb_string(), "rgb(255, 87, 51)");
  }

  #[test]
  fn test_hsl_red() {
    let (h, s, l) = Color::new(255, 0, 0).hsl();
    assert_eq!(h, 0);
    assert_eq!(s, 100);
    assert_eq!(l, 50);
  }

  #[test]
  fn test_hsl_green() {
    let (h, s, l) = Color::new(0, 255, 0).hsl();
    assert_eq!(h, 120);
    assert_eq!(s, 100);
    assert_eq!(l, 50);
  }

  #[test]
  fn test_hsl_blue() {
    let (h, s, l) = Color::new(0, 0, 255).hsl();
    assert_eq!(h, 240);
    assert_eq!(s, 100);
    assert_eq!(l, 50);
  }

  #[test]
  fn test_hsl_gray() {
    let (h, s, l) = Color::new(128, 128, 128).hsl();
    assert_eq!(h, 0);
    assert_eq!(s, 0);
    assert_eq!(l, 50);
  }
}
