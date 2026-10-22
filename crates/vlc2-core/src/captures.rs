//! Capture devices and what opens them, after VLC 3's "Open Capture Device": a V4L2 camera,
//! a PipeWire microphone, or both.

use std::path::Path;

use serde_json::Value;

/// A device to capture from: what opens it and a name to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureDevice {
    pub id: String,
    pub name: String,
}

/// The V4L2 cameras under `root` (`/sys/class/video4linux`): each device's first node only,
/// since the others carry its metadata.
pub fn video_inputs(root: &Path) -> Vec<CaptureDevice> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut inputs: Vec<CaptureDevice> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let node = entry.file_name().to_str()?.to_owned();
            let read = |file: &str| std::fs::read_to_string(entry.path().join(file)).map(|s| s.trim().to_owned());
            if !node.starts_with("video") || read("index").is_ok_and(|index| index != "0") {
                return None;
            }
            let device = format!("/dev/{node}");
            let name = read("name").ok().filter(|name| !name.is_empty());
            let name = name.map_or_else(|| device.clone(), |name| format!("{name} ({device})"));
            Some(CaptureDevice { id: device, name })
        })
        .collect();
    inputs.sort_by(|a, b| a.id.cmp(&b.id));
    inputs
}

/// The microphones and other audio sources in a `pw-dump` answer, by node name.
pub fn audio_inputs(dump: &Value) -> Vec<CaptureDevice> {
    let Some(objects) = dump.as_array() else {
        return Vec::new();
    };
    objects
        .iter()
        .filter(|object| object["type"] == "PipeWire:Interface:Node")
        .map(|object| &object["info"]["props"])
        .filter(|props| props["media.class"] == "Audio/Source")
        .filter_map(|props| {
            let id = props["node.name"].as_str()?.to_owned();
            let name = props["node.description"].as_str().unwrap_or(&id).to_owned();
            Some(CaptureDevice { id, name })
        })
        .collect()
}

/// The cameras and audio sources on this machine now.
pub fn capture_devices() -> (Vec<CaptureDevice>, Vec<CaptureDevice>) {
    let video = video_inputs(Path::new("/sys/class/video4linux"));
    let dump = std::process::Command::new("pw-dump").output();
    let audio = match dump {
        Ok(out) if out.status.success() => {
            serde_json::from_slice(&out.stdout).map(|v| audio_inputs(&v)).unwrap_or_default()
        }
        _ => Vec::new(),
    };
    (video, audio)
}

/// What plays a capture: the URL and the per-file options that add the sound to a picture.
/// Empty when neither a camera nor an audio source is chosen.
pub fn capture_open(video: &str, audio: &str) -> (String, String) {
    let sound = format!("av://pulse:{audio}");
    match (video.is_empty(), audio.is_empty()) {
        (false, false) => (format!("av://v4l2:{video}"), format!("audio-file={sound}")),
        (false, true) => (format!("av://v4l2:{video}"), String::new()),
        (true, false) => (sound, String::new()),
        (true, true) => (String::new(), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_capture_opens_its_camera_with_its_sound() {
        let both = capture_open("/dev/video0", "alsa_input.usb-mic");
        assert_eq!(both, ("av://v4l2:/dev/video0".into(), "audio-file=av://pulse:alsa_input.usb-mic".into()));
        assert_eq!(capture_open("/dev/video2", ""), ("av://v4l2:/dev/video2".into(), String::new()));
        assert_eq!(capture_open("", "mic"), ("av://pulse:mic".into(), String::new()));
        assert_eq!(capture_open("", ""), (String::new(), String::new()));
    }

    #[test]
    fn only_a_cameras_first_node_is_listed() {
        let root = tempfile::tempdir().unwrap();
        for (node, index, name) in [("video0", "0", "Webcam C920"), ("video1", "1", "Webcam C920"), ("video2", "0", "")]
        {
            let dir = root.path().join(node);
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join("index"), format!("{index}\n")).unwrap();
            std::fs::write(dir.join("name"), format!("{name}\n")).unwrap();
        }
        let names: Vec<_> = video_inputs(root.path()).into_iter().map(|d| (d.id, d.name)).collect();
        assert_eq!(
            names,
            [("/dev/video0".into(), "Webcam C920 (/dev/video0)".into()), ("/dev/video2".into(), "/dev/video2".into())]
        );
        assert!(video_inputs(&root.path().join("none")).is_empty());
    }

    #[test]
    fn only_audio_sources_are_listed() {
        let dump = serde_json::json!([
            {"type": "PipeWire:Interface:Node", "info": {"props": {"media.class": "Audio/Source",
                "node.name": "alsa_input.usb-mic", "node.description": "USB Mic"}}},
            {"type": "PipeWire:Interface:Node", "info": {"props": {"media.class": "Audio/Sink",
                "node.name": "alsa_output.speakers", "node.description": "Speakers"}}},
            {"type": "PipeWire:Interface:Port", "info": {"props": {"media.class": "Audio/Source"}}},
        ]);
        assert_eq!(audio_inputs(&dump), [CaptureDevice { id: "alsa_input.usb-mic".into(), name: "USB Mic".into() }]);
    }
}
