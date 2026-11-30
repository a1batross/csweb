// input.rs

use libservo::{DevicePoint, Key, Modifiers, MouseButton, NamedKey, WebViewPoint};

pub(crate) fn point(x: f32, y: f32) -> WebViewPoint {
    WebViewPoint::Device(DevicePoint::new(x, y))
}

pub(crate) fn mouse_button(button: i32) -> MouseButton {
    match button {
        0 => MouseButton::Primary,
        1 => MouseButton::Secondary,
        2 => MouseButton::Auxiliary,
        other => MouseButton::Other(other as u16),
    }
}

/// A character (`codepoint` wins) or a special key; None if neither is valid.
/// The numbering of `special` is shared with SpecialKey() in cl_dll/cs_web/csw_input.cpp.
pub(crate) fn resolve_key(codepoint: u32, special: i32) -> Option<Key> {
    if codepoint != 0 {
        return char::from_u32(codepoint).map(|c| Key::Character(c.to_string()));
    }

    Some(Key::Named(match special {
        1 => NamedKey::Enter,
        2 => NamedKey::Backspace,
        3 => NamedKey::Tab,
        4 => NamedKey::Escape,
        5 => NamedKey::ArrowUp,
        6 => NamedKey::ArrowDown,
        7 => NamedKey::ArrowLeft,
        8 => NamedKey::ArrowRight,
        9 => NamedKey::Home,
        10 => NamedKey::End,
        11 => NamedKey::PageUp,
        12 => NamedKey::PageDown,
        13 => NamedKey::Insert,
        14 => NamedKey::Delete,
        _ => return None,
    }))
}

/// bit 0 Shift, bit 1 Ctrl, bit 2 Alt, bit 3 Meta
pub(crate) fn modifiers_from_bits(bits: u32) -> Modifiers {
    let mut modifiers = Modifiers::empty();

    for (bit, flag) in [
        (1, Modifiers::SHIFT),
        (2, Modifiers::CONTROL),
        (4, Modifiers::ALT),
        (8, Modifiers::META),
    ] {
        if bits & bit != 0 {
            modifiers |= flag;
        }
    }

    modifiers
}