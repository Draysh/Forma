// Lookup is shared by the website and Qt Quick. Labels stay with the host.
const literal = new Map()
const navigation = new Map()
for (const family of inventory.families) {
  for (const mark of family.icons) literal.set(mark.id, {mark, stepMs: family.stepMs})
}
for (const binding of inventory.readingOrder) navigation.set(binding.action, binding)
export function resolveIcon(action, rtl = false) {
  const alias = navigation.get(action)
  const id = alias ? (rtl ? alias.rtl : alias.ltr) : action
  return literal.get(id) || literal.get(inventory.missing)
}
