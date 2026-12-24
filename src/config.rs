// SPDX-License-Identifier: GPL-3.0-or-later
use crate::menu::Settings;

pub const PROFILES: [&[u8]; 3] = [
    include_bytes!("profiles/1.ini"),
    include_bytes!("profiles/2.ini"),
    include_bytes!("profiles/3.ini"),
];

const KEYS: [&[u8]; 16] = [
    b"Lang", b"Drops", b"Size", b"Pool", b"Walls", b"Reach", b"Spread", b"Clothes", b"Keep", b"Bodies",
    b"Limit", b"Gait", b"Trail", b"Cut", b"Bullets", b"Boom",
];

fn row(key: usize) -> usize {
    if key == 0 { 0 } else { key + 1 }
}

fn options(settings: Settings) -> [u16; 192] {
    let mut buffer = [0; 192];
    let mut i = 0;
    for (row, key) in KEYS.iter().enumerate() {
        let value = settings.index(self::row(row));
        for &c in *key {
            buffer[i] = c as u16;
            i += 1;
        }
        buffer[i] = b'=' as u16;
        buffer[i + 1] = b'0' as u16 + value as u16;
        i += 3;
    }
    buffer
}

fn write_number(out: &mut [u8], mut at: usize, value: u32) -> usize {
    let mut digits = [0u8; 10];
    let mut n = value;
    let mut len = 0;
    loop {
        digits[len] = b'0' + (n % 10) as u8;
        len += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    while len > 0 {
        len -= 1;
        out[at] = digits[len];
        at += 1;
    }
    at
}

pub fn profile_text(settings: Settings, out: &mut [u8; 768]) -> usize {
    let mut at = 0;
    for line in PROFILES[2].split(|&c| c == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        let number = |key: &'static [u8]| line.starts_with(key).then_some(key);
        if let Some(key) = number(b"level=") {
            out[at..at + key.len()].copy_from_slice(key);
            at = write_number(out, at + key.len(), settings.level());
        } else if let Some(key) = number(b"gore_kugeln=") {
            out[at..at + key.len()].copy_from_slice(key);
            at = write_number(out, at + key.len(), settings.bullet_factor());
        } else if let Some(key) = number(b"gore_explosion=") {
            out[at..at + key.len()].copy_from_slice(key);
            at = write_number(out, at + key.len(), settings.boom_factor());
        } else if let Some(key) = number(b"explosion_reichweite=") {
            out[at..at + key.len()].copy_from_slice(key);
            at = write_number(out, at + key.len(), settings.boom_range() as u32);
        } else if let Some(key) = number(b"explosion_chance=") {
            out[at..at + key.len()].copy_from_slice(key);
            at = write_tenths(out, at + key.len(), settings.boom_chance());
        } else {
            out[at..at + line.len()].copy_from_slice(line);
            at += line.len();
        }
        out[at] = b'\n';
        at += 1;
    }
    at
}

fn write_tenths(out: &mut [u8], at: usize, value: f32) -> usize {
    let tenths = (value * 10. + 0.5) as u32;
    let at = write_number(out, at, tenths / 10);
    if tenths % 10 == 0 {
        return at;
    }
    out[at] = b'.';
    out[at + 1] = b'0' + (tenths % 10) as u8;
    at + 2
}

#[cfg(windows)]
pub use windows::{legacy_plugin_present, load, overlay_enabled, save};

#[cfg(windows)]
mod windows {
    use super::*;
    type Path = [u16; 512];
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut usize) -> i32;
        fn GetModuleFileNameW(module: usize, path: *mut u16, capacity: u32) -> u32;
        fn GetFileAttributesW(path: *const u16) -> u32;
        fn GetPrivateProfileIntW(
            section: *const u16,
            key: *const u16,
            default: i32,
            path: *const u16,
        ) -> u32;
        fn WritePrivateProfileSectionW(
            section: *const u16,
            value: *const u16,
            path: *const u16,
        ) -> i32;
        fn MoveFileExW(src: *const u16, dst: *const u16, flags: u32) -> i32;
        fn DeleteFileW(path: *const u16) -> i32;
        fn CreateFileW(
            path: *const u16,
            access: u32,
            share: u32,
            attributes: usize,
            mode: u32,
            flags: u32,
            template: usize,
        ) -> isize;
        fn ReadFile(
            handle: isize,
            data: *mut u8,
            len: u32,
            read: *mut u32,
            overlapped: usize,
        ) -> i32;
        fn WriteFile(
            handle: isize,
            data: *const u8,
            len: u32,
            written: *mut u32,
            overlapped: usize,
        ) -> i32;
        fn CloseHandle(handle: isize) -> i32;
    }

    fn path(name: &[u8], out: &mut Path) -> bool {
        let mut module = 0;
        let len = unsafe {
            if GetModuleHandleExW(6, path as *const u16, &mut module) == 0 {
                return false;
            }
            GetModuleFileNameW(module, out.as_mut_ptr(), out.len() as u32) as usize
        };
        if len == 0 || len >= out.len() {
            return false;
        }
        let mut dirs = out[..len]
            .iter()
            .enumerate()
            .rev()
            .filter(|&(_, &c)| c == 92 || c == 47);
        let Some((parent, _)) = dirs.nth(1) else {
            return false;
        };
        if parent + 1 + name.len() > out.len() {
            return false;
        }
        for (c, byte) in out[parent + 1..].iter_mut().zip(name) {
            *c = *byte as u16;
        }
        true
    }

    pub fn legacy_plugin_present() -> Option<&'static core::ffi::CStr> {
        let mut file = [0; 512];
        let mut exists = |name: &[u8]| {
            path(name, &mut file) && unsafe { GetFileAttributesW(file.as_ptr()) } != u32::MAX
        };
        if exists(b"plugins\\better_gore.asi\0") {
            Some(c"Bloodline VI: remove better_gore.asi before starting")
        } else if exists(b"plugins\\VodkaBlood.asi\0") {
            Some(c"Bloodline VI: remove VodkaBlood.asi before starting")
        } else if exists(b"plugins\\UltraGore.asi\0") {
            Some(c"Bloodline VI: remove UltraGore.asi before starting")
        } else {
            None
        }
    }

    pub fn overlay_enabled() -> bool {
        let mut file = [0; 512];
        path(b"overlay.off\0", &mut file)
            && unsafe { GetFileAttributesW(file.as_ptr()) == u32::MAX }
    }

    fn section() -> [u16; 9] {
        b"Settings\0".map(u16::from)
    }

    fn key(i: usize) -> [u16; 8] {
        let mut key = [0; 8];
        for (out, byte) in key.iter_mut().zip(KEYS[i]) {
            *out = *byte as u16;
        }
        key
    }

    #[inline(never)]
    pub fn load() -> Settings {
        let mut file = [0; 512];
        let mut settings = Settings::default();
        if !path(b"Bloodline.ini\0", &mut file) {
            return settings;
        }
        for row in 0..KEYS.len() {
            let value = unsafe {
                GetPrivateProfileIntW(section().as_ptr(), key(row).as_ptr(), -1, file.as_ptr())
            };
            if value < Settings::choices(super::row(row)) {
                settings.set(super::row(row), value);
            }
        }
        settings
    }

    #[inline(never)]
    pub fn save(next: Settings) -> bool {
        let mut file = [0; 512];
        if !path(b"Bloodline.ini\0", &mut file) {
            return false;
        }
        unsafe {
            WritePrivateProfileSectionW(section().as_ptr(), options(next).as_ptr(), file.as_ptr())
                != 0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_section_has_separate_entries_and_double_terminator() {
        let bytes = options(Settings::default());
        let entries = String::from_utf16(&bytes).unwrap();
        assert!(entries.starts_with("Lang=0\0Drops=2\0Size=1\0Pool=3\0Walls=2\0Reach=0\0Spread=0\0"));
        assert!(entries.contains("Boom=1\0\0"));
        assert!(KEYS.iter().all(|key| key.len() < 8));
        assert_eq!(KEYS.len() + 1, Settings::ROWS);
    }

    #[test]
    fn profile_follows_cut_and_factors() {
        let mut out = [0; 768];
        for cut in 0..3 {
            for boom in 0..5 {
                let s = Settings { cut, boom, bullets: 2, ..Settings::default() };
                let len = profile_text(s, &mut out);
                let text = core::str::from_utf8(&out[..len]).unwrap();
                assert!(text.contains(&format!("level={}\n", cut + 1)));
                assert!(text.contains("gore_kugeln=12\n"));
                assert!(text.contains(&format!("gore_explosion={}\n", s.boom_factor())));
                assert!(text.contains(&format!("explosion_reichweite={}\n", s.boom_range())));
                assert_eq!(text.matches("gore_kugeln=").count(), 1);
                assert!(text.contains("enabled=1\n"));
            }
        }
        let len = profile_text(Settings { boom: 0, ..Settings::default() }, &mut out);
        assert!(core::str::from_utf8(&out[..len]).unwrap().contains("explosion_chance=1.5\n"));
    }
}
