// Scrolls the nearest Flickable or list around a focused control so that it shows.
.pragma library

function reveal(item) {
    let view = item?.parent
    while (view && (view.contentY === undefined || view.contentItem === undefined))
        view = view.parent
    if (!view)
        return
    const top = item.mapToItem(view.contentItem, 0, 0).y - 8
    const bottom = top + item.height + 16
    const first = view.originY - (view.topMargin ?? 0)
    const last = view.originY + view.contentHeight + (view.bottomMargin ?? 0) - view.height
    if (top < view.contentY)
        view.contentY = Math.max(first, top)
    else if (bottom > view.contentY + view.height)
        view.contentY = Math.min(Math.max(first, last), bottom - view.height)
}
