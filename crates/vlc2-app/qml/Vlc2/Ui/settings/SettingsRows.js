// Look-ups in the generated settings pages.
.pragma library
.import "SettingsData.js" as SettingsData

// The row with this key, from the first frame that has it.
function row(key) {
    for (const id in SettingsData.frames) {
        const found = SettingsData.frames[id].items.find(item => item.key === key)
        if (found)
            return found
    }
}
