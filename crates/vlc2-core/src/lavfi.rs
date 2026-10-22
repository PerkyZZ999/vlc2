//! Which libavfilter filters the linked mpv can use (D-051). Distributions build
//! FFmpeg with different optional libraries, and an `af` naming a missing filter
//! leaves mpv with no sound at all, so chains are picked from what is there.

use std::ffi::CString;
use std::sync::OnceLock;

/// Filters every libavfilter carries unless a build disables them one by one;
/// assumed when the library cannot be asked (a static mpv, say).
const BUILT_IN: &[&str] = &[
    "pan",
    "aformat",
    "amovie",
    "asplit",
    "format",
    "crossfeed",
    "surround",
    "headphone",
    "showcqt",
    "showwaves",
    "showfreqs",
];

/// Whether the libavfilter loaded with mpv has the filter `name`.
pub fn has_filter(name: &str) -> bool {
    type GetByName = unsafe extern "C" fn(*const libc::c_char) -> *const libc::c_void;
    static LOOKUP: OnceLock<Option<GetByName>> = OnceLock::new();
    let lookup = LOOKUP.get_or_init(|| {
        // SAFETY: a lookup of a symbol already loaded with libmpv; the name is a C string literal.
        let symbol = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"avfilter_get_by_name".as_ptr()) };
        // SAFETY: `avfilter_get_by_name` has had this signature in every libavfilter.
        (!symbol.is_null()).then(|| unsafe { std::mem::transmute::<*mut libc::c_void, GetByName>(symbol) })
    });
    match (lookup, CString::new(name)) {
        // SAFETY: the function only reads the name and returns a static pointer or null.
        (Some(get), Ok(name)) => unsafe { !get(name.as_ptr()).is_null() },
        (None, Ok(_)) => BUILT_IN.contains(&name),
        (_, Err(_)) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::has_filter;

    #[test]
    fn the_linked_libavfilter_answers_for_its_filters() {
        let _mpv = libmpv2::Mpv::new().unwrap();
        assert!(has_filter("pan") && has_filter("showwaves"));
        assert!(!has_filter("no_such_filter_vlc2"));
    }
}
