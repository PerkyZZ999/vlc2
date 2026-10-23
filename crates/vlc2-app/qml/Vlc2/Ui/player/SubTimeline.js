.pragma library

// The span of the file the subtitle timeline shows (D-059), in seconds.
// It opens on a minute, as Figma's "sub timeline" bar shows 01:50 to 02:40.
const defaultSpan = 60
const shortestSpan = 10

// The span after "+" (direction 1, half as long) or "-" (-1, twice as long);
// at or past the file's length it is the whole file.
function zoomed(span, direction, duration) {
    const next = direction > 0 ? Math.max(shortestSpan, span / 2) : span * 2
    return next >= duration ? duration : next
}

function clamped(start, span, duration) {
    return Math.max(0, Math.min(start, duration - span))
}

// The start that keeps `position` in view: unchanged while it is, otherwise
// the window turns the page so the position sits in its middle.
function followed(start, span, position, duration) {
    if (position >= start && position < start + span)
        return clamped(start, span, duration)
    return clamped(position - span / 2, span, duration)
}

// "<" (direction -1) and ">" (1) move the window by half its span.
function panned(start, span, direction, duration) {
    return clamped(start + direction * span / 2, span, duration)
}

// The cues that reach into the window; `cues` holds start, end, start, end… in seconds.
function shown(cues, start, span) {
    const inside = []
    for (let i = 0; i + 1 < cues.length; i += 2) {
        if (cues[i + 1] > start && cues[i] < start + span)
            inside.push(cues[i], cues[i + 1])
    }
    return inside
}
