.pragma library

// Splits the browser's flat rows into groups. A heading starts a group; rows
// before the first heading share a group with no title. Each item keeps its
// index in the flat list.
function groups(rows) {
    const grouped = []
    let current = null
    const push = () => {
        if (current)
            grouped.push(current)
    }
    rows.forEach((row, index) => {
        if (row.kind === "heading") {
            push()
            current = { title: row.title, index, items: [] }
        } else {
            if (!current)
                current = { title: "", index: -1, items: [] }
            current.items.push(Object.assign({ index }, row))
        }
    })
    push()
    return grouped
}
