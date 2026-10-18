.pragma library

// The queue's sort orders (its header's sort button) and how to reach one with moves.

const orders = ["title", "title-desc", "length", "folder"]

// Text order ignoring case, with runs of digits compared as numbers ("Ep 2" before "Ep 10").
// Qt's JavaScript ignores localeCompare's `numeric` option, hence this.
function natural(a, b) {
    const parts = text => String(text).toLowerCase().match(/\d+|\D+/g) ?? []
    const x = parts(a), y = parts(b)
    for (let i = 0; i < Math.min(x.length, y.length); i++) {
        const numbers = /^\d/.test(x[i]) && /^\d/.test(y[i])
        const order = numbers ? Number(x[i]) - Number(y[i]) : x[i].localeCompare(y[i])
        if (order !== 0)
            return order
    }
    return x.length - y.length
}

// `entries` ({ path, title, duration }) in `order`; equal keys keep their places.
function sorted(entries, order) {
    const compare = {
        "title": (a, b) => natural(a.title ?? "", b.title ?? ""),
        "title-desc": (a, b) => natural(b.title ?? "", a.title ?? ""),
        // Unknown lengths go last.
        "length": (a, b) => (a.duration > 0 ? a.duration : Infinity) - (b.duration > 0 ? b.duration : Infinity),
        "folder": (a, b) => natural(a.path, b.path),
    }[order]
    return entries.map((entry, i) => ({ entry, i }))
        .sort((a, b) => compare(a.entry, b.entry) || a.i - b.i)
        .map(pair => pair.entry)
}

// The moves [from, to] (each puts an entry at `to`) that turn the paths `current`
// into `wanted`, a reordering of them.
function moves(current, wanted) {
    const order = current.slice()
    const result = []
    wanted.forEach((path, i) => {
        const j = order.indexOf(path, i)
        if (j > i) {
            order.splice(i, 0, order.splice(j, 1)[0])
            result.push([j, i])
        }
    })
    return result
}
