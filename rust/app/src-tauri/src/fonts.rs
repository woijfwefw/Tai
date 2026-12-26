//! Installed font families for 设置 › 外观 › 字体. Read only: nothing is saved or changed here.

/// Font family names installed on Windows: vertical (`@…`) faces left out, no duplicates, sorted by name.
#[tauri::command]
pub fn list_fonts() -> Vec<String> {
    #[cfg(windows)]
    {
        win::families()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[cfg(windows)]
mod win {
    use std::collections::BTreeSet;

    use windows::Win32::Graphics::DirectWrite::{
        DWriteCreateFactory, IDWriteFactory, IDWriteFontCollection, IDWriteLocalizedStrings,
        DWRITE_FACTORY_TYPE_SHARED,
    };

    fn read_string(names: &IDWriteLocalizedStrings, index: u32, is_locale: bool) -> Option<String> {
        unsafe {
            let len = if is_locale {
                names.GetLocaleNameLength(index).ok()?
            } else {
                names.GetStringLength(index).ok()?
            };
            // Lengths exclude the trailing null the getters write into the buffer.
            let mut buf = vec![0u16; len as usize + 1];
            if is_locale {
                names.GetLocaleName(index, &mut buf).ok()?;
            } else {
                names.GetString(index, &mut buf).ok()?;
            }
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            Some(String::from_utf16_lossy(&buf[..end]).trim().to_string())
        }
    }

    // Name preference: en-us, then zh-cn, then any locale (names Chromium matches by).
    fn pick_name(names: &IDWriteLocalizedStrings) -> Option<String> {
        let mut zh = None;
        let mut any = None;
        let count = unsafe { names.GetCount() };
        for i in 0..count {
            let Some(name) = read_string(names, i, false) else {
                continue;
            };
            if name.is_empty() || name.starts_with('@') {
                continue;
            }
            let locale = read_string(names, i, true).unwrap_or_default();
            if locale.eq_ignore_ascii_case("en-us") {
                return Some(name);
            }
            if locale.eq_ignore_ascii_case("zh-cn") {
                if zh.is_none() {
                    zh = Some(name);
                }
            } else if any.is_none() {
                any = Some(name);
            }
        }
        zh.or(any)
    }

    fn collect() -> windows::core::Result<Vec<String>> {
        let mut set = BTreeSet::new();
        unsafe {
            let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let mut coll: Option<IDWriteFontCollection> = None;
            factory.GetSystemFontCollection(&mut coll, false)?;
            let Some(coll) = coll else {
                return Ok(Vec::new());
            };
            for i in 0..coll.GetFontFamilyCount() {
                let Ok(fam) = coll.GetFontFamily(i) else {
                    continue;
                };
                let Ok(names) = fam.GetFamilyNames() else {
                    continue;
                };
                if let Some(name) = pick_name(&names) {
                    set.insert(name);
                }
            }
        }
        let mut list: Vec<String> = set.into_iter().collect();
        list.sort_by(|a, b| {
            a.to_lowercase()
                .cmp(&b.to_lowercase())
                .then_with(|| a.cmp(b))
        });
        Ok(list)
    }

    pub fn families() -> Vec<String> {
        collect().unwrap_or_default()
    }
}
