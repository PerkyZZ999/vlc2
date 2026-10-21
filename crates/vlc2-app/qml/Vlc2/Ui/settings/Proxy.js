// mpv's `http-proxy` from the two Network rows "HTTP proxy" and "HTTP proxy password".
.pragma library

// "System proxy" (Figma's text) leaves mpv to the environment. A password joins the user
// named in the address (http://user@host:port), unless the address already has one.
function url(address, password) {
    if (address === "System proxy" || address === "")
        return ""
    const parts = /^([a-z][a-z0-9+.-]*:\/\/)([^@/:]+)@(.*)$/i.exec(address)
    if (!password || !parts)
        return address
    return parts[1] + parts[2] + ":" + encodeURIComponent(password) + "@" + parts[3]
}
