.pragma library

// One arrow-key step, kept inside [minimum, maximum].
// `direction` is -1 (left / down) or +1 (right / up), from KeyTarget.stepped.
function moved(value, direction, amount, minimum, maximum) {
    return Math.max(minimum, Math.min(maximum, value + direction * amount))
}
