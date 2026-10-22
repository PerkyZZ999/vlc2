//! Disc drives and the URLs that play a disc in them, after VLC 3's "Open Disc".

use serde_json::Value;

/// The disc types VLC 3 offers that mpv can play (no VCD, no SVCD).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscKind {
    Dvd,
    BluRay,
    AudioCd,
}

/// An optical drive udisks knows: its device node and a name to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscDrive {
    pub device: String,
    pub name: String,
}

/// The URL that plays the disc of `kind` in `device`, from its first title or track.
pub fn disc_url(kind: DiscKind, device: &str) -> String {
    let scheme = match kind {
        DiscKind::Dvd => "dvd",
        DiscKind::BluRay => "bd",
        DiscKind::AudioCd => "cdda",
    };
    format!("{scheme}:///{}", device.trim_start_matches('/'))
}

/// The optical drives in udisks' `GetManagedObjects` answer, as `busctl --json=short` prints it.
pub fn optical_drives(managed: &Value) -> Vec<DiscDrive> {
    let Some(objects) = managed["data"][0].as_object() else {
        return Vec::new();
    };
    let mut drives: Vec<DiscDrive> = objects
        .values()
        .filter_map(|interfaces| {
            let block = &interfaces["org.freedesktop.UDisks2.Block"];
            let drive = &objects.get(block["Drive"]["data"].as_str()?)?["org.freedesktop.UDisks2.Drive"];
            let media = drive["MediaCompatibility"]["data"].as_array()?;
            if !media.iter().any(|kind| kind.as_str().is_some_and(|kind| kind.starts_with("optical"))) {
                return None;
            }
            let bytes = block["PreferredDevice"]["data"].as_array().or(block["Device"]["data"].as_array())?;
            let bytes: Vec<u8> =
                bytes.iter().filter_map(Value::as_u64).map(|b| b as u8).take_while(|b| *b != 0).collect();
            let device = String::from_utf8(bytes).ok()?;
            let words = [&drive["Vendor"]["data"], &drive["Model"]["data"]];
            let name =
                words.iter().filter_map(|w| w.as_str()).map(str::trim).filter(|w| !w.is_empty()).collect::<Vec<_>>();
            let name = if name.is_empty() { device.clone() } else { format!("{} ({device})", name.join(" ")) };
            Some(DiscDrive { device, name })
        })
        .collect();
    drives.sort_by(|a, b| a.device.cmp(&b.device));
    drives
}

/// The optical drives udisks reports now; none when it cannot be asked.
pub fn disc_drives() -> Vec<DiscDrive> {
    let asked = std::process::Command::new("busctl")
        .args(["--system", "--json=short", "call", "org.freedesktop.UDisks2", "/org/freedesktop/UDisks2"])
        .args(["org.freedesktop.DBus.ObjectManager", "GetManagedObjects"])
        .output();
    match asked {
        Ok(out) if out.status.success() => {
            serde_json::from_slice(&out.stdout).map(|v| optical_drives(&v)).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(s: &str) -> Value {
        Value::from(s.bytes().chain([0]).map(u64::from).collect::<Vec<_>>())
    }

    #[test]
    fn a_disc_url_names_its_drive() {
        assert_eq!(disc_url(DiscKind::Dvd, "/dev/sr0"), "dvd:///dev/sr0");
        assert_eq!(disc_url(DiscKind::BluRay, "/dev/sr1"), "bd:///dev/sr1");
        assert_eq!(disc_url(DiscKind::AudioCd, "/dev/sr0"), "cdda:///dev/sr0");
    }

    #[test]
    fn only_optical_drives_are_listed() {
        let managed = serde_json::json!({"type": "a{oa{sa{sv}}}", "data": [{
            "/b/sr0": {"org.freedesktop.UDisks2.Block": {
                "Drive": {"data": "/d/dvd"}, "PreferredDevice": {"data": bytes("/dev/sr0")}}},
            "/b/nvme": {"org.freedesktop.UDisks2.Block": {
                "Drive": {"data": "/d/ssd"}, "PreferredDevice": {"data": bytes("/dev/nvme0n1")}}},
            "/b/loop": {"org.freedesktop.UDisks2.Block": {
                "Drive": {"data": "/"}, "Device": {"data": bytes("/dev/loop0")}}},
            "/d/dvd": {"org.freedesktop.UDisks2.Drive": {
                "Vendor": {"data": "HL-DT-ST "}, "Model": {"data": "DVDRAM GH24NSD1"},
                "MediaCompatibility": {"data": ["optical_cd", "optical_dvd"]}}},
            "/d/ssd": {"org.freedesktop.UDisks2.Drive": {
                "Vendor": {"data": ""}, "Model": {"data": "Samsung SSD"}, "MediaCompatibility": {"data": []}}},
        }]});
        let drives = optical_drives(&managed);
        assert_eq!(
            drives,
            [DiscDrive { device: "/dev/sr0".into(), name: "HL-DT-ST DVDRAM GH24NSD1 (/dev/sr0)".into() }]
        );
        assert!(optical_drives(&serde_json::json!({})).is_empty());
    }
}
