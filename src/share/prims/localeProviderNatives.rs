//! Natives behind `sun.util.locale.provider.HostLocaleProviderAdapterImpl`.
//! Backed by the Win32 NLS API (`GetLocaleInfoEx`, `GetUserDefaultLocaleName`).
//! Used only when `java.locale.providers` includes `host`; CLDR is the default
//! provider, but these are implemented for completeness.

use crate::share::{
    classfile::classLoader::ClassLoader,
    interpreter::bytecodeInterpreter::Value,
    oops::objArrayOop::ObjArrayOop,
};
use std::io;

fn invalid(message: &'static str) -> io::Error {
    io::Error::other(message)
}

fn locale_string<'a>(loader: &ClassLoader<'a>, value: Value<'a>) -> io::Result<String> {
    match super::stringNatives::string(loader, value)? {
        Some(text) => Ok(text.into_owned()),
        None => Err(invalid("Expected locale string")),
    }
}

fn user_locale() -> String {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(locale_name: *mut u16, cch_locale_name: i32) -> i32;
    }
    let mut buf = vec![0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 1 {
        return "en-US".to_string();
    }
    String::from_utf16_lossy(&buf[..(len - 1) as usize])
}

/// `GetLocaleInfoExW` for a string-valued LCType.
fn locale_info(locale: &str, lc_type: u32) -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocaleInfoEx(
            locale_name: *const u16,
            lc_type: u32,
            data: *mut u16,
            data_count: i32,
        ) -> i32;
    }
    let locale_w: Vec<u16> = locale.encode_utf16().chain(std::iter::once(0)).collect();
    let mut buf = vec![0u16; 256];
    let len = unsafe {
        GetLocaleInfoEx(
            locale_w.as_ptr(),
            lc_type,
            buf.as_mut_ptr(),
            buf.len() as i32,
        )
    };
    if len <= 1 {
        return None;
    }
    Some(String::from_utf16_lossy(&buf[..(len - 1) as usize]))
}

/// Integer-valued LCType, returned as decimal text by the API.
fn locale_info_int(locale: &str, lc_type: u32) -> Option<i64> {
    locale_info(locale, lc_type)?.trim().parse().ok()
}

fn string_value<'a>(loader: &ClassLoader<'a>, text: &str) -> Value<'a> {
    Value::HostString(loader.storage.alloc_str(text))
}

fn string_array<'a>(loader: &ClassLoader<'a>, items: &[String]) -> io::Result<Value<'a>> {
    let mut array = ObjArrayOop::withComponent(items.len() as i32, b"java/lang/String")?;
    for (slot, item) in array.elements.iter_mut().zip(items) {
        *slot = Value::HostString(loader.storage.alloc_str(item));
    }
    Ok(Value::ObjectArray(loader.alloc_obj_array(array)))
}

fn first_char(text: &str, fallback: i64) -> i64 {
    text.chars().next().map(|c| c as i64).unwrap_or(fallback)
}

pub(crate) fn dispatcher<'a>(
    loader: &ClassLoader<'a>,
    name: &[u8],
    _descriptor: &[u8],
    arguments: &[Value<'a>],
) -> io::Result<Option<Value<'a>>> {
    let arg = |index: usize| arguments.get(index).copied().unwrap_or(Value::Null);
    let locale_of = |index: usize| -> io::Result<String> {
        let text = locale_string(loader, arg(index))?;
        Ok(if text.is_empty() { user_locale() } else { text })
    };

    // LOCALE_ constants (winnls.h).
    const S_DECIMAL: u32 = 0x0E;
    const S_THOUSAND: u32 = 0x0F;
    const S_GROUPING: u32 = 0x10;
    const S_NATIVE_DIGITS: u32 = 0x13;
    const S_CURRENCY: u32 = 0x14;
    const S_INTL_SYMBOL: u32 = 0x15;
    const S_MON_DECIMAL: u32 = 0x16;
    const S_SHORT_DATE: u32 = 0x1F;
    const S_LONG_DATE: u32 = 0x20;
    const S_TIME_FORMAT: u32 = 0x1003;
    const S_AM: u32 = 0x28;
    const S_PM: u32 = 0x29;
    const S_DAY_NAME1: u32 = 0x2A; // Monday..Sunday
    const S_ABBREV_DAY_NAME1: u32 = 0x31;
    const S_MONTH_NAME1: u32 = 0x38;
    const S_ABBREV_MONTH_NAME1: u32 = 0x44;
    const S_POSITIVE_SIGN: u32 = 0x50;
    const S_NEGATIVE_SIGN: u32 = 0x51;
    const S_PERCENT: u32 = 0x76;
    const S_PERMILLE: u32 = 0x77;
    const S_MONTH_DAY: u32 = 0x78;
    const S_NAN: u32 = 0x69;
    const S_POS_INFINITY: u32 = 0x6A;
    const S_NEG_INFINITY: u32 = 0x6B;
    const I_CALENDAR_TYPE: u32 = 0x1009;
    const I_FIRST_DAY_OF_WEEK: u32 = 0x100C;

    let result = match name {
        b"initialize" => Value::Int(1),
        b"getDefaultLocale" => string_value(loader, &user_locale()),
        b"getDateTimePattern" => {
            let _calendar_type = arg(0);
            let format = arg(1);
            let locale = locale_of(2)?;
            let lc = match format {
                Value::Int(0) | Value::Int(1) => S_LONG_DATE, // FULL, LONG
                _ => S_SHORT_DATE,                            // MEDIUM, SHORT
            };
            match locale_info(&locale, lc) {
                Some(pattern) => string_value(loader, &pattern),
                None => Value::Null,
            }
        }
        b"getCalendarID" => {
            let locale = locale_of(0)?;
            // Windows CAL_* values: 1=Gregorian. Parse decimal text.
            let id = locale_info_int(&locale, I_CALENDAR_TYPE).unwrap_or(1);
            Value::Int(id as i32)
        }
        b"getAmPmStrings" => {
            let locale = locale_of(0)?;
            let am = locale_info(&locale, S_AM).unwrap_or_else(|| "AM".into());
            let pm = locale_info(&locale, S_PM).unwrap_or_else(|| "PM".into());
            string_array(loader, &[am, pm])?
        }
        b"getEras" => {
            let locale = locale_of(0)?;
            // Windows NLS does not expose era names; return the fallback.
            let _ = locale;
            Value::Null
        }
        b"getMonths" | b"getShortMonths" => {
            let locale = locale_of(0)?;
            let base = if name == b"getMonths" {
                S_MONTH_NAME1
            } else {
                S_ABBREV_MONTH_NAME1
            };
            let mut items = Vec::with_capacity(13);
            for i in 0..13u32 {
                match locale_info(&locale, base + i) {
                    Some(text) if !text.is_empty() => items.push(text),
                    _ => items.push(String::new()),
                }
            }
            string_array(loader, &items)?
        }
        b"getWeekdays" | b"getShortWeekdays" => {
            let locale = locale_of(0)?;
            let base = if name == b"getWeekdays" {
                S_DAY_NAME1
            } else {
                S_ABBREV_DAY_NAME1
            };
            // Windows day names run Monday..Sunday; Java indexes
            // Sunday..Saturday -> reorder.
            let mut items = Vec::with_capacity(7);
            for i in 0..7u32 {
                let win_index = (i + 6) % 7; // java i=0(Sun) -> win 6
                match locale_info(&locale, base + win_index) {
                    Some(text) if !text.is_empty() => items.push(text),
                    _ => items.push(String::new()),
                }
            }
            string_array(loader, &items)?
        }
        b"getNumberPattern" => {
            let _kind = arg(0);
            let locale = locale_of(1)?;
            let _ = (locale, S_GROUPING);
            // Standard pattern; CLDR data normally supplies the real one.
            string_value(loader, "#,##0.###;-#,##0.###")
        }
        b"isNativeDigit" => {
            let locale = locale_of(0)?;
            let digits = locale_info(&locale, S_NATIVE_DIGITS).unwrap_or_default();
            Value::Int(i32::from(!digits.is_empty()))
        }
        b"getCurrencySymbol" => {
            let locale = locale_of(0)?;
            let _currency = locale_string(loader, arg(1)).unwrap_or_default();
            match locale_info(&locale, S_CURRENCY) {
                Some(symbol) => string_value(loader, &symbol),
                None => Value::Null,
            }
        }
        b"getDecimalSeparator" => {
            let locale = locale_of(0)?;
            let fallback = match arg(1) {
                Value::Int(v) => v as i64,
                _ => '.' as i64,
            };
            let text = locale_info(&locale, S_DECIMAL).unwrap_or_default();
            Value::Int(first_char(&text, fallback) as i32)
        }
        b"getGroupingSeparator" => {
            let locale = locale_of(0)?;
            let fallback = match arg(1) {
                Value::Int(v) => v as i64,
                _ => ',' as i64,
            };
            let text = locale_info(&locale, S_THOUSAND).unwrap_or_default();
            Value::Int(first_char(&text, fallback) as i32)
        }
        b"getInfinity" => {
            let _fallback = locale_string(loader, arg(1)).unwrap_or_default();
            let locale = locale_of(0)?;
            match locale_info(&locale, S_POS_INFINITY) {
                Some(text) => string_value(loader, &text),
                None => Value::Null,
            }
        }
        b"getInternationalCurrencySymbol" => {
            let locale = locale_of(0)?;
            let _currency = locale_string(loader, arg(1)).unwrap_or_default();
            match locale_info(&locale, S_INTL_SYMBOL) {
                Some(symbol) => string_value(loader, &symbol),
                None => Value::Null,
            }
        }
        b"getMinusSign" => {
            let locale = locale_of(0)?;
            let fallback = match arg(1) {
                Value::Int(v) => v as i64,
                _ => '-' as i64,
            };
            let text = locale_info(&locale, S_NEGATIVE_SIGN).unwrap_or_default();
            Value::Int(first_char(&text, fallback) as i32)
        }
        b"getMonetaryDecimalSeparator" => {
            let locale = locale_of(0)?;
            let fallback = match arg(1) {
                Value::Int(v) => v as i64,
                _ => '.' as i64,
            };
            let text = locale_info(&locale, S_MON_DECIMAL).unwrap_or_default();
            Value::Int(first_char(&text, fallback) as i32)
        }
        b"getNaN" => {
            let _fallback = locale_string(loader, arg(1)).unwrap_or_default();
            let locale = locale_of(0)?;
            match locale_info(&locale, S_NAN) {
                Some(text) => string_value(loader, &text),
                None => Value::Null,
            }
        }
        b"getPercent" => {
            let locale = locale_of(0)?;
            let fallback = match arg(1) {
                Value::Int(v) => v as i64,
                _ => '%' as i64,
            };
            let text = locale_info(&locale, S_PERCENT).unwrap_or_default();
            Value::Int(first_char(&text, fallback) as i32)
        }
        b"getPerMill" => {
            let locale = locale_of(0)?;
            let fallback = match arg(1) {
                Value::Int(v) => v as i64,
                _ => '‰' as i64,
            };
            let text = locale_info(&locale, S_PERMILLE).unwrap_or_default();
            Value::Int(first_char(&text, fallback) as i32)
        }
        b"getZeroDigit" => {
            let locale = locale_of(0)?;
            let fallback = match arg(1) {
                Value::Int(v) => v as i64,
                _ => '0' as i64,
            };
            let digits = locale_info(&locale, S_NATIVE_DIGITS).unwrap_or_default();
            Value::Int(first_char(&digits, fallback) as i32)
        }
        b"getCalendarDataValue" => {
            let locale = locale_of(0)?;
            let field = arg(1);
            // field 0: first day of week; field 1: minimal days in first week.
            match field {
                Value::Int(0) => {
                    // Windows: 0=Monday..6=Sunday -> Java: 1=Sunday..7=Saturday
                    let win = locale_info_int(&locale, I_FIRST_DAY_OF_WEEK).unwrap_or(6);
                    let java = if win == 6 { 1 } else { win as i64 + 2 };
                    Value::Int(java as i32)
                }
                _ => Value::Int(1),
            }
        }
        b"getCalendarDisplayStrings" => {
            let locale = locale_of(0)?;
            let _calendar_type = arg(1);
            let display_type = arg(2);
            // displayType selects era/month/weekday/ampm string sets; reuse
            // the month/weekday lookups where applicable.
            let items: Vec<String> = match display_type {
                Value::Int(2) | Value::Int(3) => (0..7u32)
                    .map(|i| {
                        let win = (i + 6) % 7;
                        locale_info(&locale, S_DAY_NAME1 + win).unwrap_or_default()
                    })
                    .collect(),
                Value::Int(4) | Value::Int(5) => (0..13u32)
                    .map(|i| locale_info(&locale, S_MONTH_NAME1 + i).unwrap_or_default())
                    .collect(),
                _ => vec![
                    locale_info(&locale, S_AM).unwrap_or_default(),
                    locale_info(&locale, S_PM).unwrap_or_default(),
                ],
            };
            string_array(loader, &items)?
        }
        b"getDisplayString" => {
            let _locale = locale_of(0)?;
            let _display_type = arg(1);
            // Key passthrough: the Java layer resolves display names itself.
            match locale_string(loader, arg(2)) {
                Ok(text) => string_value(loader, &text),
                Err(_) => Value::Null,
            }
        }
        _ => return Ok(None),
    };
    Ok(Some(result))
}


