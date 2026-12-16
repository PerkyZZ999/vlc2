//! libmpv options derived from stored settings. Unset rows leave mpv's defaults alone.
use super::Rows;

pub(super) type Options = Vec<(String, String)>;

fn yes(on: bool) -> &'static str {
    if on { "yes" } else { "no" }
}

pub(super) fn aspect(text: &str) -> f64 {
    let Some((w, h)) = text.split_once(':') else { return 0.0 };
    match (w.trim().parse::<f64>(), h.trim().parse::<f64>()) {
        (Ok(w), Ok(h)) if w > 0. && h > 0. && w.is_finite() && h.is_finite() => w / h,
        _ => 0.0,
    }
}

fn language<'a>(name: &str, locale: &'a str) -> &'a str {
    match name {
        "English" => "en,eng",
        "French" => "fr,fra,fre",
        "German" => "de,deu,ger",
        "Spanish" => "es,spa",
        "Italian" => "it,ita",
        "Portuguese" => "pt,por",
        "Russian" => "ru,rus",
        "Japanese" => "ja,jpn",
        "Korean" => "ko,kor",
        "Chinese" => "zh,zho,chi",
        _ => locale.split('_').next().unwrap_or(locale),
    }
}

fn color(text: &str, opacity: f64) -> String {
    let rgb = text.strip_prefix('#').unwrap_or(text);
    let bits = u32::from_str_radix(rgb, 16).unwrap_or_default();
    let part = |shift: u32| f64::from((bits >> shift) & 255) / 255.;
    format!("{:.3}/{:.3}/{:.3}/{opacity:.3}", part(16), part(8), part(0))
}

fn proxy(address: &str, password: &str) -> String {
    use std::fmt::Write;
    if address == "System proxy" {
        return String::new();
    }
    if !password.is_empty()
        && let Some((scheme, rest)) = address.split_once("://")
        && let Some((user, host)) = rest.split_once('@')
        && !user.is_empty()
        && !user.contains(['/', ':'])
    {
        let mut url = format!("{scheme}://{user}:");
        for byte in password.bytes() {
            if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
                url.push(char::from(byte));
            } else {
                write!(url, "%{byte:02X}").expect("writing to a string");
            }
        }
        return format!("{url}@{host}");
    }
    address.into()
}

fn command_line(text: &str) -> impl Iterator<Item = (String, String)> + '_ {
    text.split_whitespace().filter_map(|word| {
        let flag = word.strip_prefix("--")?;
        let (flag, default) = flag.strip_prefix("no-").map_or((flag, "yes"), |key| (key, "no"));
        let (name, value) = flag.split_once('=').unwrap_or((flag, default));
        (!name.is_empty() && name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'))
            .then(|| (name.to_owned(), value.to_owned()))
    })
}

pub(super) fn quality(choice: &str) -> String {
    let height = choice.split_whitespace().next().unwrap_or("").trim_end_matches('p');
    match height.parse::<u32>() {
        Ok(lines) => format!("bestvideo[height<=?{lines}]+bestaudio/best[height<=?{lines}]"),
        Err(_) => String::new(),
    }
}

fn track(text: &str) -> String {
    text.trim().parse::<u32>().ok().filter(|n| *n > 0).map_or_else(|| "auto".into(), |n| n.to_string())
}

fn maximum(position: f64) -> f64 {
    (100. + position * 200.).round()
}

impl Rows {
    pub(super) fn startup(&self) -> Options {
        let mut out = Options::new();
        if let Some(speed) = self.number("playback/startup/default-playback-speed") {
            out.push(("speed".into(), (((0.25 + speed * 1.75) * 20.).round() / 20.).to_string()));
        }
        if self.number("audio/volume/startup-volume") == Some(1.) {
            // Figma's startup field is 200%, capped by the configured maximum (mpv defaults to 130%).
            let limit = self.number("audio/volume/maximum-volume").map_or(130., maximum);
            out.push(("volume".into(), limit.min(200.).to_string()));
        }
        out
    }

    pub(super) fn options(&self, locale: &str) -> Options {
        let mut out = Options::new();
        let mut set = |name: &str, value: &str| out.push((name.into(), value.into()));
        set(
            "msg-level",
            if self.on("general/diagnostics/show-minor-warnings", false) { "all=warn" } else { "all=error" },
        );
        if let Some(choice) = self.choice("playback/order/repeat") {
            set("loop-file", if choice == "One" { "inf" } else { "no" });
            set("loop-playlist", if choice == "All" { "inf" } else { "no" });
        }
        for (key, option) in [
            ("playback/seeking/seek-precisely", "hr-seek"),
            ("subtitles/tracks-languages/enable-subtitles", "sub-visibility"),
            ("subtitles/appearance/bold", "sub-bold"),
            ("playback/files-discs/load-matching-mkv-files-from-the-same-folder", "ordered-chapters"),
            ("network/security/verify-certificates-against-the-system-trust-store", "tls-verify"),
        ] {
            if self.has(key) {
                set(option, yes(self.on(key, false)))
            }
        }
        self.picture(&mut set);
        self.sound(&mut set, locale);
        self.subtitles(&mut set, locale);
        if let Some(choice) = self.choice("network/buffering/buffering") {
            set(
                "cache-secs",
                match choice {
                    "Low" => "5",
                    "High" => "120",
                    _ => "30",
                },
            );
        }
        if let Some(choice) = self.choice("playback/files-discs/repair-damaged-avi-files") {
            set("index", if choice == "Always" { "recreate" } else { "default" });
        }
        if self.logging_configured() {
            set("log-file", "")
        }
        out.extend(command_line(self.text("general/diagnostics/additional-command-line-options", "")));
        self.other_options(&mut |name, value| out.push((name.into(), value.into())));
        out
    }

    fn picture(&self, set: &mut impl FnMut(&str, &str)) {
        // Neutral thumb positions in the Figma picture settings.
        for (name, neutral) in
            [("hue", 0.5), ("brightness", 0.5), ("contrast", 0.5), ("saturation", 0.3269), ("gamma", 0.0833)]
        {
            if let Some(position) = self.number(&format!("video/picture/{name}")) {
                let span = if position < neutral { neutral } else { 1. - neutral };
                set(name, &((position - neutral) / span * 100. + 0.5).floor().to_string());
            }
        }
        if let Some(position) = self.number("video/effects/sharpen") {
            set("sharpen", &format!("{:.3}", (position - 0.5) * 1.5));
        }
        if let Some(choice) = self.choice("video/framing/aspect-ratio") {
            set("video-aspect-override", if choice == "Automatic" { "-1" } else { choice });
        }
        if self.has("video/framing/zoom") || self.has("video/framing/scale-video-to-the-window") {
            let zoom = self.text("video/framing/zoom", "Fit");
            set("panscan", if zoom == "Fill" { "1" } else { "0" });
            set(
                "video-unscaled",
                yes(zoom == "Original size" || !self.on("video/framing/scale-video-to-the-window", true)),
            );
        }
        if let Some(choice) = self.choice("video/framing/position-in-the-window") {
            set(
                "video-align-x",
                match choice {
                    "Left" => "-1",
                    "Right" => "1",
                    _ => "0",
                },
            );
            set(
                "video-align-y",
                match choice {
                    "Top" => "-1",
                    "Bottom" => "1",
                    _ => "0",
                },
            );
        }
        if let Some(choice) = self.choice("performance/decoding/hardware-accelerated-decoding") {
            set("hwdec", if choice == "Off" { "no" } else { "auto-safe" });
        }
        if let Some(choice) = self.choice("performance/decoding/skip-the-h-264-loop-filter") {
            set(
                "vd-lavc-skiploopfilter",
                match choice {
                    "Non-reference frames" => "nonref",
                    "Always" => "all",
                    _ => "default",
                },
            );
        }
        if self.has("video/output/enable-video") {
            set("vid", if self.on("video/output/enable-video", true) { "auto" } else { "no" });
        }
        if let Some(choice) = self.choice("performance/decoding/video-post-processing") {
            set("deband", yes(choice != "Off"));
            set(
                "deband-iterations",
                match choice {
                    "Medium" => "2",
                    "High" => "4",
                    _ => "1",
                },
            );
        }
        if let Some(choice) = self.choice("performance/developer/clock-synchronisation") {
            set(
                "video-sync",
                match choice {
                    "Resample to the display" => "display-resample",
                    "Repeat or drop frames" => "display-vdrop",
                    _ => "audio",
                },
            );
        }
    }

    fn sound(&self, set: &mut impl FnMut(&str, &str), locale: &str) {
        if let Some(position) = self.number("audio/volume/maximum-volume") {
            set("volume-max", &maximum(position).to_string())
        }
        if let Some(choice) = self.choice("audio/loudness/replay-gain") {
            set(
                "replaygain",
                match choice {
                    "Track" => "track",
                    "Album" => "album",
                    _ => "no",
                },
            );
        }
        if self.has("audio/tracks/audio-delay") {
            set("audio-delay", &self.number("audio/tracks/audio-delay").unwrap_or_default().to_string());
        }
        if let Some(choice) = self.choice("audio/tracks/preferred-audio-language") {
            set("alang", language(choice, locale))
        }
        if self.has("audio/output/enable-audio") || self.has("playback/tracks/default-audio-track") {
            let id = track(self.text("playback/tracks/default-audio-track", ""));
            set("aid", if self.on("audio/output/enable-audio", true) { &id } else { "no" });
        }
        let passthrough = "audio/visualization/pass-compressed-audio-to-the-receiver";
        if self.has(passthrough) {
            set("audio-spdif", if self.on(passthrough, false) { "ac3,eac3,dts,dts-hd,truehd" } else { "" })
        }
        let preamp = "audio/loudness/replay-gain-preamp";
        if self.has(preamp) {
            set("replaygain-preamp", &self.number(preamp).unwrap_or_default().clamp(-15., 15.).to_string())
        }
        if let Some(choice) = self.choice("audio/visualization/resampling-quality") {
            set(
                "audio-resample-filter-size",
                match choice {
                    "Fast" => "8",
                    "High" => "32",
                    _ => "16",
                },
            );
        }
    }

    fn subtitles(&self, set: &mut impl FnMut(&str, &str), locale: &str) {
        let auto = "subtitles/loading-subtitles/load-subtitle-files-automatically";
        let matching = "subtitles/loading-subtitles/file-name-matching";
        if self.has(auto) || self.has(matching) {
            let mode = match self.text(matching, "") {
                "Exact title" => "exact",
                "Any file in the folder" => "all",
                _ => "fuzzy",
            };
            set("sub-auto", if self.on(auto, true) { mode } else { "no" });
        }
        if let Some(index) = self.number("subtitles/appearance/size-values") {
            set("sub-scale-by-window", yes(index != 1.))
        }
        if let Some(paths) = self.choice("subtitles/on-screen-messages/load-subtitles-from-these-folders") {
            set(
                "sub-file-paths",
                &paths.split([',', ';']).map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(":"),
            );
        }
        if let Some(position) = self.number("subtitles/timing/subtitle-delay") {
            set("sub-delay", &((((position * 2. - 1.) * 500. + 0.5).floor()) / 100.).to_string());
        }
        let ignore = "subtitles/on-screen-messages/ignore-styling-in-ass-and-ssa-subtitles";
        if self.has(ignore) {
            set("sub-ass-override", if self.on(ignore, false) { "strip" } else { "scale" })
        }
        if let Some(choice) = self.choice("subtitles/appearance/font-size") {
            set(
                "sub-scale",
                match choice {
                    "Small" => "0.75",
                    "Large" => "1.25",
                    "Larger" => "1.5",
                    _ => "1",
                },
            );
        }
        if let Some(choice) = self.choice("subtitles/appearance/outline-thickness") {
            set(
                "sub-outline-size",
                match choice {
                    "None" => "0",
                    "Thin" => "1.5",
                    "Thick" => "5",
                    _ => "3",
                },
            );
        }
        if let Some(choice) = self.choice("subtitles/appearance/shadow-distance") {
            set(
                "sub-shadow-offset",
                match choice {
                    "None" => "0",
                    "Small" => "1",
                    "Medium" => "2",
                    "Large" => "4",
                    _ => "1",
                },
            );
        }
        self.subtitle_colors(set);
        if let Some(choice) = self.choice("subtitles/appearance/vertical-position") {
            set("sub-align-y", &choice.to_lowercase())
        }
        if let Some(choice) = self.choice("subtitles/tracks-languages/preferred-language") {
            set("slang", language(choice, locale))
        }
        if let Some(choice) = self.choice("subtitles/tracks-languages/text-encoding") {
            set("sub-codepage", if choice == "Automatic" { "auto" } else { choice })
        }
        if let Some(choice) = self.choice("playback/tracks/default-subtitle-track") {
            set("sid", &track(choice))
        }
    }

    fn subtitle_colors(&self, set: &mut impl FnMut(&str, &str)) {
        if ["background", "background-color", "background-opacity", "shadow-color"]
            .iter()
            .any(|key| self.has(&format!("subtitles/appearance/{key}")))
        {
            let choice = self.text("subtitles/appearance/background", "None");
            if choice == "None" {
                set("sub-border-style", "outline-and-shadow");
                set("sub-back-color", &color(self.text("subtitles/appearance/shadow-color", "#000000"), 0.69));
            } else {
                let opacity = self.number("subtitles/appearance/background-opacity").unwrap_or(if choice == "Opaque" {
                    1.
                } else {
                    0.5
                });
                set("sub-border-style", "background-box");
                set("sub-back-color", &color(self.text("subtitles/appearance/background-color", "#000000"), opacity));
            }
        }
        if self.has("subtitles/appearance/text-color") || self.has("subtitles/appearance/text-opacity") {
            set(
                "sub-color",
                &color(
                    self.text("subtitles/appearance/text-color", "#FFFFFF"),
                    self.number("subtitles/appearance/text-opacity").unwrap_or(1.),
                ),
            );
        }
        if let Some(choice) = self.choice("subtitles/appearance/outline-color") {
            set("sub-outline-color", &color(choice, 1.))
        }
    }

    // Rows applied after additional command-line options in the original settings order.
    fn other_options(&self, set: &mut impl FnMut(&str, &str)) {
        if self.has("playback/order/shuffle") {
            set("shuffle", yes(self.on("playback/order/shuffle", false)))
        }
        if self.has("playback/order/stop-after-each-item") {
            set("keep-open", if self.on("playback/order/stop-after-each-item", false) { "always" } else { "yes" })
        }
        let drop_frames = "performance/smooth-playback/drop-frames-when-the-system-can-t-keep-up";
        if self.has(drop_frames) {
            set("framedrop", if self.on(drop_frames, false) { "vo" } else { "no" })
        }
        let threads = "performance/decoding/decoding-threads";
        if self.has(threads) {
            set("vd-lavc-threads", &self.number(threads).unwrap_or_default().trunc().to_string())
        }
        if let Some(choice) = self.choice("subtitles/appearance/font") {
            set("sub-font", if choice == "System, sans-serif" { "sans-serif" } else { choice })
        }
        if let Some(choice) = self.choice("library/opening-files/when-opening-a-folder") {
            set("directory-mode", if choice == "Only this folder" { "ignore" } else { "recursive" })
        }
        if self.has("network/proxy/http-proxy") || self.has("network/proxy/http-proxy-password") {
            set(
                "http-proxy",
                &proxy(
                    self.text("network/proxy/http-proxy", "System proxy"),
                    self.text("network/proxy/http-proxy-password", ""),
                ),
            );
        }
        if let Some(choice) = self.choice("audio/output/speaker-setup") {
            let channels = choice.to_lowercase();
            set("audio-channels", if choice == "Automatic" { "auto-safe" } else { &channels });
        }
        if let Some(choice) = self.choice("audio/visualization/media-role") {
            set("audio-set-media-role", yes(choice == "Automatic"))
        }
        if let Some(ratio) = self.choice("video/snapshots/monitor-pixel-aspect-ratio") {
            let value = aspect(ratio);
            let ratio = if value > 0. { value } else { 1. };
            set("monitorpixelaspect", &ratio.to_string());
        }
        if let Some(folder) = self.choice("playback/files-discs/time-shift-buffer-folder") {
            set("cache-on-disk", yes(!folder.is_empty()));
            set("cache-dir", folder);
        }
        for key in ["playback/files-discs/time-shift-buffer-size", "video/snapshots/time-shift-buffer-size"] {
            if let Some(choice) = self.choice(key) {
                set(
                    "demuxer-max-back-bytes",
                    match choice {
                        "Small" => "50MiB",
                        "Large" => "1GiB",
                        _ => "200MiB",
                    },
                );
            }
        }
        if let Some(choice) = self.choice("subtitles/on-screen-messages/visualization-size") {
            set(
                "osd-font-size",
                match choice {
                    "Small" => "40",
                    "Large" => "75",
                    _ => "55",
                },
            )
        }
        if let Some(choice) = self.choice("playback/tracks/preferred-video-quality") {
            set("ytdl-format", &quality(choice))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn proxy_encodes_password_only_for_a_named_user_without_credentials() {
        assert_eq!(proxy("System proxy", "secret"), "");
        assert_eq!(proxy("", "secret"), "");
        assert_eq!(proxy("http://ann@proxy:3128", "p@ss word"), "http://ann:p%40ss%20word@proxy:3128");
        assert_eq!(proxy("http://proxy:3128", "secret"), "http://proxy:3128");
        assert_eq!(proxy("http://ann@proxy:3128", ""), "http://ann@proxy:3128");
        assert_eq!(proxy("http://ann:old@proxy:3128", "new"), "http://ann:old@proxy:3128");
    }

    #[test]
    fn track_and_subtitle_rules_apply_together() {
        let rows: Rows = serde_json::from_value(serde_json::json!({
            "audio/output/enable-audio":false,
            "playback/tracks/default-audio-track":"2",
            "subtitles/loading-subtitles/file-name-matching":"Exact title",
            "subtitles/appearance/text-color":"#4080FF",
            "subtitles/appearance/text-opacity":0.5,
            "subtitles/tracks-languages/preferred-language":"System language",
            "subtitles/appearance/background":"Opaque",
            "audio/tracks/preferred-audio-language":"French",
            "general/diagnostics/additional-command-line-options":"--no-cache --foo --bar=a=b skip",
            "playback/tracks/preferred-video-quality":"1080p",
        }))
        .unwrap();
        let options: BTreeMap<_, _> = rows.options("it_IT").into_iter().collect();
        assert_eq!(options["aid"], "no");
        assert_eq!(options["sub-auto"], "exact");
        assert_eq!(options["sub-color"], "0.251/0.502/1.000/0.500");
        assert_eq!(options["sub-border-style"], "background-box");
        assert_eq!(options["slang"], "it");
        assert_eq!(options["alang"], "fr,fra,fre");
        assert_eq!(options["cache"], "no");
        assert_eq!(options["foo"], "yes");
        assert_eq!(options["bar"], "a=b");
        assert_eq!(options["ytdl-format"], "bestvideo[height<=?1080]+bestaudio/best[height<=?1080]");
        assert_eq!(aspect("16:9"), 16.0 / 9.0);
        assert_eq!(aspect("16:0"), 0.0);
    }
}
