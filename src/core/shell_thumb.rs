//! Miniatures natives Windows (vidéos, audio, PDF, Office, archives…).

use std::path::Path;

use windows::core::HSTRING;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    DIB_RGB_COLORS, HGDIOBJ,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_RESIZETOFIT, SIIGBF_THUMBNAILONLY,
};

struct ComGuard {
    initialized: bool,
}

impl ComGuard {
    fn new() -> Self {
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self {
            initialized: result.is_ok(),
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.initialized {
            unsafe { CoUninitialize() };
        }
    }
}

/// Extrait une miniature RGB(A) pour n'importe quel fichier reconnu par Windows.
pub fn thumbnail(path: &Path, size: u32) -> Option<(usize, usize, Vec<u8>)> {
    let _com = ComGuard::new();

    unsafe {
        let hpath = HSTRING::from(path.as_os_str());
        let factory: IShellItemImageFactory = SHCreateItemFromParsingName(&hpath, None).ok()?;

        let hbitmap = factory
            .GetImage(
                SIZE {
                    cx: size as i32,
                    cy: size as i32,
                },
                SIIGBF_THUMBNAILONLY | SIIGBF_RESIZETOFIT,
            )
            .ok()?;

        let hgdi: HGDIOBJ = hbitmap.into();

        let mut bitmap = BITMAP::default();
        let got_object = GetObjectW(
            hgdi,
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bitmap as *mut _ as *mut _),
        );

        if got_object == 0 {
            let _ = DeleteObject(hgdi);
            return None;
        }

        let width = bitmap.bmWidth.unsigned_abs() as usize;
        let height = bitmap.bmHeight.unsigned_abs() as usize;
        if width == 0 || height == 0 {
            let _ = DeleteObject(hgdi);
            return None;
        }

        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = bitmap.bmWidth;
        info.bmiHeader.biHeight = -(bitmap.bmHeight.abs());
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = windows::Win32::Graphics::Gdi::BI_RGB.0;

        let mut buffer = vec![0u8; width * height * 4];
        let device_context = GetDC(None);
        let lines = GetDIBits(
            device_context,
            hbitmap,
            0,
            height as u32,
            Some(buffer.as_mut_ptr() as *mut _),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = ReleaseDC(None, device_context);
        let _ = DeleteObject(hgdi);

        if lines == 0 {
            return None;
        }

        let mut has_alpha = false;
        for pixel in buffer.chunks_exact_mut(4) {
            pixel.swap(0, 2);
            if pixel[3] != 0 {
                has_alpha = true;
            }
        }
        if !has_alpha {
            for pixel in buffer.chunks_exact_mut(4) {
                pixel[3] = 255;
            }
        }

        Some((width, height, buffer))
    }
}
