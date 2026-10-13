use qtbridge::qobject;
use vlc2_settings::{Settings, Value};

/// The Settings window's store, exposed to QML as the `SettingsBridge`
/// singleton: one value per row key, written to the settings file on change.
#[derive(Default)]
pub struct SettingsBridge {
    settings: Option<Settings>,
    /// Bumped on every change, so QML bindings read the values again.
    revision: i64,
}

#[qobject(Singleton, ConvertToCamelCase)]
impl SettingsBridge {
    qproperty!("revision", Member = revision, Notify = changed);

    #[qsignal]
    fn changed(&mut self);

    /// The stored value of a row as JSON (`true`, `2`, `"text"`); empty if the row was never changed.
    #[qslot]
    fn value(&mut self, key: String) -> String {
        match self.settings().values.get(&key) {
            Some(Value::Bool(on)) => on.to_string(),
            Some(Value::Number(number)) => number.to_string(),
            Some(Value::Text(text)) => serde_json::Value::from(text.as_str()).to_string(),
            None => String::new(),
        }
    }

    /// Stores a row's value, given as JSON, and saves the settings file.
    #[qslot]
    fn set_value(&mut self, key: String, json: String) {
        let value = match serde_json::from_str(&json) {
            Ok(serde_json::Value::Bool(on)) => Value::Bool(on),
            Ok(serde_json::Value::Number(number)) => Value::Number(number.as_f64().unwrap_or_default()),
            Ok(serde_json::Value::String(text)) => Value::Text(text),
            _ => {
                tracing::warn!("setting {key}: unsupported value {json}");
                return;
            }
        };
        self.settings().values.insert(key, value);
        if let Some(path) = Settings::default_path()
            && let Err(err) = self.settings().save(&path)
        {
            tracing::warn!("cannot save the settings: {err}");
        }
        self.revision += 1;
        self.changed();
    }

    fn settings(&mut self) -> &mut Settings {
        self.settings.get_or_insert_with(|| crate::settings().clone())
    }
}
