.pragma library
// Shared by the app flows (Flows.qml, Settings.qml), which import it through run.py's @FLOWLIB@.

function check(value, message) {
    if (!value)
        throw Error(message)
}

// Every object under `root`, through children, data, contentData and contentItem.
function nodes(root) {
    const result = [], pending = [root], seen = new Set()
    while (pending.length) {
        const node = pending.shift()
        if (!node || typeof node !== "object" || seen.has(node)) continue
        seen.add(node)
        result.push(node)
        for (const key of ["children", "data", "contentData"])
            if (node[key] && typeof node[key].length === "number")
                for (let i = 0; i < node[key].length; i++) pending.push(node[key][i])
        if (node.contentItem) pending.push(node.contentItem)
    }
    return result
}
