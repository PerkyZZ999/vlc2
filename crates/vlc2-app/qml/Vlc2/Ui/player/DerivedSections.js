// Opened Geometry, Overlay and Advanced. Figma draws the closed rows only.
// The boxes, type and type size match the sections it does draw (D-070).
.pragma library

const collapse = {
    text: { type: "text", text: "Collapse Settings", x: 16, y: 15.5, size: 14, weight: 400, color: "fgA3" },
    chevron: { x: 326, y: 12, w: 24, h: 24, name: "chevron-down" },
}

function label(text, y) {
    return { type: "text", text: text, x: 16, y: y, size: 14, weight: 400, color: "fgA3" }
}

function dropdown(key, y) {
    return {
        type: "dropdown", key: key, x: 16, y: y, w: 328, h: 48, chip: true,
        text: { type: "text", text: "", x: 34, y: y + 15.5, size: 14, weight: 400, color: "fgA2" },
        chevron: { x: 320, y: y + 12, w: 24, h: 24, name: "chevron-down" },
    }
}

function field(key, y, sample) {
    return {
        type: "field", key: key, x: 16, y: y, w: 328, h: 36,
        text: { type: "text", text: sample, x: 28, y: y + 8, size: 14, weight: 400, color: "fgA2" },
    }
}

function slider(key, y) {
    return {
        type: "slider", key: key, x: 16, y: y, w: 328, h: 16, value: 0, centred: false, ticks: [], labels: [],
    }
}

// Flip, as the panel's own three-way control, then the rows already on the panel.
const geometry = {
    height: 470,
    collapse: collapse,
    items: [
        label("Flip", 58),
        {
            type: "segments", key: "video/defaults/flip", x: 16, y: 94, w: 328, h: 44, selected: 0,
            options: ["None", "Horizontal", "Vertical"].map((text, i) => ({
                x: 18 + i * 108, y: 96, w: 104, h: 40,
                text: { type: "text", text: text, x: 34 + i * 108, y: 107.5, size: 14, weight: 400, color: "fgA3" },
            })),
        },
        label("Rotate", 154),
        field("video/defaults/rotate", 190, "0 deg"),
        label("Zoom", 242),
        dropdown("video/defaults/zoom", 278),
        label("Aspect ratio", 342),
        dropdown("video/defaults/aspect-ratio", 378),
    ],
}

// A line of text on the picture. A tap on the field asks for the words.
const overlay = {
    height: 250,
    collapse: collapse,
    items: [
        label("Text", 58),
        field("video/overlay/text", 94, "None"),
        label("Position", 146),
        dropdown("video/overlay/position", 182),
    ],
}

// One slider, off at the left, the same bar as Essential.
const advanced = {
    height: 150,
    collapse: collapse,
    items: [
        label("Noise reduction", 58),
        slider("video/advanced/denoise", 94),
    ],
}

const video = { geometry: geometry, overlay: overlay, advanced: advanced }
